//! [`Behavior::allows_drops_outside_tree`] decides what happens to a tile that is released outside
//! of the tree.

use egui::Pos2;
use egui_kittest::{Harness, kittest::Queryable as _};
use egui_tiles::{Behavior, Container, EditAction, Tile, TileId, Tiles, Tree, UiResponse};

/// Keeps the default, which is to allow the drops.
#[derive(Default)]
struct DefaultBehavior {
    num_drops: usize,
}

impl Behavior<&'static str> for DefaultBehavior {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn on_edit(&mut self, edit_action: EditAction) {
        if edit_action == EditAction::TileDropped {
            self.num_drops += 1;
        }
    }
}

/// Refuses drops outside of the tree.
#[derive(Default)]
struct InsideOnly {
    num_drops: usize,
}

impl Behavior<&'static str> for InsideOnly {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn on_edit(&mut self, edit_action: EditAction) {
        if edit_action == EditAction::TileDropped {
            self.num_drops += 1;
        }
    }

    fn allows_drops_outside_tree(&self) -> bool {
        false
    }
}

struct App<B> {
    tree: Tree<&'static str>,
    behavior: B,
}

impl<B> App<B> {
    /// The names of the tabs in the root container, in order,
    /// or `None` if the root is no longer a tab container with only panes in it.
    fn tabs(&self) -> Option<Vec<&'static str>> {
        let Tile::Container(Container::Tabs(tabs)) = self.tree.tiles.get(self.tree.root()?)? else {
            return None;
        };
        tabs.children
            .iter()
            .map(|&child| self.tree.tiles.get_pane(&child).copied())
            .collect()
    }
}

/// Well inside of the tree, at the bottom, where a drop splits the tree.
const INSIDE: Pos2 = egui::pos2(200.0, 380.0);

/// Below the tree, but inside of the window.
const OUTSIDE: Pos2 = egui::pos2(200.0, 550.0);

/// Three tabs, in a tree that leaves space around it.
fn harness<B: Behavior<&'static str> + Default + 'static>() -> Harness<'static, App<B>> {
    let mut tiles = Tiles::default();
    let panes = ["a", "b", "c"].map(|pane| tiles.insert_pane(pane)).to_vec();
    let root = tiles.insert_tab_tile(panes);
    let mut tree = Tree::new(egui::Id::unique("test"), root, tiles);
    tree.set_width(400.0);
    tree.set_height(400.0);

    let mut harness = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(
            |ui, app: &mut App<B>| app.tree.ui(&mut app.behavior, ui),
            App {
                tree,
                behavior: B::default(),
            },
        );
    harness.run();
    assert_eq!(
        harness.state().tabs(),
        Some(vec!["a", "b", "c"]),
        "setup: the root should be a container with three tabs"
    );
    harness
}

/// Drag the tab `a` through all of the given points, and release it at the last one.
fn drag_tab_a<B>(harness: &mut Harness<'_, App<B>>, path: &[Pos2]) {
    harness.drag_at(harness.get_by_label("a").rect().center());
    harness.step();
    for &pos in path {
        harness.hover_at(pos);
        harness.run_steps(4);
    }
    harness.drop_at(*path.last().expect("the path should not be empty"));
    harness.step();
    harness.run();
}

#[test]
fn by_default_a_tile_released_outside_is_dropped_at_the_closest_place() {
    let mut harness = harness::<DefaultBehavior>();
    drag_tab_a(&mut harness, &[OUTSIDE]);

    assert_eq!(harness.state().behavior.num_drops, 1);
    assert_eq!(
        harness.state().tabs(),
        None,
        "`a` should have been split off"
    );
}

#[test]
fn a_refused_tile_released_outside_stays_where_it_was() {
    let mut harness = harness::<InsideOnly>();
    drag_tab_a(&mut harness, &[OUTSIDE]);

    assert_eq!(harness.state().behavior.num_drops, 0);
    assert_eq!(harness.state().tabs(), Some(vec!["a", "b", "c"]));
}

/// A place that was offered inside of the tree is forgotten when the pointer leaves it.
#[test]
fn passing_through_the_tree_on_the_way_out_drops_nothing() {
    let mut harness = harness::<InsideOnly>();
    drag_tab_a(&mut harness, &[INSIDE, OUTSIDE]);

    assert_eq!(harness.state().behavior.num_drops, 0);
    assert_eq!(harness.state().tabs(), Some(vec!["a", "b", "c"]));
}

/// Leaving the tree does not end the drag.
#[test]
fn a_tile_can_leave_the_tree_and_come_back() {
    let mut harness = harness::<InsideOnly>();
    drag_tab_a(&mut harness, &[OUTSIDE, INSIDE]);

    assert_eq!(harness.state().behavior.num_drops, 1);
    assert_eq!(
        harness.state().tabs(),
        None,
        "`a` should have been split off"
    );
}
