//! [`Behavior::tab_hover_cursor_icon`] applies to the whole tab bar: both the tabs, and the
//! background that the whole tab container can be dragged by.

use egui::{CursorIcon, Pos2, Rect};
use egui_kittest::{Harness, kittest::Queryable as _};
use egui_tiles::{Behavior, TileId, Tiles, Tree, UiResponse};

/// Keeps the default cursor.
struct DefaultCursor;

impl Behavior<&'static str> for DefaultCursor {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }
}

/// Shows a cursor of its own over tabs.
struct CustomCursor;

impl Behavior<&'static str> for CustomCursor {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn tab_hover_cursor_icon(&self) -> CursorIcon {
        CursorIcon::PointingHand
    }
}

/// Two tab containers side by side. Neither is the root, so both can be dragged by their tab bar.
fn harness(
    mut behavior: impl Behavior<&'static str> + 'static,
) -> Harness<'static, Tree<&'static str>> {
    let mut tiles = Tiles::default();
    let tabs = [["a", "b"], ["c", "d"]].map(|panes| {
        let panes = panes.map(|pane| tiles.insert_pane(pane)).to_vec();
        tiles.insert_tab_tile(panes)
    });
    let root = tiles.insert_horizontal_tile(tabs.to_vec());
    let tree = Tree::new(egui::Id::unique("test"), root, tiles);

    let mut harness = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(
            move |ui, tree: &mut Tree<&'static str>| tree.ui(&mut behavior, ui),
            tree,
        );
    harness.run();
    harness
}

fn tab_rect(harness: &Harness<'_, Tree<&'static str>>, name: &str) -> Rect {
    harness.get_by_label(name).rect()
}

/// A place on the tab bar holding `a` and `b`, to the right of both tabs.
fn tab_bar_background(harness: &Harness<'_, Tree<&'static str>>) -> Pos2 {
    tab_rect(harness, "b").right_center() + egui::vec2(50.0, 0.0)
}

fn cursor_at(harness: &mut Harness<'_, Tree<&'static str>>, pos: Pos2) -> CursorIcon {
    harness.hover_at(pos);
    harness.run();
    harness.output().platform_output.cursor_icon
}

#[test]
fn the_default_is_a_grab_cursor_over_tabs_and_tab_bar() {
    let mut harness = harness(DefaultCursor);
    let tab = tab_rect(&harness, "a").center();
    let background = tab_bar_background(&harness);

    assert_eq!(cursor_at(&mut harness, tab), CursorIcon::Grab);
    assert_eq!(cursor_at(&mut harness, background), CursorIcon::Grab);
}

#[test]
fn a_custom_cursor_is_used_over_tabs_and_tab_bar() {
    let mut harness = harness(CustomCursor);
    let tab = tab_rect(&harness, "a").center();
    let background = tab_bar_background(&harness);

    assert_eq!(cursor_at(&mut harness, tab), CursorIcon::PointingHand);
    assert_eq!(
        cursor_at(&mut harness, background),
        CursorIcon::PointingHand
    );
}

/// The custom cursor is only for hovering: while dragging, the cursor shows that.
#[test]
fn dragging_by_tab_or_tab_bar_shows_the_grabbing_cursor() {
    for drag_tab in [true, false] {
        let mut harness = harness(CustomCursor);
        let from = if drag_tab {
            tab_rect(&harness, "a").center()
        } else {
            tab_bar_background(&harness)
        };

        harness.drag_at(from);
        harness.step();

        assert_eq!(
            cursor_at(&mut harness, from + egui::vec2(0.0, 200.0)),
            CursorIcon::Grabbing,
            "drag_tab: {drag_tab}"
        );
    }
}
