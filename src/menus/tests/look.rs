//! Look tests inside the app: every corner radius is a token and the menu entries are pills,
//! and menus fall back to a plain dark veil where the blurred backdrop is not available.

use bevy::prelude::*;

use super::app;
use super::flow::open;
use crate::menus::Menu;
use crate::menus::board::Board;
use crate::ui::{Backdrop, Blurred, Role, theme};

/// The menus that can be opened.
const MENUS: [Menu; 5] = [
    Menu::Main,
    Menu::Worlds,
    Menu::NewGame,
    Menu::Settings,
    Menu::Pause,
];

/// The corner radii a node may have: none for what stays square, and the four tokens.
const RADII: [f32; 5] = [
    0.0,
    theme::RADIUS_S,
    theme::RADIUS_M,
    theme::RADIUS_L,
    theme::RADIUS_PILL,
];

/// Returns the paddings and the margins of `node` that the spacing scale holds: all four
/// sides, and only the left and the right of a text, whose space above and under is its seat on
/// the baseline of its line, worked out from the font by `ui::line`.
pub(super) fn spaces(world: &World, entity: Entity, node: &Node) -> Vec<Val> {
    let seated = world.get::<Role>(entity).is_some();
    let sides = |rect: UiRect| match seated {
        true => vec![rect.left, rect.right],
        false => vec![rect.left, rect.right, rect.top, rect.bottom],
    };
    [sides(node.padding), sides(node.margin)].concat()
}

/// Returns the one circular radius the four corners of `node` share, if they share one. A
/// corner made from one length, as `BorderRadius::all(px(r))` makes it, is circular with its
/// vertical radius left `Auto`.
fn even(node: &Node) -> Option<Val> {
    let radius = node.border_radius;
    let corners = [radius.top_right, radius.bottom_right, radius.bottom_left];
    let first = radius.top_left;
    let same = corners.into_iter().all(|corner| corner == first);
    let circular = first.y == Val::Auto || first.y == first.x;
    (same && circular).then_some(first.x)
}

/// Whether the corners of `node` are square or rounded by one token of the theme.
pub(super) fn shaped(node: &Node) -> bool {
    even(node).is_some_and(|radius| RADII.iter().any(|token| radius == Val::Px(*token)))
}

/// Every node of every menu is square or rounded by a token of the theme, and the entries of
/// the menus are pills.
#[test]
fn every_radius_is_a_token() {
    let mut app = app("shapes");
    let (mut seen, mut pills) = (0, 0);
    for menu in MENUS {
        open(&mut app, menu);
        let mut nodes = app.world_mut().query::<&Node>();
        for node in nodes.iter(app.world()) {
            assert!(shaped(node), "{menu:?} {node:?}");
            pills += usize::from(even(node) == Some(Val::Px(theme::RADIUS_PILL)));
            seen += 1;
        }
    }
    assert!(seen > 200, "only {seen} nodes were checked");
    assert!(pills >= MENUS.len(), "only {pills} pills were seen");
}

/// Without a renderer there is no blur material, and every menu keeps its dark veil, except
/// the main menu: it has no veil, so the title picture shows at full light, and its root is
/// clear.
#[test]
fn menus_fall_back_to_a_plain_veil() {
    let mut app = app("veil");
    assert!(app.world().resource::<Backdrop>().0.is_none());
    for menu in MENUS {
        open(&mut app, menu);
        let mut roots = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<Blurred>>();
        let veils: Vec<Color> = roots.iter(app.world()).map(|veil| veil.0).collect();
        match menu {
            Menu::Main => assert!(veils.is_empty(), "{veils:?}"),
            _ => assert_eq!(veils, [theme::SCRIM], "{menu:?}"),
        }
    }
}

/// Returns the entities above `entity` in the tree, nearest first.
fn above(world: &World, entity: Entity) -> Vec<Entity> {
    let mut list = Vec::new();
    let mut at = entity;
    while let Some(parent) = world.get::<ChildOf>(at) {
        at = parent.parent();
        list.push(at);
    }
    list
}

/// The entries and the key legend of the main menu sit on panels filled with `PANEL`: the token
/// whose contrast over a white picture the theme tests hold. Only the name of the game and the
/// version stand bare over the picture, as the owner asked. No text of it has a shadow.
#[test]
fn the_main_menu_sits_on_its_panels() {
    let mut app = app("panel");
    open(&mut app, Menu::Main);
    let mut boards = app
        .world_mut()
        .query_filtered::<(Entity, &BackgroundColor), With<Board>>();
    let found: Vec<(Entity, Color)> = boards.iter(app.world()).map(|(e, f)| (e, f.0)).collect();
    assert_eq!(found.len(), 2, "the entries and the legend");
    assert!(found.iter().all(|(_, fill)| *fill == theme::PANEL));
    let mut texts = app.world_mut().query_filtered::<Entity, With<Text>>();
    let texts: Vec<Entity> = texts.iter(app.world()).collect();
    let world = app.world();
    let (mut seen, mut bare) = (0, 0);
    for text in texts {
        let over = above(world, text);
        let in_menu = over
            .iter()
            .any(|e| world.get::<DespawnOnExit<Menu>>(*e).is_some());
        if !in_menu {
            continue;
        }
        assert!(world.get::<TextShadow>(text).is_none());
        match found.iter().any(|(board, _)| over.contains(board)) {
            true => seen += 1,
            false => bare += 1,
        }
    }
    assert!(seen >= 6, "only {seen} texts on the panels");
    assert_eq!(bare, 2, "the name of the game and the version");
}
