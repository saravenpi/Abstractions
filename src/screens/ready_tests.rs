//! The loading cover: it holds while any part of the world is not ready, fades only after the
//! world has been drawn ready, speeds its lines up for a world ready early, and keeps the sounds
//! of the world silent until it fades.

use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::ready::{PARTS, Parts, Readiness, ready_to_show, waiting_for};
use super::wake::{Boot, FADE, RUSH, SETTLE_FRAMES, timeline};
use super::{Screen, WarmUp};
use crate::audio::Waking;
use crate::render::{FRESH_FRAMES, Warmed};
use crate::world::{Calm, WorldReady};

/// Seconds of one frame at 60 frames a second.
const FRAME: f32 = 1.0 / 60.0;

/// Returns the parts with only part `off` not holding.
fn all_but(off: usize) -> Parts {
    std::array::from_fn(|index| index != off)
}

/// While any one part does not hold, the world may not show, the progress line names that part,
/// and a boot screen fed it never fades, however long it waits.
#[test]
fn the_cover_holds_while_any_part_is_missing() {
    for (off, (_, words)) in PARTS.iter().enumerate() {
        let parts = all_but(off);
        assert!(!ready_to_show(parts));
        assert_eq!(waiting_for(parts), Some(*words));
        let mut boot = Boot::new(5);
        (0..60 * 60).for_each(|_| boot.step(FRAME, ready_to_show(parts)));
        assert_eq!(boot.fade_from, None, "faded waiting for {words}");
        assert!(boot.stuck());
    }
    assert!(ready_to_show([true; PARTS.len()]));
    assert_eq!(waiting_for([true; PARTS.len()]), None);
}

/// Once the lines have all shown, the fade starts only after the world was drawn ready for
/// [`SETTLE_FRAMES`] frames in a row, and a frame not ready starts the count again.
#[test]
fn the_fade_waits_for_frames_drawn_ready() {
    let mut boot = Boot::new(1);
    (0..600).for_each(|_| boot.step(FRAME, false));
    (1..SETTLE_FRAMES).for_each(|_| boot.step(FRAME, true));
    boot.step(FRAME, false);
    (1..SETTLE_FRAMES).for_each(|_| boot.step(FRAME, true));
    assert_eq!(boot.fade_from, None);
    boot.step(FRAME, true);
    assert!(boot.fade_from.is_some());
    (0..(FADE / FRAME).ceil() as usize + 1).for_each(|_| boot.step(FRAME, false));
    assert!(boot.ramp(FADE) >= 1.0, "the fade did not finish");
}

/// A world ready half a second in speeds the five lines of a new world up: the fade starts
/// within [`RUSH`] seconds, long before the lines would have ended at their own pace.
#[test]
fn a_world_ready_early_speeds_the_lines_up() {
    let mut boot = Boot::new(5);
    (0..30).for_each(|_| boot.step(FRAME, false));
    let ready_at = boot.clock;
    (0..120).for_each(|_| boot.step(FRAME, true));
    let started = boot.fade_from.expect("the fade never started");
    assert!(
        started - ready_at <= RUSH + 2.0 * FRAME,
        "{}",
        started - ready_at
    );
    assert!(started < timeline(5).0 - 1.0, "{started}");
}

/// Returns the parts the readiness reads from a world with these resources, after `settled`
/// frames of settled ground.
fn parts_of(world: &mut World, settled: u32) -> Parts {
    let read = move |readiness: Readiness| readiness.parts(settled);
    world.run_system_once(read).expect("the readiness reads")
}

/// The parts follow the world: generated, streamed, sent to the screen, lit. A game that joined
/// no server waits for no session.
#[test]
fn the_parts_follow_the_world() {
    let mut world = World::new();
    world.insert_resource(WorldReady(false));
    world.insert_resource(Calm(false));
    world.insert_resource(Warmed::default());
    assert_eq!(parts_of(&mut world, 0), [true, false, false, false, false]);
    world.insert_resource(WorldReady(true));
    world.insert_resource(Calm(true));
    assert_eq!(parts_of(&mut world, 1), [true, true, true, false, false]);
    let sent = u32::from(FRESH_FRAMES);
    assert_eq!(parts_of(&mut world, sent), [true, true, true, true, false]);
    world.insert_resource(Warmed {
        done: true,
        ..default()
    });
    assert_eq!(parts_of(&mut world, sent), [true; PARTS.len()]);
}

/// Returns an app with the screen states, the level of the sounds of the world, a boot clock and the sounds of the
/// cover, its clock stepped a frame at a time.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_state::<Screen>()
        .init_state::<WarmUp>()
        .init_resource::<Waking>()
        .insert_resource(Boot::new(1))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME,
        )))
        .add_plugins(super::cover::plugin);
    app
}

/// No sound of the world plays from the start of a load until the fade, then they come up.
#[test]
fn no_world_sound_plays_before_the_fade() {
    let mut app = app();
    let level = |app: &App| app.world().resource::<Waking>().0;
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Loading);
    app.update();
    assert_eq!(level(&app), 0.0);
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Gameplay);
    (0..120).for_each(|_| app.update());
    assert_eq!(level(&app), 0.0, "the world sounds under the cover");
    app.world_mut().resource_mut::<Boot>().fade_from = Some(0.0);
    (0..30).for_each(|_| app.update());
    let rising = level(&app);
    assert!(rising > 0.2 && rising < 0.8, "{rising}");
    (0..60).for_each(|_| app.update());
    assert_eq!(level(&app), 1.0);
}
