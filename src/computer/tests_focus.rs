//! Computer tests: the zoom that frames a place, a double click that goes into it and sets
//! no course, Escape letting go of the selection before it closes the map, and the ship only
//! on the chart of its own place.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::chart::Dot;
use super::pointer::framing;
use super::pointer::plot;
use super::tests_pointer::rig;
use super::tests_rig::{game, run, tap};
use super::view::Slot;
use super::*;
use crate::universe::{GalaxyId, StarId};

/// A star frames its whole system on the system chart; a planet, a moon, a star on the galaxy
/// chart and a galaxy are framed at the dive zoom, from which the next notch goes inside.
#[test]
fn a_place_is_framed_at_its_own_zoom() {
    let rig = rig();
    let board = rig.world().resource::<Board>();
    let planet = board.lines[2].target;
    assert!(matches!(planet, Target::Body(_)));
    let star = Target::Star(StarId::default());
    assert_eq!(framing(Tab::System, star), 1.0);
    assert_eq!(framing(Tab::System, planet), DIVE);
    assert_eq!(framing(Tab::Galaxy, star), DIVE);
    assert_eq!(
        framing(Tab::Universe, Target::Galaxy(GalaxyId::default())),
        DIVE
    );
    let view = rig.world().resource::<MapView>();
    let lens = aimed(board, view, Dot::Row(2)).unwrap();
    let centre = view
        .dots
        .iter()
        .find(|(dot, _)| *dot == Dot::Row(2))
        .unwrap()
        .1;
    assert_eq!(lens, Lens { zoom: DIVE, centre }.clamped());
    assert_eq!(aimed(board, view, Dot::Row(0)).unwrap().zoom, 1.0);
    assert!(aimed(board, view, Dot::Row(board.lines.len())).is_none());
}

/// Two quick clicks on a row of the list ease the map onto its mark, ask to go into its
/// place, and set no course.
#[test]
fn a_double_click_on_a_row_goes_into_it_and_sets_no_course() {
    let mut app = rig();
    let mut slots = app.world_mut().query::<(Entity, &Slot)>();
    let entity = slots
        .iter(app.world())
        .find(|(_, slot)| slot.0 == 2)
        .unwrap()
        .0;
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.press(MouseButton::Left);
    app.world_mut().trigger(Activate { entity });
    app.world_mut().trigger(Activate { entity });
    let view = app.world().resource::<MapView>();
    let board = app.world().resource::<Board>();
    assert_eq!(Some(view.goal), aimed(board, view, Dot::Row(2)));
    assert!(view.picked && board.cursor == 2);
    assert_eq!(view.into, Some(board.lines[2].target));
    assert_eq!(app.world().resource::<Destination>().0, None);
}

/// With a mark clicked, the first Escape lets go of the row and the second closes the map.
#[test]
fn escape_lets_go_of_the_selection_before_it_closes() {
    let mut app = game("escape-selection");
    let open = |app: &App| *app.world().resource::<State<Computer>>().get() == Computer::Open;
    tap(&mut app, KeyCode::Tab, None);
    run(&mut app, 5);
    let mut view = app.world_mut().resource_mut::<MapView>();
    (view.picked, view.marked) = (true, true);
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 2);
    assert!(open(&app) && !app.world().resource::<MapView>().picked);
    tap(&mut app, KeyCode::Escape, None);
    run(&mut app, 2);
    assert!(!open(&app));
}

/// The ship is on the chart of its own system and galaxy, and not on the chart of another
/// system, where it is not.
#[test]
fn the_ship_is_only_on_the_chart_of_its_place() {
    let mut app = rig();
    let drawn = |app: &App| {
        let view = app.world().resource::<MapView>();
        view.dots.iter().any(|(dot, _)| *dot == Dot::Ship)
    };
    assert!(drawn(&app));
    let mut board = app.world_mut().resource_mut::<Board>();
    let star = board.lines.iter().find_map(|line| match line.target {
        Target::Star(star) => Some(star),
        _ => None,
    });
    let star = star.unwrap();
    board.here = [
        None,
        Some(Target::Star(star)),
        Some(Target::Galaxy(star.galaxy)),
    ];
    board.inside = Some(Target::Star(star));
    app.world_mut().run_system_once(plot).unwrap();
    assert!(drawn(&app));
    let other = Target::Star(StarId {
        index: star.index.wrapping_add(1),
        ..star
    });
    app.world_mut().resource_mut::<Board>().inside = Some(other);
    app.world_mut().run_system_once(plot).unwrap();
    assert!(!drawn(&app));
}
