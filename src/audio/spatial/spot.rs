//! Where a one-shot sound is for the listener, worked out once when it starts: how loud it arrives
//! through the air and through the body, from which bearing, how late, and how dull.
//!
//! The pressure of a source falls as `1 / r` past its reach and grows with the density of the air
//! it pushes; the air takes its high end as ISO 9613-1 says; the delay is the distance over the
//! speed of sound of that air. A vacuum carries nothing but what the body touches. Under water
//! sound is faster, spreads over a cylinder in a shallow sea, and an ear there hears it dull and
//! from nowhere in particular; across the surface little gets through. Across the walls of the
//! habitat a sound comes dull and quiet, and less so through its open door.

use bevy::prelude::*;

use super::air::Air;
use super::house::through;
use super::listen::Listener;
use super::tune::{CORNERS, FLOOR, HIDDEN, HULL, OPEN_RISE};
use super::way::Way;
use crate::audio::cue::AudioCue;

/// Where a one-shot sound starts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin {
    /// Nowhere in the world: the interface, and the cabin around a seated pilot. Heard the same
    /// in both ears, at its level.
    Flat,
    /// A point of the world in render space, and the reach of its source in metres.
    At(Vec3, f32),
    /// A point the listener's body touches, its reach, and the share of it the body carries to
    /// the ears whatever the air: the listener's own feet, the tool in its hands, a blow it takes.
    Held(Vec3, f32, f32),
    /// A shock wave from a point, with its reach, that reaches the listener now: placed and dulled
    /// but not late, since the moment it arrives is the moment it is sent.
    Arrived(Vec3, f32),
}

/// A sound of the world: what it is and where it starts. Write it with `MessageWriter<Sound>`.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Sound {
    /// The sound.
    pub cue: AudioCue,
    /// Where it starts.
    pub from: Origin,
}

/// What lies between a source and the listener, besides the air.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Between {
    /// Whether the source is under water.
    pub wet: bool,
    /// Whether the ground hides the source from the listener.
    pub hidden: bool,
}

/// How a one-shot sound reaches the two ears. It crosses to the audio thread with its cue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Gain of what the air carries, from 0.
    pub air: f32,
    /// Gain of what the body carries, from 0: nothing for a source it does not touch.
    pub body: f32,
    /// Sine of the bearing: -1 fully left, 1 fully right.
    pub side: f32,
    /// Cosine of the bearing: 1 straight ahead, -1 straight behind.
    pub front: f32,
    /// Seconds the sound takes to arrive.
    pub delay: f32,
    /// Corner in hertz of the low-pass of the way.
    pub corner: f32,
    /// Speed of sound at the ears in metres per second, which sets how much later the far ear hears
    /// it: infinite where no gap is heard.
    pub sound: f32,
    /// Share of it the room around the ears sends back as reflections: the cabin around ears in the
    /// seat, the hall around ears in the habitat, the open air or the cave around ears outside.
    pub room: f32,
    /// Direction of the source from the ears in render space, as long as the share of the bearing
    /// the ears keep: the ears turn it with the head while it plays. Zero for a sound of no place
    /// and for one the body holds.
    pub dir: Vec3,
}

/// Number of fields of a [`Spot`] as it crosses to the audio thread.
pub const SPOT: usize = 11;

impl Spot {
    /// A sound from nowhere in the world: both ears alike, at its level, at once.
    pub const FLAT: Spot = Spot {
        air: 1.0,
        body: 0.0,
        side: 0.0,
        front: 1.0,
        delay: 0.0,
        corner: f32::INFINITY,
        sound: f32::INFINITY,
        room: 0.0,
        dir: Vec3::ZERO,
    };

    /// Returns true when the sound arrives over the floor of hearing.
    pub fn heard(&self) -> bool {
        self.air + self.body >= FLOOR
    }

    /// Returns the fields in order, to cross to the audio thread.
    pub fn to_array(self) -> [f32; SPOT] {
        [
            self.air,
            self.body,
            self.side,
            self.front,
            self.delay,
            self.corner,
            self.sound,
            self.room,
            self.dir.x,
            self.dir.y,
            self.dir.z,
        ]
    }

    /// Returns the spot whose fields [`Spot::to_array`] gave.
    pub fn from_array(
        [air, body, side, front, delay, corner, sound, room, x, y, z]: [f32; SPOT],
    ) -> Self {
        Self {
            air,
            body,
            side,
            front,
            delay,
            corner,
            sound,
            room,
            dir: Vec3::new(x, y, z),
        }
    }
}

/// Returns the share of the pressure and the corner what lies between leaves of a source
/// `metres` from ears `in_cabin` or not: a hill, and the closed hull of the ship around ears in
/// its seat for anything outside the cabin.
fn walls(between: Between, in_cabin: bool, metres: f32) -> (f32, f32) {
    let (hill, dull) = match between.hidden {
        true => HIDDEN,
        false => (1.0, CORNERS.1),
    };
    match in_cabin && metres > HULL.0 {
        true => (hill * HULL.1, dull.min(HULL.2)),
        false => (hill, dull),
    }
}

/// Returns the share of a sound the room round the ears sends back: all of it in the cabin and in
/// the hall, `hall` being 1 for ears in it, and outside the share the air carries of what arrives,
/// `air` against `body`, the more the farther it comes from: `far` is its distance over its reach.
/// A vacuum carries no reflection, and in thin air the body carries most of what is heard.
fn send(cabin: bool, hall: f32, (air, body): (f32, f32), far: f32) -> f32 {
    if cabin || hall > 0.0 {
        return 1.0;
    }
    far.clamp(1.0, OPEN_RISE) * air / (air + body).max(f32::MIN_POSITIVE)
}

/// Returns how a sound from `from` reaches the listener `ear`, past what lies `between`.
pub fn spot(ear: &Listener, from: Origin, between: Between) -> Spot {
    let (at, reach, body, late) = match from {
        Origin::Flat => return Spot::FLAT,
        Origin::At(at, reach) => (at, reach, 0.0, true),
        Origin::Held(at, reach, body) => (at, reach, body, true),
        Origin::Arrived(at, reach) => (at, reach, 0.0, false),
    };
    let to = at - ear.at;
    let metres = to.length();
    let air = if ear.cabin && metres <= HULL.0 {
        Air::home()
    } else {
        ear.air
    };
    let way = Way::of(&air, (ear.wet, between.wet));
    let dir = to.normalize_or_zero() * way.width;
    let toward = ear.turn.inverse() * dir;
    let (lose, dull) = walls(between, ear.cabin, metres);
    let (pass, shut, hall) = through(ear.walls.as_ref(), ear.at, at);
    let level = way.level(metres, reach) * lose * pass;
    Spot {
        air: level,
        body,
        side: toward.x,
        front: -toward.z / way.width,
        delay: if late { metres / way.sound } else { 0.0 },
        corner: way.corner(metres).min(dull).min(shut),
        sound: way.ear,
        room: send(ear.cabin, hall, (level, body), metres / reach.max(1.0e-3)),
        dir: if body > 0.0 { Vec3::ZERO } else { dir },
    }
}
