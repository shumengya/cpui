//! Insets: system bars, a notch or the keyboard cover the window's edges. Dialogs, sheets, drawers
//! and menus stay out of them.

use crate::common;

use common::Driver;
use cpui::accesskit::Role;
use cpui::{App, Edges, Side, Ui};

struct Page(Side);

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().fill().p(20).children(|ui| {
            for key in ["Dialog", "Sheet", "Drawer"] {
                if ui.button(key).clicked() {
                    ui.open_dialog(key);
                }
            }
            ui.dialog("Dialog").title("A dialog").children(|ui| drop(ui.text("Body")));
            let sheet = ui.sheet("Sheet").title("A sheet").side(self.0).size(200);
            sheet.children(|ui| drop(ui.text("Body")));
            ui.drawer("Drawer").title("A drawer").children(|ui| drop(ui.button("Submit")));
            ui.spacer();
            let more = ui.button("More").response();
            ui.dropdown_menu(&more).children(|ui| {
                ui.menu_item("Rename");
                ui.menu_item("Delete");
            });
        });
    }
}

/// A 600 × 400 window with `insets`, after a click on the button `open`.
fn opened(side: Side, insets: Edges, open: &str) -> Driver<Page> {
    let mut d = Driver::with_size(Page(side), 600.0, 400.0);
    d.ctx.set_insets(insets);
    d.frame();
    d.frame();
    d.click(Role::Button, open);
    d.frame();
    d
}

/// A status bar and a notch at the top, a navigation bar at the bottom, cutouts at the sides.
const BARS: Edges = Edges {
    left: 10.0,
    right: 20.0,
    top: 40.0,
    bottom: 30.0,
};

#[test]
fn a_sheet_floats_inside_the_safe_area() {
    let rect = |side| {
        let d = opened(side, BARS, "Sheet");
        let b = d.node(Role::Dialog, "A sheet").bounds().unwrap();
        (b.x0, b.y0, b.width(), b.height())
    };
    // 8 from every edge of the safe area it is beside: 570 × 330 at (10, 40).
    assert_eq!(rect(Side::Right), (372.0, 48.0, 200.0, 314.0));
    assert_eq!(rect(Side::Left), (18.0, 48.0, 200.0, 314.0));
    assert_eq!(rect(Side::Top), (18.0, 48.0, 554.0, 200.0));
    assert_eq!(rect(Side::Bottom), (18.0, 162.0, 554.0, 200.0));
}

#[test]
fn a_dialog_is_in_the_middle_of_the_safe_area() {
    let d = opened(Side::Right, BARS, "Dialog");
    let b = d.node(Role::Dialog, "A dialog").bounds().unwrap();
    assert!(((b.x0 + b.x1) / 2.0 - 295.0).abs() < 1.0, "{b:?}");
    assert!(((b.y0 + b.y1) / 2.0 - 205.0).abs() < 1.0, "{b:?}");
}

#[test]
fn a_drawer_reaches_the_bottom_and_its_content_ends_above_the_inset() {
    let d = opened(Side::Right, BARS, "Drawer");
    let panel = d.node(Role::Dialog, "A drawer").bounds().unwrap();
    assert!(panel.y1 >= 400.0, "{panel:?}");
    let button = d.node(Role::Button, "Submit").bounds().unwrap();
    assert!(button.y1 <= 370.0, "{button:?}");
}

#[test]
fn a_menu_opens_above_a_trigger_that_is_just_over_the_keyboard() {
    // The keyboard covers the bottom 100: below the trigger only the window has room.
    let keyboard = Edges {
        bottom: 100.0,
        ..Edges::default()
    };
    let d = opened(Side::Right, keyboard, "More");
    let trigger = d.node(Role::Button, "More").bounds().unwrap();
    let menu = d.first(Role::Menu).bounds().unwrap();
    assert!(menu.y1 <= trigger.y0, "{menu:?} over {trigger:?}");
    assert!(menu.y0 >= 0.0, "{menu:?}");
}
