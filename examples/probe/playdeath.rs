//! The robot near its fall, its fall, the respawn and a repair at the base: shots `g60` to `g66`.
//! Selected with `PROBE_STAGES=death`. A heavy cut takes the torso under a quarter (the critical
//! corner, the red edges), a second one destroys the robot, the shots follow the death sequence on
//! the clock it runs on, the probe presses the respawn button once it is live, and a last blow on
//! the arm is mended by the station of the base until the "Fully repaired" toast.

use abstractions::avatar::blow::Blow;
use abstractions::condition::Condition;
use abstractions::home::Bay;
use abstractions::menus::death::{Again, Fallen};
use bevy::ui_widgets::Activate;

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "death";

/// Seconds into the death sequence of each of its shots: falling, the panel, the button live.
const MOMENTS: [(f32, &str); 3] = [(0.8, "g61-falling"), (1.9, "g62-panel"), (3.0, "g63-ready")];

/// Sends a cutting blow of `joules` on the robot, `side` metres to its right and `rise` metres
/// above its middle.
fn cut(world: &mut World, joules: f32, (side, rise): (f32, f32)) {
    let placed = world
        .query_filtered::<&Transform, With<Player>>()
        .iter(world)
        .next()
        .copied();
    let Some(body) = placed else {
        return;
    };
    let (right, up) = (body.right().as_vec3(), body.up().as_vec3());
    world.write_message(Blow {
        at: body.translation + right * side + up * rise,
        joules,
        cut: true,
        dir: right,
        momentum: 60.0,
        by: None,
        kind: abstractions::combat::Blow::Slash,
        parryable: true,
    });
}

/// Presses the respawn button of the death panel.
fn press(world: &mut World) {
    let again = world
        .query_filtered::<Entity, With<Again>>()
        .iter(world)
        .next();
    if let Some(entity) = again {
        world.trigger(Activate { entity });
    }
}

/// The robot struck near its fall, then destroyed, and the shots of the sequence on its clock.
fn fall_steps(world: &mut World, play: &mut Play, frame: u32) {
    let held = play.held(frame);
    match held {
        2 => view(world, ViewMode::Third, ViewMode::First),
        20 => cut(world, 2000.0, (0.0, 0.1)),
        40 => {
            say(STAGE, &format!("g60 critical: {}", frame_words(world)));
            shot(world, "g60-critical");
        }
        60 => cut(world, 1500.0, (0.0, 0.1)),
        _ => {}
    }
    let since = world.get_resource::<Fallen>().map(|fallen| fallen.since);
    let Some(since) = since else {
        return;
    };
    let due = MOMENTS
        .iter()
        .enumerate()
        .find(|(k, (at, _))| since >= *at && play.done & (1 << k) == 0);
    if let Some((k, (_, name))) = due {
        play.done |= 1 << k;
        say(STAGE, &format!("{name} at {since:.2} s"));
        shot(world, name);
    }
    if play.done & 0b111 == 0b111 && since >= 3.2 {
        press(world);
        play.next(frame);
    }
}

/// The robot up at the base, hurt again on the arm, and mended by the station.
fn mend_steps(world: &mut World, play: &mut Play, frame: u32) -> Act {
    let held = play.held(frame);
    let whole = world.resource::<Condition>().intact();
    match held {
        20 => {
            say(STAGE, &format!("g64 respawned: {}", frame_words(world)));
            shot(world, "g64-respawned");
        }
        30 => cut(world, 400.0, (-0.3, 0.35)),
        40 => world.resource_mut::<Bay>().working = true,
        60 => {
            say(STAGE, &format!("g65 repairing: {}", frame_words(world)));
            shot(world, "g65-repairing");
        }
        h if h > 60 && (whole || h > 900) && play.done & (1 << 4) == 0 => {
            play.done |= 1 << 4;
            play.since = frame - 61;
        }
        _ => {}
    }
    if play.done & (1 << 4) != 0 && held == 75 {
        say(
            STAGE,
            &format!("g66 whole: {whole}: {}", frame_words(world)),
        );
        shot(world, "g66-repaired");
        return Act::Next;
    }
    Act::Wait
}

/// The robot near its fall, its fall, the respawn and a repair: shots `g60` to `g66`.
pub fn play_death(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        notes.play.start(frame);
    }
    let play = &mut notes.play;
    if play.step == 0 {
        fall_steps(world, play, frame);
        return Act::Wait;
    }
    mend_steps(world, play, frame)
}
