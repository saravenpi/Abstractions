//! Tests of the habitat as the ears hear it: a sound outside is muffled for ears inside with the door
//! shut, less with it open and least straight out of the door, not at all outdoors; a sound inside
//! rings in the hall; the door and the station ring there too, the interface never.

use bevy::prelude::*;

use super::house::{flat, through};
use super::listen::Listener;
use super::spot::{Between, Origin, Spot, spot};
use super::tune::{CLEAR_HZ, OPEN_RISE, WALL};
use crate::audio::cue::AudioCue;
use crate::home::Walls;

/// The habitat with the middle of its floor at the render origin, its door slid `open` of its way.
fn house(open: f32) -> Walls {
    Walls {
        origin: Vec3::ZERO,
        turn: Quat::IDENTITY,
        open,
    }
}

/// Returns ears 1.7 metres over the floor at `x, z` of the habitat slid `open`.
fn ears(x: f32, z: f32, open: f32) -> Listener {
    Listener {
        at: Vec3::new(x, 1.7, z),
        walls: Some(house(open)),
        ..Listener::default()
    }
}

/// A call 24 metres out in front of the door.
const FRONT: Origin = Origin::At(Vec3::new(1.5, 1.0, 24.0), 1.0);

/// Returns how a sound from `from` reaches `listener` with nothing else between.
fn hear(listener: Listener, from: Origin) -> Spot {
    spot(&listener, from, Between::default())
}

/// Ears in the hall hear a call out in front through the walls: 15 dB down and dull under 650 Hz
/// with the door shut, louder and brighter with it open, but never as loud as with no house.
#[test]
fn the_walls_muffle_what_is_outside() {
    let free = hear(
        Listener {
            at: Vec3::new(1.5, 1.7, 0.0),
            ..Listener::default()
        },
        FRONT,
    );
    let (shut, open) = (
        hear(ears(1.5, 0.0, 0.0), FRONT),
        hear(ears(1.5, 0.0, 1.0), FRONT),
    );
    assert!(
        (shut.air / free.air - WALL.0).abs() < 1.0e-3,
        "{} against {}",
        shut.air,
        free.air
    );
    assert!(shut.corner <= WALL.1 && open.corner > 4.0 * WALL.1 && open.corner <= CLEAR_HZ);
    assert!(open.air > 3.0 * shut.air && open.air < free.air);
    assert!(shut.room == 1.0 && free.room == OPEN_RISE);
}

/// Through the open door a call as far off behind the house comes in quieter than one in front of
/// the door, louder than through the shut walls; ears outdoors hear the house take nothing.
#[test]
fn the_open_door_lets_in_most_from_its_side() {
    let behind = Origin::At(Vec3::new(1.5, 1.0, -24.0), 1.0);
    let (shut, open) = (
        hear(ears(1.5, 0.0, 0.0), FRONT),
        hear(ears(1.5, 0.0, 1.0), FRONT),
    );
    let back = hear(ears(1.5, 0.0, 1.0), behind);
    assert!(
        back.air > shut.air && back.air < open.air,
        "{} {} {}",
        shut.air,
        back.air,
        open.air
    );
    let porch = Listener {
        at: Vec3::new(1.5, 1.7, 44.0),
        ..Listener::default()
    };
    let walled = Listener {
        walls: Some(house(0.0)),
        ..porch
    };
    assert_eq!(hear(walled, FRONT), hear(porch, FRONT));
}

/// A sound inside the hall reaches ears in it untouched and rings in the hall; heard from the porch
/// through the shut door it is muffled and rings in the open air round the porch, not in the hall.
#[test]
fn what_sounds_inside_rings_in_the_hall() {
    let bench = Origin::At(Vec3::new(-1.0, 1.0, -2.0), 1.0);
    let alone = spot(
        &Listener {
            at: Vec3::new(1.5, 1.7, 0.0),
            ..Listener::default()
        },
        bench,
        Between::default(),
    );
    let inside = spot(&ears(1.5, 0.0, 0.0), bench, Between::default());
    assert!(inside.air == alone.air && inside.corner == alone.corner && inside.room == 1.0);
    let porch = spot(&ears(1.5, 6.0, 0.0), bench, Between::default());
    assert!(porch.room == OPEN_RISE && porch.corner <= WALL.1);
    assert_eq!(
        through(None, Vec3::ZERO, Vec3::X),
        (1.0, f32::INFINITY, 0.0)
    );
}

/// The switch of the door rings in the hall for ears in the habitat, not for ears on the porch, and
/// the interface never rings anywhere.
#[test]
fn the_door_rings_in_the_hall_and_the_interface_never_does() {
    let (inside, porch) = (ears(1.5, 0.0, 0.0), ears(1.5, 6.0, 0.0));
    assert_eq!(flat(&inside, AudioCue::Switch).room, 1.0);
    assert_eq!(flat(&porch, AudioCue::Switch).room, 0.0);
    assert_eq!(flat(&inside, AudioCue::UiConfirm).room, 0.0);
    assert_eq!(flat(&inside, AudioCue::Switch).air, 1.0);
}
