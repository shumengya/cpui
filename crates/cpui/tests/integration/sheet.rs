//! Sheets: a modal panel along an edge of the window, opened and closed as a dialog is.

use crate::common;

use std::time::{Duration, Instant};

use common::Driver;
use cpui::accesskit::Role;
use cpui::{App, Context, Key, Offscreen, Side, Style, Theme, Ui};

struct Page(Side);

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(20)).children(|ui| {
            if ui.button("Open").clicked() {
                ui.open_dialog("panel");
            }
            ui.sheet("panel").title("Panel").side(self.0).size(200).children(|ui| {
                ui.spacer();
                if ui.button("Done").clicked() {
                    ui.close_dialog("panel");
                }
            });
        });
    }
}

fn open(side: Side) -> Driver<Page> {
    let mut d = Driver::with_size(Page(side), 600.0, 400.0);
    d.click(Role::Button, "Open");
    d.frame();
    d
}

fn is_open(d: &Driver<Page>) -> bool {
    d.nodes().iter().any(|(_, n)| n.role() == Role::Dialog)
}

#[test]
fn a_sheet_floats_beside_its_edge() {
    let rect = |side| {
        let d = open(side);
        let b = d.first(Role::Dialog).bounds().unwrap();
        (b.x0, b.y0, b.width(), b.height())
    };
    // In a 600 × 400 window, a sheet 200 deep keeps 8 off every edge of the window.
    let (w, h, size, gap) = (600.0, 400.0, 200.0, 8.0);
    assert_eq!(
        rect(Side::Right),
        (w - size - gap, gap, size, h - 2.0 * gap)
    );
    assert_eq!(rect(Side::Left), (gap, gap, size, h - 2.0 * gap));
    assert_eq!(rect(Side::Top), (gap, gap, w - 2.0 * gap, size));
    assert_eq!(
        rect(Side::Bottom),
        (gap, h - size - gap, w - 2.0 * gap, size)
    );
}

#[test]
fn escape_the_scrim_and_its_own_button_close_it() {
    let mut d = open(Side::Right);
    assert!(is_open(&d));
    assert_eq!(d.first(Role::Dialog).label(), Some("Panel"));
    d.key(Key::Escape);
    d.frame();
    assert!(!is_open(&d), "Escape");

    let mut d = open(Side::Right);
    // Outside the sheet, on the scrim.
    d.click_at((100.0, 300.0));
    d.frame();
    assert!(!is_open(&d), "a click on the scrim");

    let mut d = open(Side::Right);
    d.click(Role::Button, "Done");
    d.frame();
    assert!(!is_open(&d), "its own button");
}

#[test]
fn what_is_under_an_open_sheet_takes_no_clicks() {
    let mut d = Driver::with_size(Page(Side::Right), 600.0, 400.0);
    let trigger = common::center(&d.node(Role::Button, "Open"));
    d.click_at(trigger);
    d.frame();
    assert!(is_open(&d));
    // The button that opened it is under the scrim: the click closes the sheet, and does not
    // open it again.
    d.click_at(trigger);
    d.frame();
    assert!(!is_open(&d));
}

#[test]
fn a_spacer_pushes_the_buttons_to_the_bottom() {
    let d = open(Side::Right);
    let sheet = d.first(Role::Dialog).bounds().unwrap();
    let done = d.node(Role::Button, "Done").bounds().unwrap();
    // Down to the sheet's padding.
    assert!(
        sheet.y1 - done.y1 < 30.0,
        "{} under the button",
        sheet.y1 - done.y1
    );
}

#[test]
fn closing_returns_focus_to_the_button_that_opened_it() {
    let focused = |d: &Driver<Page>| d.ctx.accessibility().focus;
    let mut d = open(Side::Right);
    d.click(Role::Button, "Done");
    d.frame();
    assert_eq!(focused(&d), d.id(Role::Button, "Open"), "its own button");

    let mut d = open(Side::Right);
    d.key(Key::Escape);
    d.frame();
    assert_eq!(focused(&d), d.id(Role::Button, "Open"), "Escape");
}

/// Halfway in, the panel is its own color: it slides in opaque rather than fading in too.
#[test]
fn a_sheet_slides_in_without_fading() {
    let mut target = Offscreen::new(600.0, 400.0, 1.0).unwrap();
    let mut app = Page(Side::Right);
    let mut ctx = Context::new(Theme::dark());
    let (start, mut ms) = (Instant::now(), 0);
    let mut frame = |ctx: &mut Context, target: &mut Offscreen, app: &mut Page| {
        ms += 16;
        ctx.input.time = Some(start + Duration::from_millis(ms));
        ctx.frame(target, app);
    };
    frame(&mut ctx, &mut target, &mut app);
    let nodes = ctx.accessibility().nodes;
    let open = nodes.iter().find(|(_, n)| n.label() == Some("Open")).unwrap();
    ctx.input.pointer = Some(common::center(&open.1));
    ctx.input.pressed = true;
    frame(&mut ctx, &mut target, &mut app);
    ctx.input.released = true;
    frame(&mut ctx, &mut target, &mut app);
    ctx.input.pointer = None;

    // At rest the sheet's left edge is 600 − 200 − 8 from the window's.
    let left = |ctx: &Context| {
        let nodes = ctx.accessibility().nodes;
        let dialog = nodes.iter().find(|(_, n)| n.role() == Role::Dialog)?;
        Some(dialog.1.bounds()?.x0 as f32)
    };
    let mut sliding = None;
    for _ in 0..20 {
        frame(&mut ctx, &mut target, &mut app);
        if let Some(x) = left(&ctx).filter(|&x| x < 560.0) {
            sliding = Some(x);
            break;
        }
    }
    let x = sliding.expect("the sheet did not come in");
    assert!(x > 393.0, "the sheet is already at rest, at {x}");
    let snapshot = target.snapshot();
    let pixel = snapshot.pixels[200 * snapshot.width as usize + x as usize + 20];
    assert_eq!(pixel, 0xff1f_1f23, "the panel is {pixel:08x}");
}
