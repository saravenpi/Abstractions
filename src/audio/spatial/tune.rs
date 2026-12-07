//! Tuning of the spatial path. Lengths are in metres, times in seconds, frequencies in hertz. A
//! reach is the distance at which a source is heard at the level its recipe is written for: past
//! it, its pressure falls as `1 / r`.

use bevy::math::Vec3;

use super::shape::Shape;

/// Radius of the head of the robot: the far ear hears a sound fully to one side 0.66 ms later in
/// the air of home, by Woodworth's law `a / c (theta + sin theta)`.
pub const HEAD: f32 = 0.0875;

/// How far a sound fully to one side leans the pan, from 0 (both ears equal) to 1 (the far ear
/// silent): at 0.5 the near ear is 7.7 dB over the far one before the shadow of the head.
pub const LEAN: f32 = 0.5;

/// Corner of the shadow of the head on the far ear for a sound fully to one side. It opens as the
/// square of the sine of the bearing, so a sound ahead is not shadowed at all.
pub const SHADOW_HZ: f32 = 1800.0;

/// Corner of the shelf of the outer ear, and the share of the highs over it that a sound straight
/// behind loses: 4.4 dB, the cue that tells ahead from behind.
pub const REAR: (f32, f32) = (3000.0, 0.4);

/// Seconds the gains and the gap of a playing sound take to cover 63 percent of a turn of the
/// head: the mixer turns them once a block, and this glide keeps a quick turn from stepping them.
pub const TURN: f32 = 0.01;

/// Samples the line to the far ear holds: more than the widest gap in the slowest gas.
pub const GAP: usize = 64;

/// Height of the ears over the centre of the body of the robot. The soles are 0.9 metres under
/// it, so the ears are 1.7 metres over the ground.
pub const EARS: f32 = 0.8;

/// Level under which a sound is not played: 54 dB under its level at its reach, under the floor
/// of every scene. This is where a far sound ends, not at a fixed distance.
pub const FLOOR: f32 = 0.002;

/// Densest air, as a share of the home sea level, whose pressure still makes a sound louder.
pub const DENSE_CAP: f32 = 2.0;

/// Decibels the air takes at the corner of the low-pass that stands for it: a one-pole low-pass
/// is 3 dB down at its corner.
pub const CORNER_DB: f64 = 3.0;

/// Lowest and highest frequency the corner of the air is looked for between.
pub const BAND: (f64, f64) = (20.0, 40_000.0);

/// Halvings of the band in the search of a corner: a step of 0.05 percent.
pub const HALVINGS: usize = 24;

/// The two distances the corner of the air is worked out at: the corner follows a power law of
/// the distance through both, and past them.
pub const FIT: (f32, f32) = (30.0, 1000.0);

/// Lowest corner of the air, and a corner far above hearing that stands for no absorption.
pub const CORNERS: (f32, f32) = (40.0, 1.0e6);

/// Speed of sound in the water of a sea at 15 degrees.
pub const WATER_SOUND: f32 = 1480.0;

/// Depth under the surface at which a listener or a source counts as under water.
pub const DEEP: f32 = 0.3;

/// Depth of the sea past which sound in it spreads over a cylinder and not a sphere: farther
/// than that it falls as `1 / sqrt(r)`.
pub const SEA_DEPTH: f32 = 10.0;

/// Corner of what an ear under water hears, through the bones of the head and not the ear drum,
/// and the share of the bearing it keeps: under water a head tells direction poorly.
pub const WET_EAR: (f32, f32) = (1200.0, 0.3);

/// Share of the pressure that crosses the surface of the water, and the corner it leaves. A real
/// crossing keeps a thousandth of the energy, 30 dB; the game keeps 20 dB so that the world above
/// stays faintly heard.
pub const CROSS: (f32, f32) = (0.1, 650.0);

/// Share of the level a hill between a source and the listener leaves, and the corner of what
/// bends over it.
pub const HIDDEN: (f32, f32) = (0.5, 700.0);

/// Points read along the line from the listener to a source to see whether the ground hides it,
/// and the metres at either end left unread: the ground under the feet hides nothing.
pub const SIGHT: (usize, f32) = (8, 1.5);

