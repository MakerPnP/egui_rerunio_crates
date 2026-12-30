//! [`Behavior::tab_bar_color_of_tile`] gives each tab bar its own background color.

use egui::{Color32, Rect, Shape, Visuals};
use egui_kittest::Harness;
use egui_tiles::{Behavior, TileId, Tiles, Tree, UiResponse};

const TAB_BAR_HEIGHT: f32 = 24.0;
const ALL_TAB_BARS: Color32 = Color32::from_rgb(1, 2, 3);
const SPECIAL_TAB_BAR: Color32 = Color32::from_rgb(4, 5, 6);

/// Has one color for all tab bars.
struct OneColor;

impl Behavior<&'static str> for OneColor {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn tab_bar_height(&self, _style: &egui::Style) -> f32 {
        TAB_BAR_HEIGHT
    }

    fn tab_bar_color(&self, _visuals: &Visuals) -> Color32 {
        ALL_TAB_BARS
    }
}

/// Has another color for the tab bar of one container.
struct ColorPerTile {
    special: TileId,
}

impl Behavior<&'static str> for ColorPerTile {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn tab_bar_height(&self, _style: &egui::Style) -> f32 {
        TAB_BAR_HEIGHT
    }

    fn tab_bar_color(&self, _visuals: &Visuals) -> Color32 {
        ALL_TAB_BARS
    }

    fn tab_bar_color_of_tile(
        &self,
        visuals: &Visuals,
        _tiles: &Tiles<&'static str>,
        tile_id: TileId,
    ) -> Color32 {
        if tile_id == self.special {
            SPECIAL_TAB_BAR
        } else {
            self.tab_bar_color(visuals)
        }
    }
}

/// Shows two tab containers side by side, and returns the color of the tab bar of each.
///
/// `make_behavior` is given the id of the second one.
fn tab_bar_colors<B: Behavior<&'static str> + 'static>(
    make_behavior: impl FnOnce(TileId) -> B,
) -> [Vec<Color32>; 2] {
    let mut tiles = Tiles::default();
    let tabs = [["a", "b"], ["c", "d"]].map(|panes| {
        let panes = panes.map(|pane| tiles.insert_pane(pane)).to_vec();
        tiles.insert_tab_tile(panes)
    });
    let root = tiles.insert_horizontal_tile(tabs.to_vec());
    let tree = Tree::new(egui::Id::unique("test"), root, tiles);

    let mut behavior = make_behavior(tabs[1]);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(
            move |ui, tree: &mut Tree<&'static str>| tree.ui(&mut behavior, ui),
            tree,
        );
    harness.run();

    tabs.map(|tile_id| {
        let rect = harness
            .state()
            .tiles
            .rect(tile_id)
            .expect("the tab container should be visible");
        let tab_bar = rect.split_top_bottom_at_y(rect.top() + TAB_BAR_HEIGHT).0;
        fills_of(&harness, tab_bar)
    })
}

/// The fill colors of everything painted with exactly the given rect.
fn fills_of(harness: &Harness<'_, Tree<&'static str>>, rect: Rect) -> Vec<Color32> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(shape) if shape.rect == rect => Some(shape.fill),
            _ => None,
        })
        .collect()
}

#[test]
fn by_default_all_tab_bars_have_the_same_color() {
    assert_eq!(
        tab_bar_colors(|_| OneColor),
        [vec![ALL_TAB_BARS], vec![ALL_TAB_BARS]]
    );
}

#[test]
fn a_tab_bar_can_have_its_own_color() {
    assert_eq!(
        tab_bar_colors(|special| ColorPerTile { special }),
        [vec![ALL_TAB_BARS], vec![SPECIAL_TAB_BAR]]
    );
}
