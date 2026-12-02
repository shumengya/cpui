//! Virtual list: only visible rows are built, laid out and drawn.

use super::{Kind, Response, Ui};
use crate::element::Content;
use crate::id::Id;
use crate::style::{Length, Sizing, Style};

/// Rows of one height in any scroll area, of which only those near view are built; the others
/// leave their space. Created by [`Ui::begin_culled`].
pub(crate) struct Culled {
    id: Id,
    node: u32,
    window: (f32, f32),
    row_height: f32,
    next: usize,
    skipped: usize,
}

impl<'a> Ui<'a> {
    /// The part of `id`'s height to build rows in: last pass's visible part and a screen's
    /// height on each side, or the window's height before it was laid out. A pass whose visible
    /// part leaves it is rebuilt.
    pub(crate) fn cull_window(&self, id: Id) -> (f32, f32) {
        match self.ctx.rects_of(id) {
            Some((visible, full)) if visible.h > 0.0 => {
                let top = visible.y - full.y;
                let margin = self.renderer.logical_size().1;
                (top - margin, top + visible.h + margin)
            }
            Some(_) => (0.0, 0.0),
            None => (0.0, self.renderer.logical_size().1),
        }
    }

    /// Opens a column of rows `row_height` tall, identified by `id`, for [`Ui::culled_row`].
    pub(crate) fn begin_culled(&mut self, id: Id, row_height: f32) -> Culled {
        let window = self.cull_window(id);
        let node = self.open(Style::column().w_fill(), Content::Box);
        Culled {
            id,
            node,
            window,
            row_height,
            next: 0,
            skipped: 0,
        }
    }

    /// Whether to build the next row: it is near view, or `keep`. The space of the rows not
    /// built before it is placed first.
    pub(crate) fn culled_row(&mut self, rows: &mut Culled, keep: bool) -> bool {
        let top = rows.next as f32 * rows.row_height;
        rows.next += 1;
        if keep || (top + rows.row_height > rows.window.0 && top < rows.window.1) {
            self.culled_gap(rows);
            true
        } else {
            rows.skipped += 1;
            false
        }
    }

    /// Gives the item just described its index among all, built or not.
    pub(crate) fn set_position(&mut self, index: usize) {
        if let Some(access) = self.ctx.access.last_mut() {
            access.position_in_set = Some(index);
        }
    }

    /// Gives the container just described the number of its items, built or not.
    pub(crate) fn set_size(&mut self, count: usize) {
        if let Some(access) = self.ctx.access.last_mut() {
            access.size_of_set = Some(count);
        }
    }

    pub(crate) fn end_culled(&mut self, mut rows: Culled) {
        self.culled_gap(&mut rows);
        self.ctx.tree.close();
        let Culled {
            id, node, window, ..
        } = rows;
        self.ctx.culled.push((id, node, window.0, window.1));
    }

    fn culled_gap(&mut self, rows: &mut Culled) {
        let h = std::mem::take(&mut rows.skipped) as f32 * rows.row_height;
        if h > 0.0 {
            self.leaf(Style::default().w_fill().h(h), (0.0, 0.0), Content::Box);
        }
    }