/// Reach of a footstep, the height of the ears over the soles, and the share of the thud and the
/// ring of the listener's own step that the body carries, which is all of it a vacuum leaves.
pub const STEP: (f32, f32) = (1.7, 0.5);

/// Reach of a blow and of a swing, and the share of a blow the body carries when it lands on the
/// listener or on what it holds. At 1 metre a blow is at most 0.8 dB louder than the old law of
/// half the level at 10 metres, and quieter past 1.1 metres.
pub const HIT: (f32, f32) = (1.0, 0.25);

/// Metres from the centre of the listener's body within which a blow touches it or what it holds:
/// the length of a spear thrust.
pub const TOUCH: f32 = 2.2;

/// Reach of the voice of the companion: at most 0.8 dB louder than the old law of half the level
/// at 6 metres, and quieter past 0.8 metres.
pub const BUDDY: f32 = 0.7;

/// Share of the half-level distance of an animal call that is its reach: at most 0.8 dB louder
/// than the old law beside the animal, and quieter past a ninth of it.
pub const CALL: f32 = 0.1;

/// Distance and reach of far thunder, so that the level of a clap is its level 1000 metres off.
pub const THUNDER: f32 = 1000.0;

/// Height of a thunder clap over the ground, as a share of its distance.
pub const THUNDER_RISE: f32 = 0.3;

/// Reach of the boot pump, and the share of it the body carries: the pump is strapped to it.
pub const PUMP: (f32, f32) = (1.7, 0.6);

/// Radius in metres of the cabin around the seat, the share of the pressure of a sound outside it
/// that comes through the closed hull to ears in the seat, 10 dB down, and the corner the hull
/// leaves: glass and plating pass the low end and stop the rest.
pub const HULL: (f32, f32, f32) = (2.5, 0.3, 500.0);

/// Reach of the sounds of the cabin, its relays and its chimes, heard from outside through the
/// hull: 32 dB down for a chase view 12 metres back.
pub const CABIN_REACH: f32 = 0.3;

/// Level of what the ships make in the seat against the chase view: 0.63, 4 dB down. The cabin
/// gives about a decibel of it back as reflections.
pub const SEAT: f32 = 0.63;

/// Where the panel of the cockpit is for ears in the seat, in their own axes, and the reach of its
/// relays and chimes there: heard at their level, a little below and ahead.
pub const PANEL: ([f32; 3], f32) = ([0.0, -0.3, -0.5], 0.6);

/// Samples the lines of a room hold: 42.7 milliseconds at 48 kHz, past the farthest wall of the hall
/// of the habitat, a power of two.
pub const ROOM_LINE: usize = 2048;

/// The cabin of the ship, about 1.5 cubic metres: the canopy and the panels of a cabin a metre or so
/// across send four reflections back within 2 to 6 ms (it has no fifth and sixth), its tail dies in
/// 0.15 seconds over one loop of 7.1 ms (both loops the same), the walls damp it over 3500 Hz, and its
/// modes add 3.5 dB at 350 Hz, the box of a small room. Its reflections are 0.35 of what is heard.
pub const CABIN: Shape = Shape {
    taps: [
        (2.1, 0.42, 0),
        (3.3, 0.36, 1),
        (4.6, 0.3, 0),
        (5.7, 0.26, 1),
        (1.0, 0.0, 0),
        (1.0, 0.0, 1),
    ],
    loops: [7.1, 7.1],
    decay: 0.15,
    damp: 3500.0,
    modes: (350.0, 1.2, 0.5),
    wet: 0.35,
};

/// Mean absorption coefficient of the inside of the habitat: painted metal panels and a hard floor
/// take 5 to 10 percent, the lockers, the bed, the bench and the crates raise the mean to a quarter.
/// Sabine's law gives the hall a tail of about 0.49 seconds with it.
pub const ABSORB: f32 = 0.25;

/// Corner in hertz of the damping of the walls of the hall on each pass of its tail.
pub const HALL_DAMP: f32 = 4000.0;

