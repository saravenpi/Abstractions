//! Tests of the map screen in the running game, without a window: what it shows as it opens,
//! the tabs and the keys that change the level, the way back, and the three keys it shows at
//! most.

use bevy::prelude::*;

use super::frame::{Screen, Subtitle, Title};
use super::legend::MOST;
use super::list::EntryButton;
use super::offers::Act;
use super::tabs::TabButton;
use super::{Desk, Pick};
use crate::computer::tests_rig::{game, run, tap};
use crate::computer::{Board, Computer, Tab, Target};
use crate::map::level::Level;
use crate::ui::{KeyName, Selected};
use crate::universe::Universe;

/// Opens the map of a game seated in the ship of the home planet.
fn opened(tag: &str) -> App {
    let mut app = game(tag);
    tap(&mut app, KeyCode::KeyM, None);
    run(&mut app, 5);
    app
}

/// Returns the title of the detail panel.
fn title(app: &mut App) -> String {
    let world = app.world_mut();
    let mut titles = world.query_filtered::<&Text, With<Title>>();
    titles.single(world).unwrap().0.clone()
}

/// Returns the level of the tab that is open, from the surface out.
fn open_tab(app: &mut App) -> Vec<usize> {
    let world = app.world_mut();
    let mut tabs = world.query::<(&TabButton, &Selected)>();
    let open = tabs.iter(world).filter(|(_, selected)| selected.0);
    open.map(|(tab, _)| tab.0).collect()
}

/// Returns how many keycaps the screen shows under its root: a keycap of two keys, such as = and -,
/// counts once.
fn keycaps(app: &mut App) -> usize {
    let world = app.world_mut();
    let mut roots = world.query_filtered::<Entity, With<Screen>>();
    let mut stack: Vec<Entity> = roots.iter(world).collect();
    let mut caps = std::collections::HashSet::new();
    while let Some(at) = stack.pop() {
        let key = world.get::<KeyName>(at).is_some();
        if let Some(cap) = world.get::<ChildOf>(at).filter(|_| key) {
            caps.insert(cap.parent());
        }
        if let Some(children) = world.get::<Children>(at) {
            stack.extend(children.into_iter().copied());
        }
    }
    caps.len()
}

/// The screen shows three keys at most, on a chart and on a surface: the line under the map
/// names them, and no button, tab, row or sentence shows one.
#[test]
fn the_map_shows_three_keys_at_most() {
    let mut app = opened("screen-keycaps");
    let chart = keycaps(&mut app);
    tap(&mut app, KeyCode::Digit1, None);
    run(&mut app, 3);
    let surface = keycaps(&mut app);
    assert!((1..=MOST).contains(&chart), "{chart} keycaps on a chart");
    assert!(
        (1..=MOST).contains(&surface),
        "{surface} keycaps on a surface"
    );
}

/// The test game has no ship on the ground, so its map opens as it does in space: on the
/// chart of the system with its first row selected. The detail panel names that row, the
/// system tab is the open one of four, the list holds a button for every row, and Back
/// has its button.
#[test]
fn the_map_opens_with_a_row_selected() {
    let mut app = opened("screen-open");
    let board = app.world().resource::<Board>().clone();
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    assert_eq!(app.world().resource::<Desk>().pick, Pick::Row);
    assert_eq!(title(&mut app), board.lines[board.cursor].title);
    let world = app.world_mut();
    let mut said = world.query_filtered::<&Text, With<Subtitle>>();
    assert!(!said.single(world).unwrap().0.is_empty());
    assert_eq!(world.query::<&TabButton>().iter(world).count(), 4);
    let rows = world.query::<&EntryButton>().iter(world).count();
    assert!(rows >= board.lines.len() && !board.lines.is_empty());
    assert!(
        world
            .query::<&Act>()
            .iter(world)
            .any(|act| *act == Act::Back)
    );
    assert_eq!(open_tab(&mut app), [1]);
}

/// The key of the surface tab shows the world the player is on and the panel names it. The
/// arrows left and right walk the tabs, and coming out of a world its row is the selected
/// one.
#[test]
fn the_tabs_change_the_level() {
    let mut app = opened("screen-tabs");
    let universe = *app.world().resource::<Universe>();
    let home = universe.home();
    tap(&mut app, KeyCode::Digit1, None);
    run(&mut app, 3);
    assert_eq!(*app.world().resource::<Level>(), Level::Planet(home));
    assert_eq!(app.world().resource::<Desk>().pick, Pick::None);
    let board = app.world().resource::<Board>().clone();
    let row = board
        .lines
        .iter()
        .find(|line| line.target == Target::Body(home));
    assert_eq!(Some(title(&mut app)), row.map(|line| line.title.clone()));
    assert!(title(&mut app).starts_with(&universe.planet(home).name));
    assert_eq!(open_tab(&mut app), [0]);
    tap(&mut app, KeyCode::ArrowRight, None);
    run(&mut app, 3);
    let board = app.world().resource::<Board>().clone();
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    assert_eq!(app.world().resource::<Desk>().pick, Pick::Row);
    assert_eq!(board.lines[board.cursor].target, Target::Body(home));
    assert_eq!(open_tab(&mut app), [1]);
    tap(&mut app, KeyCode::ArrowRight, None);
    run(&mut app, 3);
    assert_eq!(app.world().resource::<Board>().tab, Tab::Galaxy);
    assert_eq!(open_tab(&mut app), [2]);
}

/// Enter opens the selected place and Escape comes back out of it before it closes the map.
/// A tab leaves no level to come back to.
#[test]
fn escape_goes_back_before_it_closes() {
    let mut app = opened("screen-back");
    let open = |app: &App| *app.world().resource::<State<Computer>>().get() == Computer::Open;
    let home = app.world().resource::<Universe>().home();
    tap(&mut app, KeyCode::Digit1, None);
    run(&mut app, 3);
    tap(&mut app, KeyCode::ArrowRight, None);
    run(&mut app, 3);
    assert!(!app.world().resource::<Desk>().can_go_back());
    tap(&mut app, KeyCode::Enter, None);
    run(&mut app, 3);
    assert_eq!(*app.world().resource::<Level>(), Level::Planet(home));
    assert!(app.world().resource::<Desk>().can_go_back());
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 3);
    assert!(open(&app));
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 3);
    assert!(!open(&app));
}
