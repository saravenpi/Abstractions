//! What lies behind a menu. The pause menu: the game behind it, blurred and dimmed, and no
//! picture of its own. The menus of the title screen: the title pictures, which are gone once a
//! world is played.

use bevy::prelude::*;
use bevy::ui::{BoxShadow, Outline};

use super::computer::seated;
use super::fit_screens::under;
use super::flow::open;
use super::{app, started};
use crate::menus::Menu;
use crate::screens::Screen;
use crate::ui::{Blurred, Overlay, theme};

/// The pause menu lays the blur over the game, dimmed by the scrim where the blur is not
/// ready, and nothing under it shows a picture: no slide of the title screen, no still image.
#[test]
fn the_pause_menu_blurs_the_game_and_shows_no_picture() {
    let mut app = app("pause-blur");
    open(&mut app, Menu::Pause);
    let mut roots = app
        .world_mut()
        .query_filtered::<(Entity, &DespawnOnExit<Menu>, &BackgroundColor, Has<Blurred>), With<Overlay>>();
    let found: Vec<(Entity, Color, bool)> = roots
        .iter(app.world())
        .filter(|(_, scope, ..)| scope.0 == Menu::Pause)
        .map(|(root, _, fill, blurred)| (root, fill.0, blurred))
        .collect();
    let &[(root, fill, blurred)] = found.as_slice() else {
        panic!("one pause root, found {}", found.len());
    };
    assert!(blurred, "the pause root blurs the game");
    assert_eq!(fill, theme::SCRIM);
    let world = app.world();
    let pictures = under(world, root)
        .into_iter()
        .filter(|node| world.get::<ImageNode>(*node).is_some())
        .count();
    assert_eq!(pictures, 0, "the pause menu shows a picture");
}

/// The menus reached from the title screen before a world is loaded.
const BEFORE: [Menu; 5] = [
    Menu::Main,
    Menu::Worlds,
    Menu::NewGame,
    Menu::Settings,
    Menu::Multiplayer,
];

/// Returns how many roots of the title screen are alive.
fn title_roots(app: &mut App) -> usize {
    let mut scoped = app.world_mut().query::<&DespawnOnExit<Screen>>();
    let on_title = |scope: &&DespawnOnExit<Screen>| scope.0 == Screen::Title;
    scoped.iter(app.world()).filter(on_title).count()
}

/// Returns the layers of the title pictures: the image nodes held by a root of the title screen.
fn pictures(app: &mut App) -> Vec<Entity> {
    let mut layers = app
        .world_mut()
        .query_filtered::<(Entity, &ChildOf), With<ImageNode>>();
    let world = app.world();
    let titled = |root: Entity| {
        let scope = world.get::<DespawnOnExit<Screen>>(root);
        scope.is_some_and(|scope| scope.0 == Screen::Title)
    };
    layers
        .iter(world)
        .filter(|(_, held)| titled(held.parent()))
        .map(|(layer, _)| layer)
        .collect()
}

/// Behind the main menu and every menu reached from it before a world is loaded, the two layers
/// of the title pictures are there, laid over the window with no radius, no outline and no
/// shadow, and the root of the menu over them lets them show: the main menu has no veil, every
/// other one has the scrim.
#[test]
fn the_title_pictures_show_behind_every_menu_of_the_title() {
    let mut app = started("title-pictures", |app| {
        app.init_asset::<Image>();
    });
    for menu in BEFORE {
        open(&mut app, menu);
        let found = pictures(&mut app);
        assert_eq!(found.len(), 2, "{menu:?}");
        for layer in found {
            let node = app.world().get::<Node>(layer).expect("a node");
            assert_eq!(node.position_type, PositionType::Absolute, "{menu:?}");
            assert_eq!(node.border_radius, BorderRadius::ZERO, "{menu:?}");
            assert!(app.world().get::<BoxShadow>(layer).is_none(), "{menu:?}");
            assert!(app.world().get::<Outline>(layer).is_none(), "{menu:?}");
        }
        let mut roots = app
            .world_mut()
            .query_filtered::<&BackgroundColor, (With<Overlay>, Without<DespawnOnExit<Screen>>)>();
        let fills: Vec<Color> = roots.iter(app.world()).map(|fill| fill.0).collect();
        let wanted = match menu {
            Menu::Main => Color::NONE,
            _ => theme::SCRIM,
        };
        assert!(fills.contains(&wanted), "{menu:?} {fills:?}");
        assert!(fills.iter().all(|fill| fill.alpha() < 1.0), "{menu:?}");
    }
}

/// The title screen has one root while it shows, and nothing of it is left once a world is
/// played: its pictures never lie over a live world.
#[test]
fn nothing_of_the_title_screen_is_left_in_gameplay() {
    let mut title = app("title-root");
    assert_eq!(title_roots(&mut title), 1);
    let mut played = seated("title-gone");
    assert_eq!(title_roots(&mut played), 0);
    assert!(pictures(&mut played).is_empty());
}
