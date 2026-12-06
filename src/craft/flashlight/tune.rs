//! Tuning of the flashlight, in physical units.

/// Luminous flux of the beam in lumens: a hand flashlight of a few hundred lumens.
pub const LUMENS: f32 = 300.0;

/// Luminous efficacy of the emitter with its driver, in lumens per watt. Unit: lm/W.
pub const EFFICACY: f32 = 60.0;

/// Electric power the flashlight draws while lit, in watts: [`LUMENS`] over [`EFFICACY`], 5 W,
/// so one lead cell lights it for about an hour and three quarters.
pub const POWER: f32 = LUMENS / EFFICACY;

/// Half angle of the beam in radians: 15 degrees, a cone of 30 degrees.
pub const HALF_ANGLE: f32 = 0.261_8;

/// Share of the half angle inside which the beam is at full strength: the hot spot. Unit: none.
pub const HOT_SPOT: f32 = 0.5;

/// Illuminance in lux under which the beam no longer shows, where its range ends: ground lit by
/// 1 lux shows at about a fifth of a percent of white through a camera opened for the dark,
/// EV100 5. Unit: lux.
pub const FLOOR_LUX: f32 = 1.0;

/// Radius of the lens in metres, the size of the source for highlights. Unit: m.
pub const LENS_RADIUS: f32 = 0.02;

/// Full charge of a cell, in percent.
pub const FULL: u8 = 100;
