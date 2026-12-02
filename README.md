<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo-dark.svg">
    <img src="docs/images/logo.svg" width="72" alt="CPUI">
  </picture>
  <h1>CPUI</h1>
  <p>Native desktop apps in Rust, rendered on the CPU.</p>
  <p>
    <a href="https://cpui.io">Website</a> ·
    <a href="https://cpui.io/guides/guide/">Documentation</a> ·
    <a href="https://cpui.io/components/">Components</a> ·
    <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <a href="https://github.com/DEEIX-AI/cpui/actions/workflows/ci.yml"><img src="https://github.com/DEEIX-AI/cpui/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="License"></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.89%2B-orange.svg" alt="Rust 1.89+"></a>
  </p>
</div>

> **This repository is a fork, developed on its own.** It is based on [CPUI](https://github.com/DEEIX-AI/cpui) by DEEIX-AI and is not the official project. See [About this fork](#about-this-fork).

CPUI is a native UI framework for Rust desktop applications. It renders entirely on the CPU, requires no GPU, and an 800×600 window uses only 27 MB of memory.

<p>
  <img src="docs/images/gallery-light.png" width="49%" alt="The widget gallery in the light theme">
  <img src="docs/images/gallery-dark.png" width="49%" alt="The widget gallery in the dark theme">
</p>

> **CPUI 0.1 is the first release series.** Support for each platform is listed under [Platforms](#platforms).

## About this fork

This repository is the main line of its own development. Changes are made here first, and it does not follow upstream commit by commit: upstream is fetched from time to time, and what is worth having is merged or reworked here. Where the two differ, this repository keeps its own way.

It started from upstream's `dev` after 0.1.2. What it has that upstream did not at that point comes from building an Android launcher on CPUI and running it on a phone:

- **Android at the display's rate.** Frames are drawn in the window's own buffer and paced to the display. On a 1440×3200, 120 Hz phone a fling in the gallery shows 120 frames a second, where it showed 34 to 39.
- **Android manners.** The back button acts as Escape, and a list glides after a flick as Android's own lists do.
- **Safe area.** Dialogs, sheets, drawers and menus stay clear of the system bars and the keyboard.
- **Lists.** Rows of different heights, a row put at the top of its list, and scrolling by a distance while something is dragged.
- **Clicks on decoration.** A click on an icon, image or avatar inside a clickable card reaches the card.
- **Images.** A frame of mostly opaque images, such as icons, draws about 2.6 times faster.

Each is described in the [changelog](CHANGELOG.md). The code keeps upstream's [license](#license). The CPUI name and logo belong to the upstream project and are not licensed with the code: see [`TRADEMARKS.md`](TRADEMARKS.md), under which a fork that is distributed needs a name of its own.

## Features

- **Native.** Applications compile to machine code, with no browser or script runtime. Windows, input methods, the clipboard, file dialogs and accessibility use the operating system's own interfaces.
- **Lightweight.** An idle 800×600 window uses 27 MB of memory. The `hello` example builds to a 2 MB executable and opens its window within 100 ms on macOS.
- **Fast.** An idle window draws nothing, and a change redraws only the affected region. A full 800×600 frame takes about 0.1 ms; scrolling a 100,000-row list takes about 0.2 ms per frame. See [Performance](https://cpui.io/guides/performance/).
- **Immediate mode.** The interface is a function of the application's state. Widgets return their results where they are called, so `if ui.button("Save").clicked()` is a complete click handler, and application data never needs to be synchronized with the interface.
- **Chained styling.** Layout and appearance are set with chained methods such as `.p(24).gap(12)`. A theme is a set of named colors and sizes, with light and dark variants and five gray scales.
- **40+ UI widgets**, including sortable tables with multiple selection, trees, virtual lists, searchable selects, date and color pickers, dialogs, sheets, menus and toasts.

## Strengths, limits and where it fits

An assessment from building an Android launcher on CPUI and running it on a phone, beside what upstream measures on the desktop. Figures marked *phone* were measured with this fork on a Redmi K60 Pro (Android 14, 1440×3200, 120 Hz); the others are upstream's, on an Apple M4 Pro, from [Performance](docs/performance.md).

### Strengths

- **Small, and quick to start.** The `hello` example is a 2 MB executable whose window opens within 100 ms. The launcher is a 2.8 MB package, and uses 52 to 58 MB with the icons of 123 applications kept in memory at full resolution *(phone)*.
- **Idle costs nothing.** A window that does not change draws no frame and uses no processor time: 0 frames and 0 ms in three idle seconds *(phone)*.
- **Fast where little changes.** Only what changed is redrawn. Hovering a button takes 0.015 ms and a full 800×600 frame 0.1 ms.
- **Keeps up with a 120 Hz phone.** A scrolling frame that redraws all 4.6 million pixels takes about 5 ms from start to post, and flings and drags show 120 frames a second *(phone)*.
- **No GPU.** There are no shaders to compile and no driver to depend on, the pixels are the same on every machine, and it runs in a virtual machine or over a remote desktop.
- **A simple model.** The interface is a function of the application's state, and a widget returns its result where it is declared. There is no second copy of the state to keep in step.
- **Testable without a window.** An application runs offscreen frame by frame, and a test clicks through it and reads its pixels and its accessibility tree. The launcher's tests open a drawer, drag an icon into a group and check that the background is translucent.
- **A code base you can change.** It is small and reads straight through. What this fork adds for Android, a presenter, frame pacing, the fling curve and the safe area, was written and measured within days.

### Limits

- **Every pixel is drawn by the processor.** The cost of a frame grows with the resolution and with how much changes. The 5 ms scrolling frame above leaves little of the 8.3 ms a 120 Hz display gives; a heavier screen or a slower phone will miss frames. On the desktop, scrolling a list at 6K takes 0.5 ms on an M4 Pro and about 4.3 ms on the older PC this fork is developed on.
- **No GPU effects.** There is no blur other than shadows and no gradients yet, and video or 3D would have to be embedded as layers, which is planned and not there. Large areas that animate all the time are the wrong load for it.
- **Some shapes are costly.** A rounded outline is computed pixel by pixel: a screen of rounded group frames cost 9 ms a frame on the phone until the launcher drew them from four bars and four small corner images.
- **On Android a changed frame is redrawn whole.** What the window's buffer held is not known there, so the partial redraw of the desktop does not apply.
- **Phones are young ground.** Upstream calls iOS and Android experimental. This fork has run on one Android phone, and not on iOS. Touch follows one finger: there are no pinch or other multi-finger gestures. On Android a file dialog has no result yet, and the accessibility tree did not reach `uiautomator` on the test phone.
- **Immediate mode asks for discipline.** The interface may be declared up to three times a frame, so side effects are recorded while declaring and applied after; a widget's position is the one of the last frame; long content has to go through the list, tree or table, which build only what is in view; and a custom-drawn area needs a revision, or it is redrawn every frame.
- **Young and moving.** It is at 0.1: interfaces still change from one release to the next, there are few widgets from others, and desktop integrations such as system menus, a tray icon and global shortcuts are not there. This fork also differs from upstream, so taking its later work costs a merge.

### How fast a frame has to be

To be smooth, every frame has to be drawn and posted within one refresh of the display, so the refresh period is the hard limit. In practice leave room, and aim for two thirds of it.

| Refresh rate | One refresh (the hard limit) | A safe target (two thirds) | With room to spare (a quarter) |
|---|---|---|---|
| 60 Hz | 16.7 ms | 11 ms | 4.2 ms |
| 100 Hz | 10.0 ms | 6.7 ms | 2.5 ms |
| 120 Hz | 8.3 ms | 5.5 ms | 2.1 ms |
| 165 Hz | 6.1 ms | 4.0 ms | 1.5 ms |

The period is 1000 divided by the rate. Two thirds is a rule of thumb from the phone: the launcher's frame of about 5 ms is 60% of a 120 Hz refresh and holds 120 frames a second, while an earlier build at 6.6 ms, 79%, missed refreshes more often. The window system needs part of each refresh for itself, and scheduling is not exact. A quarter is what Winc budgets for a scrolling frame. At 165 Hz the launcher's frame would be 82% of a refresh, which has not been measured.

This is the time to draw a frame, not the delay from a finger to the screen. That delay is set by the system: on the phone at 120 Hz a frame reaches the screen 17 to 19 ms after it is posted, about two refreshes, whether it took 4 ms or 6 ms to draw.

### Where it fits

It fits:

- **Tools whose screens are mostly still**: settings panels, launchers, file managers, log viewers, dashboards and editors, such as [Winc](https://github.com/DEEIX-AI/Winc), which the renderer comes from.
- **Applications that must open at once and stay small**: tight memory or package budgets, machines without a usable GPU, kiosks, virtual machines and remote desktops.
- **Interfaces of lists, tables and trees**, where 100,000 rows cost what 100 do.
- **Small single-purpose Android applications**, where a 3 MB package and tens of megabytes of memory matter and the target phones can be tested.

It does not fit:

- **Games, video, maps and 3D**, or anything that animates large areas all the time or needs blur and gradients.
- **Content-rich phone applications** that need multi-finger gestures, the platform's accessibility, rich media or a wide range of devices today.
- **Web content**: there is no web view.
- **A team that needs a settled interface now.**

## Quick start

```toml
[dependencies]
cpui = "0.1.2"
```

```rust
use cpui::{App, Options, Ui};

#[derive(Default)]
struct Counter {
    count: u32,
    name: String,
}

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(24).gap(12).children(|ui| {
            ui.heading(format_args!("Clicked {} times", self.count));
            if ui.button("Click").primary().clicked() {
                self.count += 1;
            }
            ui.text_input(&mut self.name).placeholder("Name");
            ui.progress((f64::from(self.count) / 10.0).min(1.0)).w(200);
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::default(), Counter::default())
}
```

[Getting started](https://cpui.io/guides/guide/) builds a first application step by step.

## Widgets

| Group | Widgets |
|---|---|
| Text and display | Text, Icon, Image, Avatar, Badge, Alert, Kbd, Skeleton, Spinner, Progress, Empty |
| Inputs and controls | Button, Toggle, Toggle Group, Checkbox, Radio, Switch, Slider, Range Slider, Color Picker, Number Input, Text Input, Textarea, Select, Combobox, Date Picker, Calendar, Tabs, Sidebar Item, Collapsible, Accordion |
| Forms | Field, Form |
| Data | List, Table, Tree |
| Popups and menus | Popover, Dialog, Sheet, Drawer, Alert Dialog, Dropdown Menu, Context Menu, Menu Bar, Toast, Tooltip |
| Layout | Row, Column, Flow, Grid, Stack, Available Width, Container, Card, Resizable, Scroll, Overlay, Separator, Spacer |
| Custom drawing | Canvas, Custom |

Each widget is shown live, with its code and options, at [cpui.io/components](https://cpui.io/components/). On the desktop, run the `catalog` example.

The built-in icons are browsable at [cpui.io/icons](https://cpui.io/icons/). They are also published on their own as [`cpui-icons`](crates/cpui-icons), a crate with no dependencies that provides each icon as geometry or SVG for use with any renderer.

## Documentation

The full documentation is published at [cpui.io](https://cpui.io).

Guides:

- [Getting started](https://cpui.io/guides/guide/)
- [Layout](https://cpui.io/guides/layout/)
- [Theming](https://cpui.io/guides/theming/)
- [Internationalization](https://cpui.io/guides/i18n/)
- [Custom widgets](https://cpui.io/guides/widgets/)
- [Packaging and distribution](https://cpui.io/guides/distribution/)

Project:

- [Design](https://cpui.io/guides/design/): goals, the frame model and API principles
- [Performance](https://cpui.io/guides/performance/): performance budgets and comparisons
- [Roadmap](https://cpui.io/guides/roadmap/): platform support and planned work
- [Versioning](https://cpui.io/guides/versioning/): compatibility guarantees
- [Changelog](CHANGELOG.md)

## Examples

```bash
cargo run --release -p cpui --example hello    # text, buttons, a checkbox and an input
cargo run --release -p cpui --example gallery  # every widget, adapting to the width
cargo run --release -p cpui --example catalog  # the widget catalog, one widget per row
cargo run --release -p cpui --example list     # a virtual list of 100,000 rows
cargo run --release -p cpui --example canvas   # canvas animation
cargo run --release -p cpui --example icons    # every built-in icon, searchable
cargo run --release -p cpui --example theme    # appearance, accent, font size, radius, density
cargo run --release -p cpui --example windows  # several windows sharing one application
```

## Platforms

| Platform | Minimum | Status |
|---|---|---|
| macOS | 13 | Verified |
| Windows | 10 | Verified |
| Linux | glibc 2.28 | Verified |
| iOS | 16 | Experimental; verified in the simulator |
| Android | 8 (API 26) | Experimental; verified in the emulator |

See the [roadmap](https://cpui.io/guides/roadmap/) for details.

## Contributing

Contributions are welcome. [`CONTRIBUTING.md`](.github/CONTRIBUTING.md) covers the development setup, required checks and conventions. All participants are expected to follow the [code of conduct](.github/CODE_OF_CONDUCT.md). Security issues are reported as described in [`SECURITY.md`](.github/SECURITY.md).

## Acknowledgements

CPUI would not have been possible without these projects:

- [GPUI](https://www.gpui.rs)
- [shadcn/ui](https://ui.shadcn.com)
- [SwiftUI](https://developer.apple.com/swiftui/)
- [Tailwind CSS](https://tailwindcss.com)
- [swash](https://github.com/dfrg/swash), [winit](https://github.com/rust-windowing/winit), [softbuffer](https://github.com/rust-windowing/softbuffer) and [AccessKit](https://accesskit.dev).

## Friends

- [Winc](https://winc.si)
- [DEEIX AI](https://deeix.com)
- [LINUX DO](https://linux.do)

## License

Licensed under the [Apache License 2.0](LICENSE). The renderer was split out from [Winc](https://github.com/DEEIX-AI/Winc); see [`NOTICE`](NOTICE).
