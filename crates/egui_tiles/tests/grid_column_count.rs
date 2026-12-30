//! [`num_columns_heuristic`] tells how many columns an automatic grid will have, without showing it.

use egui::Vec2;
use egui_kittest::Harness;
use egui_tiles::{Behavior, TileId, Tiles, Tree, UiResponse, num_columns_heuristic};

/// Keeps the default [`Behavior::grid_auto_column_count`].
struct TestBehavior;

impl Behavior<usize> for TestBehavior {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut usize) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &usize) -> egui::WidgetText {
        pane.to_string().into()
    }
}

/// Lay out a grid of `n` panes, and return its size and how many columns it got.
fn show_grid(n: usize, window_size: Vec2) -> (Vec2, usize) {
    let mut tiles = Tiles::default();
    let panes: Vec<TileId> = (0..n).map(|i| tiles.insert_pane(i)).collect();
    let root = tiles.insert_grid_tile(panes.clone());
    let tree = Tree::new(egui::Id::unique("test"), root, tiles);

    let mut harness = Harness::builder().with_size(window_size).build_ui_state(
        |ui, tree: &mut Tree<usize>| tree.ui(&mut TestBehavior, ui),
        tree,
    );
    harness.run();

    let rect_of = |tile_id| {
        harness
            .state()
            .tiles
            .rect(tile_id)
            .expect("all tiles should be visible")
    };
    let top = rect_of(panes[0]).top();
    let num_columns = panes
        .iter()
        .filter(|&&pane| rect_of(pane).top() == top)
        .count();
    (rect_of(root).size(), num_columns)
}

#[test]
fn the_heuristic_predicts_the_columns_of_a_grid() {
    let gap = TestBehavior.gap_width(&egui::Style::default());
    let aspect_ratio = TestBehavior.ideal_tile_aspect_ratio();
    let mut seen = std::collections::BTreeSet::new();

    for window_size in [
        egui::vec2(800.0, 600.0),
        egui::vec2(1600.0, 300.0),
        egui::vec2(300.0, 1200.0),
    ] {
        for n in 2..=9 {
            let (grid_size, num_columns) = show_grid(n, window_size);
            assert_eq!(
                num_columns_heuristic(n, grid_size, gap, aspect_ratio),
                num_columns,
                "{n} panes in {grid_size:?}"
            );
            seen.insert(num_columns);
        }
    }

    assert!(
        2 < seen.len(),
        "the grids should have had different numbers of columns, but only had {seen:?}"
    );
}