    /// A virtual list of `count` rows of equal height. [`List::show`] declares the visible rows.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100_000).row_height(28).fill().show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn list(&mut self, count: usize) -> List<'_, 'a> {
        let row_height = self.ctx.theme.row_height;
        List {
            ui: self,
            count,
            row_height,
            heights: None,
            scroll_by: 0.0,
            style: Style::column().w_fill(),
            stick_to_end: false,
        }
    }

    /// Scrolls the list of `list`, the result of [`List::show`] this or the previous frame, just
    /// enough to show row `row`: to its top if the row is above, to its bottom if below.
    ///
    /// Takes effect this frame, and the rows far from the view are still not declared. A row past
    /// the end shows the last row.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut jump = Some(90_000);
    /// # cpui::doctest::show(move |ui| {
    /// let list = ui.list(100_000).row_height(24).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Row {row}"));
    /// });
    /// if let Some(row) = jump.take() {
    ///     ui.scroll_to_row(&list, row);
    /// }
    /// # });
    /// ```
    pub fn scroll_to_row(&mut self, list: &Response, row: usize) {
        self.request_row(list.id, row, false);
    }

    /// Scrolls the list of `list`, the result of [`List::show`] this or the previous frame, so
    /// that row `row` is at its top, or as near as the end of the list allows: a jump to a
    /// section from an index, where [`scroll_to_row`](Ui::scroll_to_row) scrolls only as far
    /// as shows the row.
    ///
    /// Takes effect this frame, and the rows far from the view are still not declared.
    ///
    /// # Examples
    ///
    /// ```
    /// # let sections = [("A", 0), ("B", 120), ("C", 310)];
    /// # let mut jump = None;
    /// # cpui::doctest::show(move |ui| {
    /// ui.row().gap(4).children(|ui| {
    ///     for (name, first) in sections {
    ///         if ui.button(name).ghost().clicked() {
    ///             jump = Some(first);
    ///         }
    ///     }
    /// });
    /// let list = ui.list(500).row_height(24).h(240).show(|ui, row| {
    ///     ui.text(format_args!("Row {row}"));
    /// });
    /// if let Some(row) = jump.take() {
    ///     ui.scroll_row_to_top(&list, row);
    /// }
    /// # });
    /// ```
    pub fn scroll_row_to_top(&mut self, list: &Response, row: usize) {
        self.request_row(list.id, row, true);
    }

    fn request_row(&mut self, list: Id, row: usize, top: bool) {
        let requests = &mut self.ctx.row_requests;
        match requests.iter_mut().find(|(id, ..)| *id == list) {
            Some(request) => (request.1, request.2) = (row, top),
            None => requests.push((list, row, top)),
        }
        self.ctx.relayout = true;
    }

    /// Calls `row` for visible rows only, keyed by index. With `hit`, the list takes the pointer
    /// below its rows. Returns the list's id and the start of the row widgets in `widgets`.
    pub(crate) fn virtual_list(
        &mut self,
        rows: Rows<'_>,
        style: Style,
        hit: bool,
        mut row: impl FnMut(&mut Ui<'a>, usize),
    ) -> (Id, usize) {
        let count = rows.count;
        let id = self.next_id(Kind::List);
        let fallback = self.renderer.logical_size().1;
        let request = self.ctx.row_requests.iter().position(|&(list, ..)| list == id);
        if let Some(at) = request {
            let (_, index, to_top) = self.ctx.row_requests.swap_remove(at);
            let state = self.ctx.scroll.entry(id).or_default();
            let viewport = if state.viewport > 0.0 {
                state.viewport
            } else {
                fallback
            };
            // To the top, or the least scroll that shows the whole row; the layout clamps it to
            // the end.
            let index = index.min(count.saturating_sub(1));
            let top = rows.top(index);
            let bottom = top + if count > 0 { rows.height(index) } else { 0.0 };
            if to_top || top < state.offset {
                state.offset = top;
            } else if bottom > state.offset + viewport {
                state.offset = bottom - viewport;
            }
        }
        // A distance applies once a frame, however many passes the frame takes.
        let by = if self.ctx.resumed {
            0.0
        } else {
            rows.scroll_by
        };
        if by != 0.0 {
            let state = self.ctx.scroll.entry(id).or_default();
            let end = match state.viewport > 0.0 {
                true => (rows.top(count) - state.viewport).max(0.0),
                false => f32::MAX,
            };
            state.offset = (state.offset + by).clamp(0.0, end);
        }
        if request.is_some() || by != 0.0 {
            self.ctx.stop_fling(id);
        }
        let state = self.scroll_state(id);
        let (offset, viewport) = (state.offset, state.viewport);
        let viewport = if viewport > 0.0 { viewport } else { fallback };
        let (first, last) = rows.visible(offset, viewport);
        let (before, after) = (rows.top(first), rows.below(last));

        let node = self.open(
            Style {
                clip: true,
                gap: 0.0,
                ..style
            },
            Content::Box,
        );
        self.ctx.tree.nodes[node as usize].scroll = offset;
        self.ctx.scrollers.push((id, node));
        if hit {
            self.ctx.widgets.push((id, node));
        }
        let widgets = self.ctx.widgets.len();
        self.leaf(Style::default().h(before), (0.0, 0.0), Content::Box);
        let single_line = std::mem::replace(&mut self.single_line, true);
        for index in first..last {
            self.open(Style::row().w_fill().h(rows.height(index)), Content::Box);
            self.nested(id.with(index), |ui| row(ui, index));
            self.ctx.tree.close();
        }
        self.single_line = single_line;
        self.leaf(Style::default().h(after), (0.0, 0.0), Content::Box);
        self.scrollbar(id, state);
        self.ctx.tree.close();
        (id, widgets)
    }
}

