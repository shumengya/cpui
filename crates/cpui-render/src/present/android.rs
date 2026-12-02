//! Presentation on Android: a frame is drawn in the window's own buffer.
//!
//! The buffer's pixels are the bytes red, green, blue and alpha, with red and blue the other way
//! round than on the canvas. The frame is drawn as on any canvas and the two are swapped in
//! place before the buffer is posted, so nothing else in the renderer knows about the order.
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

pub(crate) struct Presenter {
    window: NativeWindow,
    /// At least 1, in physical pixels.
    width: u32,
    /// At least 1, in physical pixels.
    height: u32,
    /// The background is translucent: the buffer has an alpha channel.
    translucent: bool,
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

    /// Whether the buffer has an alpha channel, for a translucent background.
    pub(crate) fn set_translucent(&mut self, translucent: bool) {
        if self.translucent != translucent {
            self.translucent = translucent;
            self.apply_geometry();
        }
    }

    /// An opaque canvas needs no alpha in the window's pixels.
    fn format(&self) -> HardwareBufferFormat {
        match self.translucent {
            true => HardwareBufferFormat::R8G8B8A8_UNORM,
            false => HardwareBufferFormat::R8G8B8X8_UNORM,
        }
    }

    fn apply_geometry(&mut self) {
        let (width, height) = (self.width as i32, self.height as i32);
        let _ = self.window.set_buffers_geometry(width, height, Some(self.format()));
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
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
        let Ok(mut buffer) = self.window.lock(None) else {
            return true;
        };
        let (width, height, stride) = (buffer.width(), buffer.height(), buffer.stride());
        // A buffer of another format or size is not this canvas: skip the frame.
        let ours = buffer.format() == self.format()
            && (width, height) == (self.width as usize, self.height as usize)
            && stride >= width;
        if !ours {
            return true;
        }
        // SAFETY: while locked the buffer is ours alone, `stride * height` pixels of 4 bytes
        // aligned to 4; the slice does not outlive `buffer`.
        let pixels =
            unsafe { std::slice::from_raw_parts_mut(buffer.bits().cast::<u32>(), stride * height) };
        let _ = paint(Canvas::new(pixels, width, height, stride), None);
        let threads = parallel::threads();
        parallel::bands(pixels, stride, threads, width * height, |_, band| {
            swap_red_blue(band)
        });
        // Dropping the lock posts the buffer.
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
