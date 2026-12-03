//! The home base, its door and the launch pad.

use abstractions::home::{Door, Fixture};
use abstractions::player::{Aimed, Interact};

use super::*;

/// The whole base from 30 m away.
pub fn base_view(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    match frame {
        1 => {
            let from = base.centre + (base.east * 0.6 - base.north) * 30.0;
            let feet = ground(world, from, 0.0);
            stand(world, feet, base.centre, -0.1);
            Act::Wait
        }
        40 => Act::Shoot("04-base".into()),
        _ => Act::Wait,
    }
}

/// The pad and the parked ship, seen from the wake point.
pub fn pad_view(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    match frame {
        1 => {
            let feet = ground(world, base.wake, 0.0);
            stand(world, feet, base.pad, 0.0);
            Act::Wait
        }
        40 => Act::Shoot("05-pad-ship".into()),
        _ => Act::Wait,
    }
}

/// Logs what the robot aims at and what the prompt offers, for the shot `name`.
fn aim_words(world: &World, name: &str) {
    let aimed = world.resource::<Aimed>().entity;
    let fixture = aimed.and_then(|thing| world.get::<Fixture>(thing)).copied();
    let offer = world
        .resource::<Interact>()
        .chosen()
        .map(|offer| offer.thing);
    say(
        "door",
        &format!("{name}: aimed {fixture:?}, prompt {offer:?}"),
    );
}

/// The open door of the habitat aimed at from the hall 1.5 m inside, then from the porch 1.5 m
/// outside: shots `door-in` and `door-out`, each logging the fixture aimed at and the prompt,
/// which should be the door and "Close door" both times. The door is asked shut again after.
pub fn door_view(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let way = base.door - base.wake;
    let inward = (way - base.up * way.dot(base.up)).normalize();
    let floor = base.door - base.up * 1.1;
    match frame {
        1 => {
            world.resource_mut::<Door>().open = true;
            stand(world, floor + inward * 1.5, base.door, 0.0);
            Act::Wait
        }
        60 => {
            aim_words(world, "door-in");
            shot(world, "door-in");
            Act::Wait
        }
        61 => {
            stand(world, floor - inward * 1.5, base.door, 0.0);
            Act::Wait
        }
        120 => {
            aim_words(world, "door-out");
            world.resource_mut::<Door>().open = false;
            Act::Shoot("door-out".into())
        }
        _ => Act::Wait,
    }
}

/// Logs how near the nearest drawn animal stands to the grounds of the habitat, for the shot `name`:
/// none should stand on them.
fn lot_words(world: &mut World, base: &Base, name: &str) {
    let (middle, radius) = base.grounds();
    let mut beasts = world.query::<&abstractions::fauna::Beast>();
    let nearest = beasts
        .iter(world)
        .map(|b| b.spot.planet(b.motion.root.at))
        .map(|at| {
            let off = at - middle;
            (off - base.up * off.dot(base.up)).length() - radius
        })
        .fold(f64::INFINITY, f64::min);
    say(
        "lot",
        &format!("{name}: nearest animal {nearest:.1} m outside the grounds"),
    );
}

/// The robot in the hall 1.5 m inside the open door, looking out over the porch for ten seconds: shot
/// `door-safe` shows the porch and the ramp with no animal on them, and the log says how far the
/// nearest drawn animal stands from the grounds of the habitat.
pub fn door_safe(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let way = base.door - base.wake;
    let inward = (way - base.up * way.dot(base.up)).normalize();
    let floor = base.door - base.up * 1.1;
    match frame {
        1 => {
            world.resource_mut::<Door>().open = true;
            stand(world, floor + inward * 1.5, base.wake, 0.0);
            Act::Wait
        }
        300 => {
            lot_words(world, &base, "door-safe");
            world.resource_mut::<Door>().open = false;
            Act::Shoot("door-safe".into())
        }
        _ => Act::Wait,
    }
}

/// Returns the unit tangent directions around `at`, `count` of them.
pub fn compass(at: DVec3, count: u32) -> Vec<DVec3> {
    let up = at.normalize();
    let east = up.cross(DVec3::Y).normalize_or(DVec3::X);
    let north = up.cross(east);
    (0..count)
        .map(|k| f64::from(k) * std::f64::consts::TAU / f64::from(count))
        .map(|a| east * a.cos() + north * a.sin())
        .collect()
}