/// The rows of a virtual list: how many, how tall, and how far to scroll this frame.
#[derive(Clone, Copy)]
pub(crate) struct Rows<'h> {
    count: usize,
    /// The height of every row, unless `heights` gives one for each.
    row_height: f32,
    heights: Option<&'h [f32]>,
    scroll_by: f32,
}

impl Rows<'_> {
    /// `count` rows, each `row_height` tall.
    pub(crate) fn equal(count: usize, row_height: f32) -> Rows<'static> {
        Rows {
            count,
            row_height,
            heights: None,
            scroll_by: 0.0,
        }
    }

    fn height(&self, row: usize) -> f32 {
        self.heights.map_or(self.row_height, |heights| heights[row])
    }

    /// Returns the distance from the top of the list to the top of `row`, or to the end of the
    /// list for a row past it.
    fn top(&self, row: usize) -> f32 {
        let row = row.min(self.count);
        match self.heights {
            Some(heights) => heights[..row].iter().sum(),
            None => row as f32 * self.row_height,
        }
    }

    /// Returns the height of the rows from `row` on.
    fn below(&self, row: usize) -> f32 {
        match self.heights {
            Some(heights) => heights[row..].iter().sum(),
            None => (self.count - row) as f32 * self.row_height,
        }
    }

    /// Returns the rows to build with `viewport` showing from `offset` on: those in view and
    /// one more.
    fn visible(&self, offset: f32, viewport: f32) -> (usize, usize) {
        let count = self.count;
        let Some(heights) = self.heights else {
            // Negative values and NaN become 0.
            let first = ((offset / self.row_height).floor() as usize).min(count);
            let last = (((offset + viewport) / self.row_height).ceil() as usize + 1).min(count);
            return (first, last);
        };
        let (mut top, mut row) = (0.0, 0);
        while row < count && top + heights[row] <= offset {
            top += heights[row];
            row += 1;
        }
        let first = row;
        while row < count && top < offset + viewport {
            top += heights[row];
            row += 1;
        }
        (first, (row + 1).min(count))
    }
}

/// A virtual list being declared; created by [`Ui::list`]. It fills its container's width by
/// default.
///
/// # Examples
///
/// ```
/// # cpui::doctest::show(move |ui| {
/// ui.list(1000).row_height(24).h(240).show(|ui, row| {
///     ui.text(format_args!("Line {}", row + 1));
/// });
/// # });
/// ```
#[must_use = "a list is placed by `show`"]
pub struct List<'u, 'a> {
    ui: &'u mut Ui<'a>,
    count: usize,
    row_height: f32,
    heights: Option<&'u [f32]>,
    scroll_by: f32,
    style: Style,
    stick_to_end: bool,
}

impl<'u, 'a> List<'u, 'a> {
    /// The row height in logical pixels. The default is the theme's row height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).row_height(20).h(200).show(|ui, row| {
    ///     ui.text(row).text_sm();
    /// });
    /// # });
    /// ```
    pub fn row_height(mut self, height: impl Length) -> Self {
        self.row_height = height.px().max(1.0);
        self
    }

    /// The height of each row in logical pixels, for rows of different heights, such as a
    /// heading above each group of items. [`row_height`](List::row_height) is then unused.
    ///
    /// The heights are added up every frame to find the rows in view. Keep them in the
    /// application's state rather than collecting them each frame.
    ///
    /// # Panics
    ///
    /// Panics in debug builds unless there is one height per row; a release build then keeps
    /// to the one row height.
    ///
    /// # Examples
    ///
    /// ```
    /// # let groups = [("Fruit", 3), ("Vegetables", 5)];
    /// // A heading of 32 before the 24 tall items of each group.
    /// let heights: Vec<f32> = groups
    ///     .iter()
    ///     .flat_map(|&(_, items)| std::iter::once(32.0).chain(std::iter::repeat_n(24.0, items)))
    ///     .collect();
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(heights.len()).row_heights(&heights).h(200).show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn row_heights(mut self, heights: &'u [f32]) -> Self {
        self.heights = Some(heights);
        self
    }

