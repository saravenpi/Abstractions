//! Tuning constants of the mining laser on the ship: its trigger, its coolant loop, the search for
//! the ground along its beam and the light it gives.

use bevy::prelude::MouseButton;

/// The mouse button the pilot holds to fire the mining laser. The left one steers the ship.
pub const FIRE: MouseButton = MouseButton::Right;

/// Heat capacity of the coolant loop of the ship in joules per kelvin: 30 kg of water and glycol
/// at about 3,600 J per kilogram per kelvin.
pub const COOLANT: f32 = 30.0 * 3_600.0;

/// Kelvin over its working temperature at which the coolant loop cuts the laser out: the diodes
/// of a fibre laser lose their wavelength and their life past about 15 K.
pub const TRIP: f32 = 15.0;

/// Kelvin over its working temperature under which a laser that cut out may fire again.
pub const RESUME: f32 = 5.0;

/// Farthest the beam is looked along against the colliders of the ground, in metres: past the
/// chunks that carry colliders, the shape of the ground is marched instead.
pub const SOLID_REACH: f32 = 200.0;

/// Most steps of the march along the beam, the share of the height over the ground each step
/// takes, and its shortest and longest step in metres.
pub const MARCH: (usize, f64, f64, f64) = (256, 0.6, 0.5, 40.0);

/// Halvings that find where the beam meets the ground between the last two steps of the march.
pub const HALVINGS: usize = 16;

/// Farthest in metres the spot may move from where its rock started to spall and keep what it
/// spalled.
pub const SPAN: f64 = 0.5;

/// Radius in metres of the green pilot beam that rides the infrared beam: it is seen only where
/// air scatters it.
pub const PILOT: f32 = 0.01;

/// Temperature in kelvin of the melt and the flakes at the spot, the share from 0 to 1 of the light
/// absorbed there that leaves as their glow, and the lumens per watt of a black body at that
/// temperature.
pub const GLOW: (f32, f32, f32) = (2_000.0, 0.1, 2.0);
