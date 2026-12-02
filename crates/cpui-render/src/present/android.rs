//! Presentation on Android: a frame is drawn in the window's own buffer.
//!
//! The canvas is `0xAARRGGBB`, the bytes blue, green, red and alpha. Android's BGRA buffer format
//! has that order, so a frame drawn into such a buffer is posted as it stands. The format is not
//! among those the NDK promises: where a window does not give such buffers, they are red, green,
//! blue and alpha, and red and blue are swapped in place before the buffer is posted. Either way
//! nothing else in the renderer knows about the order.
//!
//! With a translucent background the canvas is a premultiplied image, which is what the window
//! system composes: the buffer then has an alpha channel, and what is behind the window, such as
//! the wallpaper under a launcher, shows through.

#![allow(unsafe_code)] // The locked buffer comes as a raw pointer.

use std::sync::Arc;

use ndk::hardware_buffer_format::HardwareBufferFormat;
use ndk::native_window::NativeWindow;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::Instant;
use crate::draw::canvas::{Canvas, swap_red_blue};
use crate::parallel;
use crate::region::Region;

/// `HAL_PIXEL_FORMAT_BGRA_8888`, which the NDK's list of buffer formats leaves out.
const BGRA: i32 = 5;

pub(crate) struct Presenter {
    window: NativeWindow,
    /// At least 1, in physical pixels.
    width: u32,
    /// At least 1, in physical pixels.
    height: u32,
    /// The background is translucent: the buffer has an alpha channel.
    translucent: bool,
    /// Ask for buffers in the canvas's byte order, until the window turns out not to give them.
    bgra: bool,
}

impl Presenter {
    /// # Errors
    ///
    /// Fails if the window has no Android handle.
    pub(crate) fn new(window: &Arc<Window>) -> Result<Self, String> {
        let handle = window.window_handle().map_err(|e| e.to_string())?;
        let RawWindowHandle::AndroidNdk(handle) = handle.as_raw() else {
            return Err("not an Android window".into());
        };
        // SAFETY: the handle is that of a live window; this takes a reference of its own, which
        // is released when the presenter is dropped.
        let native = unsafe { NativeWindow::clone_from_ptr(handle.a_native_window.cast()) };
        let mut presenter = Self {
            window: native,
            width: 0,
            height: 0,
            translucent: false,
            bgra: true,
        };
        let size = super::surface_size(window);
        presenter.resize(size.width, size.height, window.scale_factor());
        Ok(presenter)
    }

    /// Sizes below 1 become 1.
    pub(crate) fn resize(&mut self, width: u32, height: u32, _scale: f64) {
        self.width = width.max(1);
        self.height = height.max(1);
        self.apply_geometry();
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Whether the buffer has an alpha channel, for a translucent background.
    pub(crate) fn set_translucent(&mut self, translucent: bool) {
        if self.translucent != translucent {
            self.translucent = translucent;
            self.apply_geometry();
        }
    }

    /// The format to ask for. Without BGRA, an opaque canvas needs no alpha in the window's
    /// pixels.
    fn format(&self) -> HardwareBufferFormat {
        match (self.bgra, self.translucent) {
            (true, _) => HardwareBufferFormat::from(BGRA),
            (false, true) => HardwareBufferFormat::R8G8B8A8_UNORM,
            (false, false) => HardwareBufferFormat::R8G8B8X8_UNORM,
        }
    }

    fn apply_geometry(&self) {
        let (width, height) = (self.width as i32, self.height as i32);
        let _ = self.window.set_buffers_geometry(width, height, Some(self.format()));
    }

    /// Locks the window's buffer, draws into it and posts it.
    ///
    /// What the buffer held is unknown, so the second argument of `paint` is always `None` and
    /// the whole frame is drawn; what `paint` returns is unused. Always returns `true`, even
    /// when the buffer could not be used, as retrying would not help.
    pub(crate) fn frame(
        &mut self,
        paint: impl FnOnce(Canvas<'_>, Option<u32>) -> Option<Region>,
    ) -> bool {
        let mut buffer = match self.window.lock(None) {
            Ok(buffer) => buffer,
            // No buffer in the canvas's order: ask for the other from now on.
            Err(_) if self.bgra => {
                self.bgra = false;
                self.apply_geometry();
                match self.window.lock(None) {
                    Ok(buffer) => buffer,
                    Err(_) => return true,
                }
            }
            Err(_) => return true,
        };
        let (width, height, stride) = (buffer.width(), buffer.height(), buffer.stride());
        // Whatever was asked for, the buffer says which order it is in.
        let swap = match buffer.format() {
            HardwareBufferFormat::R8G8B8A8_UNORM | HardwareBufferFormat::R8G8B8X8_UNORM => true,
            format if i32::from(format) == BGRA => false,
            // Not 4 bytes a pixel: this is not a canvas. Skip the frame.
            _ => return true,
        };
        if (width, height) != (self.width as usize, self.height as usize) || stride < width {
            return true;
        }
        // SAFETY: while locked the buffer is ours alone, `stride * height` pixels of 4 bytes
        // aligned to 4; the slice does not outlive `buffer`.
        let pixels =
            unsafe { std::slice::from_raw_parts_mut(buffer.bits().cast::<u32>(), stride * height) };
        let _ = paint(Canvas::new(pixels, width, height, stride), None);
        if swap {
            let threads = parallel::threads();
            parallel::bands(pixels, stride, threads, width * height, |_, band| {
                swap_red_blue(band)
            });
        }
        // Dropping the lock posts the buffer.
        if swap && self.bgra {
            // The window gave the other order without failing: stop asking for this one, so
            // that an opaque canvas gets a format without alpha.
            self.bgra = false;
            self.apply_geometry();
        }
        true
    }

    /// Always `None`: the buffers belong to the window system.
    pub(crate) fn purgeable_at(&self) -> Option<Instant> {
        None
    }

    pub(crate) fn make_idle_purgeable(&mut self) {}

    pub(crate) fn set_foreground(&mut self, _foreground: bool) {}

    /// Always 0: see [`Self::purgeable_at`].
    pub(crate) fn take_reclaimed(&mut self) -> u32 {
        0
    }

    /// Always true: the window system goes on showing a posted frame, so an unchanged one need
    /// not be drawn and posted again. A new or resized window is drawn in full by the renderer.
    pub(crate) fn retains(&self) -> bool {
        true
    }

    pub(crate) fn set_occluded(&mut self, _occluded: bool) -> bool {
        false
    }
}