/// Length of the second loop of the tail of the hall against the first, which lasts the mean free
/// path: not a ratio of small whole numbers, so the two never ring together.
pub const LOOPS: f32 = 1.31;

/// The modes of the hall at its Schroeder frequency: their resonance and how much they add, 2.3 dB.
pub const HALL_MODES: (f32, f32) = (1.0, 0.3);

/// Share of the pressure of a sound that the shut walls of the habitat let through, 15 dB down, and
/// the corner in hertz they leave. A wall of that mass stops far more, but its windows, its vents and
/// the gaps round its sliding door leak: a partition that would stop 40 dB stops 13 with 5 percent of
/// it open, https://en.wikipedia.org/wiki/Sound_transmission_class.
pub const WALL: (f32, f32) = (0.18, 650.0);

/// Corner in hertz of each of the two poles of the low-pass the walls make on the beds of the open
/// air: together 3 dB down near 650 Hz and 12 dB an octave over it.
pub const WALL_POLE: f32 = 1000.0;

/// Share of the way from the shut walls to the open air an open door gives a sound straight out of
/// it, 2.6 of the 39 square metres of the front wall, and the share of that it still gives a sound
/// from the side of the house or from behind it.
pub const OPENING: (f32, f32) = (0.7, 0.3);

/// Metres from the doorway within which ears in the habitat hear the open air through the open door
/// at its full share; deeper in, the share falls as `1 / r`.
pub const DOOR_NEAR: f32 = 2.0;

/// Corner in hertz of a way with nothing in it, which the corner through an open door tends to.
pub const CLEAR_HZ: f32 = 16_000.0;

/// Reach in metres of the door of the habitat, a leaf of about 2.9 square metres, and metres from
/// the middle of its doorway out to the face of its shut leaf, past the outer face of the front wall:
/// half the 0.25 m wall and the 0.08 m leaf, a little over.
pub const DOOR: (f32, f32) = (1.5, 0.21);

/// The open air: the ground a body high under the ears sends the first reflections back within 2.5
/// to 3.5 ms, the slopes, rocks and trees round about send a few faint ones within 17 to 39 ms, and
/// nothing rings after them: the tail dies in 0.3 seconds. It has no modes. Outdoors the direct
/// sound carries most of what is heard, so the reflections are 0.25 of it.
pub const OPEN: Shape = Shape {
    taps: [
        (2.5, 0.3, 0),
        (3.5, 0.25, 1),
        (17.0, 0.12, 0),
        (23.0, 0.1, 1),
        (31.0, 0.07, 0),
        (39.0, 0.06, 1),
    ],
    loops: [27.0, 35.4],
    decay: 0.3,
    damp: 2500.0,
    modes: (200.0, 0.7, 0.0),
    wet: 0.25,
};

/// Most a sound sent to the open air or a cave rings against what arrives straight, as a factor of
/// the share it sends at its reach: the direct sound falls 6 dB per doubling of the distance while
/// the field of reflections holds, so a far sound is mostly echo, up to 12 dB more of it.
pub const OPEN_RISE: f32 = 4.0;

/// Metres under the ground at which the ears begin to hear a cave, and at which they hear only the
/// cave: a hole a body deep is still the open air.
pub const CAVE: (f32, f32) = (1.0, 4.0);

/// Size in metres of the chamber a cave sounds like, across, high and deep: 585 cubic metres, its
/// farthest wall 38 ms away and back.
pub const CAVE_SIZE: Vec3 = Vec3::new(9.0, 5.0, 13.0);

/// Mean absorption coefficient of the bare rock of a cave, with its rubble and its dust. Sabine's
/// law gives the chamber a tail of about 1.4 seconds with it, three times the hall of the habitat.
pub const CAVE_ABSORB: f32 = 0.15;

/// Corner in hertz of the damping of the rock on each pass of the tail of a cave: the highs die
/// first and the rumble rings on.
pub const CAVE_DAMP: f32 = 2200.0;

/// Share of the reflections of a cave in what the ears hear.
pub const CAVE_WET: f32 = 0.5;