    /// Scrolls the list by `distance` logical pixels this frame, down for a positive distance,
    /// and no further than its ends. For scrolling it while something is dragged near its top
    /// or bottom edge.
    ///
    /// # Examples
    ///
    /// ```
    /// # let (dragging, near_bottom) = (true, true);
    /// # let mut last = std::time::Duration::ZERO;
    /// # cpui::doctest::show(move |ui| {
    /// // 600 logical pixels a second while an item is dragged over the bottom edge.
    /// let seconds = (ui.elapsed() - last).as_secs_f32().min(0.05);
    /// last = ui.elapsed();
    /// let distance = if dragging && near_bottom { 600.0 * seconds } else { 0.0 };
    /// if distance != 0.0 {
    ///     ui.request_repaint();
    /// }
    /// ui.list(1000).h(240).scroll_by(distance).show(|ui, row| {
    ///     ui.text(format_args!("Line {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn scroll_by(mut self, distance: f32) -> Self {
        self.scroll_by = distance;
        self
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).w(160).h(200).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.style = self.style.w(width);
        self
    }

    /// The height; a plain length is a fixed height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).h(240).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn h(mut self, height: impl Into<Sizing>) -> Self {
        self.style = self.style.h(height);
        self
    }

    /// Takes the remaining height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.column().fill().children(|ui| {
    ///     ui.heading("Log");
    ///     ui.list(500).h_fill().show(|ui, row| {
    ///         ui.text(row);
    ///     });
    /// });
    /// # });
    /// ```
    pub fn h_fill(mut self) -> Self {
        self.style = self.style.h_fill();
        self
    }

    /// Takes the remaining width and height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(500).fill().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn fill(mut self) -> Self {
        self.style = self.style.fill();
        self
    }

    /// A 1 logical pixel border in the theme's [`border`](crate::Theme::border) color.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).h(200).bordered().rounded_md().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn bordered(mut self) -> Self {
        self.style = self.style.border(1, self.ui.ctx.theme.border);
        self
    }

    /// The theme's control [`radius`](crate::Theme::radius).
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).h(200).bordered().rounded_md().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn rounded_md(mut self) -> Self {
        self.style = self.style.rounded(self.ui.ctx.theme.radius);
        self
    }

    /// Replaces the list's style with `style`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::Style;
    /// # cpui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let framed = Style::column().w_fill().h(200).border(1, t.border).rounded(t.radius);
    /// ui.list(50).style(framed).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Keeps the list at its last row while it is there. Rows added at the end stay in view, as
    /// in a chat or a log, until the user scrolls away, and follow again once they scroll back.
    /// The list starts at its end.
    ///
    /// # Examples
    ///
    /// ```
    /// # let messages = vec!["Started", "Waiting for approval"];
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(messages.len()).h(240).stick_to_end().show(|ui, row| {
    ///     ui.text(messages[row]);
    /// });
    /// # });
    /// ```
    pub fn stick_to_end(mut self) -> Self {
        self.stick_to_end = true;
        self
    }

    /// Places the list and returns its interaction result. `row` is called only for the visible
    /// rows, each keyed by its index. At any scroll position only one screen of rows is built,
    /// laid out and drawn.
    ///
    /// As with containers, the pointer over a widget in a row counts as over the list. Pass the
    /// result to [`Ui::context_menu`] for a context menu on the list.
    ///
    /// # Examples
    ///
    /// ```
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # cpui::doctest::show(move |ui| {
    /// let list = ui.list(names.len()).h(120).show(|ui, row| {
    ///     ui.text(names[row]);
    /// });
    /// ui.context_menu(&list).children(|ui| {
    ///     ui.menu_item("Copy all");
    /// });
    /// # });
    /// ```
    pub fn show(self, row: impl FnMut(&mut Ui<'a>, usize)) -> Response {
        let ui = self.ui;
        let live = !ui.disabled;
        let matching = self.heights.filter(|heights| heights.len() == self.count);
        debug_assert!(
            self.heights.is_none() || matching.is_some(),
            "`row_heights` needs one height for each of the {} rows",
            self.count
        );
        let rows = Rows {
            count: self.count,
            row_height: self.row_height,
            heights: matching,
            scroll_by: self.scroll_by,
        };
        let (id, widgets) = ui.virtual_list(rows, self.style, live, row);
        if self.stick_to_end {
            ui.ctx.sticky.push(id);
        }
        let mut response = ui.respond(id);
        response.hovered = live && ui.within(id, widgets, ui.ctx.hot);
        response.pressed = live && ui.within(id, widgets, ui.ctx.active);
        response.secondary_clicked = live && ui.within(id, widgets, ui.ctx.secondary);
        response
    }
}
