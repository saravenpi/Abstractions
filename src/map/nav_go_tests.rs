//! Map tests: opening a place goes one level in, Back returns to the level before or goes up
//! one level, and a tab jumps to its level. They replace the tests of the double click, the
//! Backspace key and the path of the old screen: the rules are the same, the controls are
//! the ones of the new screen.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::Place;
use super::go::Nav;
use super::tests::places;
use crate::computer::{Board, Tab, Target};
use crate::map::level::Level;
use crate::map::screen::{Desk, Pick, Scope};
use crate::map::surface::Surface;

/// Builds an app that holds the levels of the map without drawing them, on the chart of the
/// galaxies.
fn rig() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Level>()
        .init_resource::<Surface>()
        .init_resource::<Desk>()
        .init_resource::<Scope>();
    let mut board = Board::default();
    board.open(Tab::Universe, None);
    app.insert_resource(board);
    app
}

/// Runs `act` on the levels of `app`.
fn with(app: &mut App, act: impl Fn(&mut Nav) + Send + Sync + 'static) {
    let system = move |mut nav: Nav| act(&mut nav);
    app.world_mut().run_system_once(system).unwrap();
}

/// Returns the level shown: the tab of the chart and what it charts, and the level.
fn shown(app: &App) -> (Tab, Option<Target>, Level) {
    let board = app.world().resource::<Board>();
    (board.tab, board.inside, *app.world().resource::<Level>())
}

/// Opening a place goes into its level: the galaxies into a galaxy, the galaxy into a system,
/// the system into the surface of a planet. Opening the level shown stays and leaves nothing
/// to go back to.
#[test]
fn opening_goes_one_level_in() {
    let (galaxy, star, body) = places();
    let mut app = rig();
    with(&mut app, move |nav| nav.enter(Place::Galaxy(galaxy)));
    let stars = (Tab::Galaxy, Some(Target::Galaxy(galaxy)), Level::Chart);
    assert_eq!(shown(&app), stars);
    with(&mut app, move |nav| nav.enter(Place::System(star)));
    let system = (Tab::System, Some(Target::Star(star)), Level::Chart);
    assert_eq!(shown(&app), system);
    with(&mut app, move |nav| nav.enter(Place::System(star)));
    assert_eq!(app.world().resource::<Desk>().trail.len(), 2);
    with(&mut app, move |nav| nav.enter(Place::Planet(body)));
    assert_eq!(shown(&app).2, Level::Planet(body));
    assert_eq!(app.world().resource::<Desk>().pick, Pick::None);
}

/// Back returns to each level left on the way in, the last one first, and the diagram is
/// seen whole again. With no level left it goes up one level, and at the galaxies it says
/// there is nowhere to go.
#[test]
fn back_returns_then_goes_up() {
    let (galaxy, star, body) = places();
    let mut app = rig();
    with(&mut app, move |nav| nav.enter(Place::Planet(body)));
    assert_eq!(shown(&app).2, Level::Planet(body));
    with(&mut app, |nav| assert!(nav.back()));
    assert_eq!(shown(&app), (Tab::Universe, None, Level::Chart));
    assert!(!app.world().resource::<Desk>().can_go_back());
    with(&mut app, |nav| assert!(!nav.back()));
    with(&mut app, move |nav| nav.show(Place::System(star)));
    assert!(!app.world().resource::<Desk>().can_go_back());
    with(&mut app, |nav| assert!(nav.back()));
    let stars = (Tab::Galaxy, Some(Target::Galaxy(galaxy)), Level::Chart);
    assert_eq!(shown(&app), stars);
    assert_eq!(app.world().resource::<Desk>().pick, Pick::Row);
}

/// A tab jumps to its level without leaving a level to go back to, and the tabs under the
/// level shown lead back to the deepest place looked at. Coming out of a world, its row is
/// the one the list opens on.
#[test]
fn tabs_lead_back_to_the_place_looked_at() {
    let (galaxy, star, body) = places();
    let mut app = rig();
    with(&mut app, move |nav| nav.show(Place::Planet(body)));
    with(&mut app, move |nav| nav.show(Place::Galaxy(galaxy)));
    let wanted = [
        Some(Place::Planet(body)),
        Some(Place::System(star)),
        Some(Place::Galaxy(galaxy)),
        Some(Place::Universe),
    ];
    with(&mut app, move |nav| assert_eq!(nav.tabs(), wanted));
    let seek = app.world().resource::<Board>().seek;
    assert_eq!(seek, Some(Target::Star(star)));
    with(&mut app, move |nav| nav.show(Place::System(star)));
    let seek = app.world().resource::<Board>().seek;
    assert_eq!(seek, Some(Target::Body(body)));
}
