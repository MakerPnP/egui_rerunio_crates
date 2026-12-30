//! [`Behavior::allows_drop_on_tile`] decides which drops the user is offered.

use egui::{Pos2, Rect};
use egui_kittest::{Harness, kittest::Queryable as _};
use egui_tiles::{
    Behavior, Container, ContainerKind, EditAction, SimplificationOptions, Tile, TileId, Tiles,
    Tree, UiResponse,
};

/// Refuses drops of some kinds, on some tiles.
#[derive(Default)]
struct TestBehavior {
    refused_kinds: Vec<ContainerKind>,

    /// The tiles to refuse the drops on, or `None` for all tiles.
    refused_tiles: Option<Vec<TileId>>,

    num_drops: usize,
}

impl Behavior<&'static str> for TestBehavior {
    fn pane_ui(&mut self, _ui: &mut egui::Ui, _id: TileId, _pane: &mut &'static str) -> UiResponse {
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..Default::default()
        }
    }

    fn allows_drop_on_tile(&self, tile_id: TileId, kind: ContainerKind) -> bool {
        let is_refused_tile = self
            .refused_tiles
            .as_ref()
            .is_none_or(|tiles| tiles.contains(&tile_id));
        !(is_refused_tile && self.refused_kinds.contains(&kind))
    }

    fn on_edit(&mut self, edit_action: EditAction) {
        if edit_action == EditAction::TileDropped {
            self.num_drops += 1;
        }
    }
}

struct App {
    tree: Tree<&'static str>,
    behavior: TestBehavior,
}

impl App {
    fn pane(&self, name: &str) -> TileId {
        self.tree
            .tiles
            .iter()
            .find(|(_, tile)| matches!(tile, Tile::Pane(pane) if *pane == name))
            .map(|(tile_id, _)| *tile_id)
            .expect("the pane should be in the tree")
    }

    fn tabs_of(&self, pane: &str) -> TileId {
        self.tree
            .tiles
            .parent_of(self.pane(pane))
            .expect("the pane should have a tab container")
    }

    fn refuse_on_tabs_of(&mut self, pane: &str) {
        self.behavior.refused_tiles = Some(vec![self.tabs_of(pane), self.pane(pane)]);
    }

    fn layout(&self) -> String {
        self.describe(self.tree.root().expect("the tree should have a root"))
    }

