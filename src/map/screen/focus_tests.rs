//! Tests of the focus: one click on a body of a chart, or on its row in the list, selects it,
//! keeps the level and glides the diagram onto it, framed for its size; a click on bare map
//! keeps the focus, and a drag past the slop pans and focuses nothing. They replace the test
//! in which one click on a planet opened its surface map.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::framing;
use crate::computer::tests_rig::{game, run, tap};
use crate::computer::{Board, Lens, SIZE, SLOP, Target, host, is_moon};
use crate::map::level::Level;
use crate::map::screen::desk::{Desk, Pick, Scope};
use crate::map::screen::diagram::pointer::press;
use crate::map::screen::entries::Entry;
use crate::map::screen::list::EntryButton;
use crate::universe::Universe;

/// Frames that cover a whole glide, with room to spare.
const GLIDE_FRAMES: usize = 90;

/// Opens the map of a game seated in the ship of the home planet, on the chart of its system,
/// and returns it with the row of the home planet.
fn opened(tag: &str) -> (App, usize) {
    let mut app = game(tag);
    tap(&mut app, KeyCode::KeyM, None);
    run(&mut app, 5);
    let home = app.world().resource::<Universe>().home();
    let row = row_of(&app, Target::Body(home));
    (app, row)
}

/// Returns the row of `target` on the chart shown.
fn row_of(app: &App, target: Target) -> usize {
    let lines = &app.world().resource::<Board>().lines;
    let row = lines.iter().position(|line| line.target == target);
    row.expect("the chart lists the target")
}

/// Puts the pointer still on the map over the row `row`, or over bare map, presses the left
/// button, moves the pointer `by` pixels with it held and lets it go, running the pointer of
/// the diagram at each step.
fn click_at(app: &mut App, row: Option<usize>, by: f32) {
    let from = Vec2::splat(100.0);
    let world = app.world_mut();
    world.resource_mut::<Scope>().over = true;
    world.resource_mut::<Desk>().hover = row;
    let steps: [fn(&mut ButtonInput<MouseButton>); 3] = [
        |buttons: &mut ButtonInput<MouseButton>| buttons.press(MouseButton::Left),
        |buttons: &mut ButtonInput<MouseButton>| buttons.clear(),
        |buttons: &mut ButtonInput<MouseButton>| buttons.release(MouseButton::Left),
    ];
    for (step, act) in steps.into_iter().enumerate() {
        act(&mut world.resource_mut::<ButtonInput<MouseButton>>());
        let at = from + Vec2::X * by * step.min(1) as f32;
        world.resource_mut::<Scope>().at = at;
        world.run_system_once(press).expect("the pointer runs");
    }
    world.resource_mut::<ButtonInput<MouseButton>>().clear();
    world.resource_mut::<Desk>().hover = None;
}

/// Returns the target of the selected row and the goal of the diagram.
fn focus(app: &App) -> (Target, Option<Lens>) {
    let board = app.world().resource::<Board>();
    let goal = app.world().resource::<Scope>().goal;
    (board.lines[board.cursor].target, goal)
}

/// One click on a planet selects it and glides the diagram onto it, centred and closer, with
/// the level kept; a second click on it moves nothing. A click on bare map keeps the focus.
/// A click on the star frames every orbit: the whole diagram.
#[test]
fn one_click_focuses_a_body_and_keeps_the_level() {
    let (mut app, planet) = opened("focus-click");
    click_at(&mut app, Some(planet), 0.0);
    let (target, goal) = focus(&app);
    let goal = goal.expect("the click asks for a glide");
    let spot = app.world().resource::<Scope>().spots[planet];
    assert_eq!(target, app.world().resource::<Board>().lines[planet].target);
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    assert_eq!(app.world().resource::<Desk>().pick, Pick::Row);
    assert!(goal.zoom > 1.0 && goal.centre.distance(spot) < 0.05);
    run(&mut app, GLIDE_FRAMES);
    let scope = app.world().resource::<Scope>();
    assert_eq!((scope.lens, scope.goal), (goal, None));
    click_at(&mut app, Some(planet), 0.0);
    click_at(&mut app, None, 0.0);
    run(&mut app, 2);
    assert_eq!(focus(&app), (target, None));
    assert_eq!(app.world().resource::<Scope>().lens, goal);
    let home = app.world().resource::<Universe>().home();
    let star = row_of(&app, Target::Star(home.star));
    click_at(&mut app, Some(star), 0.0);
    run(&mut app, GLIDE_FRAMES);
    assert_eq!(focus(&app), (Target::Star(home.star), None));
    assert_eq!(app.world().resource::<Scope>().lens, Lens::default());
}

/// A press that moves past the slop before it is let go is a drag: it focuses nothing. One
/// that moves less is a click.
#[test]
fn a_drag_past_the_slop_focuses_nothing() {
    let (mut app, planet) = opened("focus-drag");
    let before = focus(&app);
    click_at(&mut app, Some(planet), 6.0 * SLOP);
    assert_eq!(focus(&app), before);
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    click_at(&mut app, Some(planet), 0.5 * SLOP);
    let (target, goal) = focus(&app);
    assert_eq!(target, app.world().resource::<Board>().lines[planet].target);
    assert!(goal.is_some());
}

/// A click on the row of a planet in the list does what a click on its body does: it selects
/// it and glides the diagram onto it, on the same level.
#[test]
fn a_row_of_the_list_focuses_as_its_body_does() {
    let (mut app, planet) = opened("focus-row");
    let world = app.world_mut();
    let mut rows = world.query::<(Entity, &EntryButton)>();
    let row = rows
        .iter(world)
        .find(|(_, button)| button.0 == Entry::Row(planet));
    let (entity, _) = row.expect("the list has the row of the planet");
    world.trigger(Activate { entity });
    let (target, goal) = focus(&app);
    assert_eq!(target, app.world().resource::<Board>().lines[planet].target);
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    let scope = app.world().resource::<Scope>();
    let board = app.world().resource::<Board>();
    let drawn = (&board.lines[..], &scope.spots[..]);
    assert_eq!(goal, framing(board.tab, drawn, planet));
}

/// Every row of the system is framed whole: the body in the middle of the map, a planet with
/// each of its moons in view, and a moon closer than its planet.
#[test]
fn each_body_is_framed_for_its_size() {
    let (app, _) = opened("focus-frame");
    let scope = app.world().resource::<Scope>();
    let board = app.world().resource::<Board>();
    let drawn = (&board.lines[..], &scope.spots[..]);
    let inside = |lens: Lens, at: Vec2| {
        let pixel = lens.to_map(at);
        pixel.min_element() >= 0.0 && pixel.max_element() <= SIZE
    };
    for (index, line) in board.lines.iter().enumerate() {
        let lens = framing(board.tab, drawn, index).expect("a drawn row is framed");
        assert!(
            inside(lens, scope.spots[index]),
            "{} is out of view",
            line.title
        );
        let moons = (0..board.lines.len()).filter(|moon| host(&board.lines, *moon) == Some(index));
        for moon in moons {
            assert!(
                inside(lens, scope.spots[moon]),
                "a moon of {} is out of view",
                line.title
            );
        }
        let planet = host(&board.lines, index).filter(|_| is_moon(line.target));
        let wide = planet.and_then(|planet| framing(board.tab, drawn, planet));
        assert!(wide.is_none_or(|wide| wide.zoom <= lens.zoom));
    }
}
