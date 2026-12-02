//! Icons, images and avatars are decoration unless their response is read: a click on one goes
//! to the container around it.

use crate::common;

use common::Driver;
use cpui::accesskit::Role;
use cpui::{App, Bitmap, IconName, Ui};

struct Page {
    bitmap: Bitmap,
    /// Clicks on the card, and on the image and the icon whose responses are read.
    clicks: [u32; 3],
}

impl App for Page {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(20).gap(20).children(|ui| {
            let card = ui.row().gap(8).p(8);
            let (_, card) = card.children_with_response(|ui| {
                ui.image(&self.bitmap).size(40, 40).alt("Cover");
                ui.icon(IconName::Folder).size(40);
                ui.avatar("Ada Lovelace");
                ui.text("Report");
            });
            self.clicks[0] += u32::from(card.clicked());
            ui.row().gap(8).children(|ui| {
                let image = ui.image(&self.bitmap).size(40, 40).alt("Button");
                self.clicks[1] += u32::from(image.clicked());
                self.clicks[2] += u32::from(ui.icon(IconName::Trash).size(40).clicked());
            });
        });
    }
}

fn page() -> Driver<Page> {
    let bitmap = Bitmap::from_rgba(2, 2, vec![255; 16]).unwrap();
    Driver::new(Page {
        bitmap,
        clicks: [0; 3],
    })
}

#[test]
fn a_click_on_an_image_an_icon_or_an_avatar_reaches_the_container() {
    let mut d = page();
    // The image, the icon and the avatar, each 40 wide with 8 between, from (28, 28).
    for (i, x) in [48.0, 96.0, 140.0].into_iter().enumerate() {
        d.click_at((x, 48.0));
        d.frame();
        assert_eq!(d.app.clicks, [i as u32 + 1, 0, 0], "at {x}");
    }
}

#[test]
fn an_image_or_an_icon_whose_response_is_read_takes_the_click() {
    let mut d = page();
    let image = d.node(Role::Image, "Button");
    d.click_node(&image);
    d.frame();
    assert_eq!(d.app.clicks, [0, 1, 0]);
    let b = image.bounds().unwrap();
    d.click_at((b.x1 as f32 + 8.0 + 20.0, ((b.y0 + b.y1) / 2.0) as f32));
    d.frame();
    assert_eq!(d.app.clicks, [0, 1, 1]);
}