    /// e.g. `Horizontal[Tabs[a], Tabs[b, c]]`
    fn describe(&self, tile_id: TileId) -> String {
        match self.tree.tiles.get(tile_id).expect("the tile should exist") {
            Tile::Pane(pane) => (*pane).to_owned(),
            Tile::Container(container) => format!(
                "{:?}[{}]",
                container.kind(),
                container
                    .children()
                    .map(|&child| self.describe(child))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

/// A container of the given kind, with one tab container for `a`, and one for `b` and `c`.
fn harness(root_kind: ContainerKind, refused_kinds: &[ContainerKind]) -> Harness<'static, App> {
    let mut tiles = Tiles::default();
    let a = tiles.insert_pane("a");
    let b = tiles.insert_pane("b");
    let c = tiles.insert_pane("c");
    let left = tiles.insert_tab_tile(vec![a]);
    let right = tiles.insert_tab_tile(vec![b, c]);
    let root = tiles.insert_new(Tile::Container(Container::new(
        root_kind,
        vec![left, right],
    )));

    let mut harness = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(
            |ui, app: &mut App| app.tree.ui(&mut app.behavior, ui),
            App {
                tree: Tree::new(egui::Id::unique("test"), root, tiles),
                behavior: TestBehavior {
                    refused_kinds: refused_kinds.to_vec(),
                    ..Default::default()
                },
            },
        );
    harness.run();
    harness
}

fn tab_rect(harness: &Harness<'_, App>, pane: &str) -> Rect {
    harness.get_by_label(pane).rect()
}

fn pane_rect(harness: &Harness<'_, App>, pane: &str) -> Rect {
    let app = harness.state();
    app.tree
        .tiles
        .rect(app.pane(pane))
        .expect("the pane should be visible")
}

/// Drag the tab of the given pane, and drop it at `to`.
///
/// Returns the new layout.
fn drag_tab(harness: &mut Harness<'_, App>, pane: &str, to: Pos2) -> String {
    let num_drops_before = harness.state().behavior.num_drops;

    harness.drag_at(tab_rect(harness, pane).center());
    harness.step();
    harness.hover_at(to);
    harness.run_steps(4);
    harness.drop_at(to);
    harness.step();
    harness.run();

    let app = harness.state();
    assert_eq!(
        app.behavior.num_drops,
        num_drops_before + 1,
        "the tile should have been dropped somewhere"
    );
    app.layout()
}

/// Dropped in the middle of a tile, `a` joins it as a tab, or is put beside it if it can't.
#[test]
fn tabs_can_be_refused() {
    let drop_in_middle = |refused_kinds: &[ContainerKind]| {
        let mut harness = harness(ContainerKind::Horizontal, refused_kinds);
        let middle = pane_rect(&harness, "b").center();
        drag_tab(&mut harness, "a", middle)
    };

    assert_eq!(drop_in_middle(&[]), "Tabs[b, c, a]");

    assert_eq!(
        drop_in_middle(&[ContainerKind::Tabs]),
        "Tabs[Horizontal[Tabs[a], Tabs[b]], c]"
    );
}

/// Dropped at the bottom of a tile, `a` is put below it, unless that's refused.
#[test]
fn vertical_can_be_refused() {
    let drop_at_bottom = |refused_kinds: &[ContainerKind]| {
        let mut harness = harness(ContainerKind::Horizontal, refused_kinds);
        let bottom = pane_rect(&harness, "b").center_bottom() - egui::vec2(0.0, 10.0);
        drag_tab(&mut harness, "a", bottom)
    };

    assert_eq!(drop_at_bottom(&[]), "Tabs[Vertical[Tabs[b], Tabs[a]], c]");

    let layout = drop_at_bottom(&[ContainerKind::Vertical]);
    assert!(!layout.contains("Vertical"), "{layout}");
}

/// Dropped at the right of a tile, `a` is put to the right of it, unless that's refused.
#[test]
fn horizontal_can_be_refused() {
    let drop_at_right = |refused_kinds: &[ContainerKind]| {
        let mut harness = harness(ContainerKind::Vertical, refused_kinds);
        let right = pane_rect(&harness, "b").right_center() - egui::vec2(10.0, 0.0);
        drag_tab(&mut harness, "a", right)
    };

    assert_eq!(drop_at_right(&[]), "Tabs[Horizontal[Tabs[b], Tabs[a]], c]");

    let layout = drop_at_right(&[ContainerKind::Horizontal]);
    assert!(!layout.contains("Horizontal"), "{layout}");
}

/// The tab bar offers places between the tabs, which must follow the same rule.
#[test]
fn places_among_the_tabs_can_be_refused() {
    let drop_between_tabs = |refused_kinds: &[ContainerKind]| {
        let mut harness = harness(ContainerKind::Horizontal, refused_kinds);
        let between = tab_rect(&harness, "b").right_center();
        drag_tab(&mut harness, "a", between)
    };

    assert_eq!(drop_between_tabs(&[]), "Tabs[b, a, c]");

    let layout = drop_between_tabs(&[ContainerKind::Tabs]);
    assert!(
        layout.contains("Tabs[a]") && layout.contains("Tabs[b, c]"),
        "`a` should not be among the tabs of `b` and `c`: {layout}"
    );
}

/// Refusing a drop on one tile doesn't affect the other tiles.
#[test]
fn the_rule_is_per_tile() {
    let mut harness = harness(ContainerKind::Horizontal, &[ContainerKind::Tabs]);
    harness.state_mut().refuse_on_tabs_of("a");

    // `b` can't join `a`…
    let middle_of_a = pane_rect(&harness, "a").center();
    let layout = drag_tab(&mut harness, "b", middle_of_a);
    assert!(layout.contains("Tabs[a]"), "{layout}");

    // …but `a` can join `c`.
    let middle_of_c = pane_rect(&harness, "c").center();
    let layout = drag_tab(&mut harness, "a", middle_of_c);
    assert!(layout.contains("Tabs[c, a]"), "{layout}");
}
