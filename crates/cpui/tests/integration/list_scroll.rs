//! Lists: rows of different heights, and scrolling from the application.

use cpui::{App, Context, Offscreen, Theme, Ui};

/// A list 200 tall of rows 20 tall, unless `heights` gives each its own.
#[derive(Default)]
struct Rows {
    count: usize,
    heights: Option<Vec<f32>>,
    /// A row to put at the top, and one to scroll into view.
    to_top: Option<usize>,
    show: Option<usize>,
    scroll_by: f32,
    built: Vec<usize>,
}

impl App for Rows {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.built.clear();
        let built = &mut self.built;
        let mut list = ui.list(self.count).row_height(20).h(200);
        if let Some(heights) = &self.heights {
            list = list.row_heights(heights);
        }
        let list = list.scroll_by(self.scroll_by).show(|ui, row| {
            built.push(row);
            ui.text(row);
        });
        if let Some(row) = self.to_top.take() {
            ui.scroll_row_to_top(&list, row);
        }
        if let Some(row) = self.show.take() {
            ui.scroll_to_row(&list, row);
        }
    }
}

struct Run {
    target: Offscreen,
    ctx: Context,
    app: Rows,
}

impl Run {
    fn new(app: Rows) -> Run {
        Run {
            target: Offscreen::new(300.0, 200.0, 1.0).unwrap(),
            ctx: Context::new(Theme::light()),
            app,
        }
    }

    /// Draws a frame with the requests set on the app, then one without them.
    fn frames(&mut self) {
        self.ctx.frame(&mut self.target, &mut self.app);
        self.app.scroll_by = 0.0;
        self.ctx.frame(&mut self.target, &mut self.app);
    }

    fn wheel(&mut self, distance: f32) {
        self.ctx.input.pointer = Some((100.0, 100.0));
        self.ctx.input.scroll = distance;
        self.frames();
    }

    fn built(&self) -> (usize, usize) {
        (self.app.built[0], *self.app.built.last().unwrap())
    }
}

#[test]
fn a_row_goes_to_the_top_and_the_list_scrolls_on_from_there() {
    // In the list's first frame too, before its height is known.
    let mut run = Run::new(Rows {
        count: 1000,
        to_top: Some(500),
        ..Rows::default()
    });
    run.frames();
    assert_eq!(run.built().0, 500);
    run.wheel(40.0);
    assert_eq!(run.built().0, 502);
    // A row that is in view goes to the top as well, where showing it would not scroll.
    run.app.to_top = Some(506);
    run.frames();
    assert_eq!(run.built().0, 506);
    // A row near or past the end stops at the bottom: ten rows fit.
    run.app.to_top = Some(5000);
    run.frames();
    assert_eq!(run.built(), (990, 999));
    run.app.to_top = Some(0);
    run.frames();
    assert_eq!(run.built().0, 0);
}

#[test]
fn rows_of_different_heights_are_built_only_near_view() {
    // Even rows are 40 tall and odd ones 20: 3000 in all.
    let heights = (0..100).map(|row| if row % 2 == 0 { 40.0 } else { 20.0 }).collect();
    let mut run = Run::new(Rows {
        count: 100,
        heights: Some(heights),
        ..Rows::default()
    });
    run.frames();
    // Rows 0 to 6 start above 200; one more is built.
    assert_eq!(run.built(), (0, 7));
    // Row 10 starts at 300.
    run.app.to_top = Some(10);
    run.frames();
    assert_eq!(run.built().0, 10);
    run.wheel(60.0);
    assert_eq!(run.built().0, 12);
    // Showing a row above scrolls to its top: row 2 starts at 60.
    run.app.show = Some(2);
    run.frames();
    assert_eq!(run.built().0, 2);
    // Showing one below scrolls until its bottom is in view: row 20 ends at 640, so the list
    // shows from 440 on, inside row 14.
    run.app.show = Some(20);
    run.frames();
    assert_eq!(run.built().0, 14);
    assert!(run.app.built.contains(&20));
    // At the end the list shows from 2800 on, where row 93 starts.
    run.wheel(1.0e9);
    assert_eq!(run.built(), (93, 99));
}

#[test]
fn scroll_by_moves_once_a_frame_and_stops_at_the_ends() {
    let mut run = Run::new(Rows {
        count: 1000,
        ..Rows::default()
    });
    run.frames();
    // A press builds the frame twice; the distance is applied once.
    run.ctx.input.pointer = Some((100.0, 100.0));
    (run.ctx.input.pressed, run.ctx.input.down) = (true, true);
    run.app.scroll_by = 30.0;
    run.frames();
    assert_eq!(run.built().0, 1);
    run.app.scroll_by = 30.0;
    run.frames();
    assert_eq!(run.built().0, 3);
    run.app.scroll_by = 1.0e9;
    run.frames();
    assert_eq!(run.built(), (990, 999));
    run.app.scroll_by = -1.0e9;
    run.frames();
    assert_eq!(run.built().0, 0);
}
