//! The habitat as the ears hear it. A sound and the ears on the same side of its walls hear each other
//! as in the open; across them, the sound comes through 15 dB down and dull over 650 Hz, more of it
//! the farther the door has slid open and the more the sound stands in front of the door. Ears in the
//! habitat hear what sounds in it, and what comes in, ring in its hall; the beds of the open air come
//! through its walls by the same law, as much as the door lets in at the place of the ears.

use bevy::prelude::*;

use super::listen::Listener;
use super::spot::Spot;
use super::tune::{CLEAR_HZ, DOOR_NEAR, OPENING, WALL};
use crate::audio::cue::AudioCue;
use crate::audio::scene::AudioScene;
use crate::home::{Base, Door, Walls};
use crate::space::Anchor;

/// Returns the share of the way from the shut walls to the open air that a door slid `open` of its
/// way gives a sound `facing` it, from 0 beside the house or behind it to 1 straight out of the door.
pub fn leak(open: f32, facing: f32) -> f32 {
    let toward = OPENING.1 + (1.0 - OPENING.1) * facing.clamp(0.0, 1.0);
    open.clamp(0.0, 1.0) * OPENING.0 * toward
}

/// Returns the share of the pressure, the corner of the low-pass and the share sent to the room for
/// a sound at `at` heard by ears at `ear`, past the `walls` of the habitat: untouched on the same
/// side, through the walls and the door across them, and ringing in the hall when the ears are in it.
pub fn through(walls: Option<&Walls>, ear: Vec3, at: Vec3) -> (f32, f32, f32) {
    let Some(walls) = walls else {
        return (1.0, f32::INFINITY, 0.0);
    };
    let (inside, near) = (walls.inside(ear), walls.inside(at));
    let room = f32::from(u8::from(inside));
    if inside == near {
        return (1.0, f32::INFINITY, room);
    }
    let (door, out) = walls.door();
    let open_air = if inside { at } else { ear };
    let facing = (open_air - door).normalize_or_zero().dot(out);
    let share = leak(walls.open, facing);
    let gain = WALL.0 + (1.0 - WALL.0) * share;
    (gain, WALL.1 * (CLEAR_HZ / WALL.1).powf(share), room)
}

/// Returns true while the ears of `listener` are in the habitat.
fn indoors(listener: &Listener) -> bool {
    listener
        .walls
        .is_some_and(|walls| walls.inside(listener.at))
}

/// Returns how a sound of no place, `cue`, reaches the `listener`: flat, and ringing in the hall when
/// the ears are in the habitat, the door and the station the robot works there, but not the interface.
pub fn flat(listener: &Listener, cue: AudioCue) -> Spot {
    let rings = indoors(listener) && !cue.is_interface();
    Spot {
        room: f32::from(u8::from(rings)),
        ..Spot::FLAT
    }
}

/// The anchor of the world, the base and its door, each where there is one.
type Home<'w> = (
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Base>>,
    Option<Res<'w, Door>>,
);

/// Writes the habitat round the ears into the listener, and into the scene how far they are in it and
/// how much of the open air its door lets in where they stand: all of it within [`DOOR_NEAR`] of the
/// doorway, falling as `1 / r` deeper in.
pub(in crate::audio) fn house(
    (anchor, base, door): Home,
    mut listener: ResMut<Listener>,
    mut scene: ResMut<AudioScene>,
) {
    let walls = base
        .as_deref()
        .zip(anchor.as_deref())
        .and_then(|(base, anchor)| base.walls(anchor, door.as_deref()));
    if listener.walls != walls {
        listener.walls = walls;
    }
    let inside = indoors(&listener);
    let letting = walls.filter(|_| inside).map_or(0.0, |walls| {
        let metres = walls.door().0.distance(listener.at);
        leak(walls.open, DOOR_NEAR / metres.max(DOOR_NEAR))
    });
    let ears = (f32::from(u8::from(inside)), letting);
    if (scene.indoors, scene.leak) != ears {
        (scene.indoors, scene.leak) = ears;
    }
}
