//! Tuning of the soft sprites. Sizes are in metres, times in seconds, rates per second.

/// Sprites alive at once: puffs of dust, spray and mist, and the wet marks laid on surfaces. A new one
/// past this takes the slot of the one nearest its end.
pub const SPRITES: usize = 128;

/// Trails of flying globs drawn at once.
pub const TRAILS: usize = 8;

/// Past places a trail keeps, the newest first: one less segment is drawn.
pub const TRAIL_POINTS: usize = 9;

/// Quads of the one mesh: one per sprite, then one per segment of every trail.
pub const QUADS: usize = SPRITES + TRAILS * (TRAIL_POINTS - 1);

/// Power of the radial falloff of a sprite, unitless: its opacity is `(1 - r²)` to this, 1 at the
/// centre and 0 at the rim, so the edge is soft at any resolution.
pub const EDGE: f32 = 1.6;

/// Share of the ground up in the normal of a puff, against the way out from its centre: under 1 the
/// puff is lit as a round cloud, its sunny side bright and the far side dim.
pub const DOME: f32 = 1.2;

/// Metres from the eye under which a sprite is gone, and over which it is whole, so a puff that
/// passes through the camera never fills the picture.
pub const NEAR: (f32, f32) = (0.6, 2.0);

/// Drag on a puff in air of home thickness, per second: dust slows to a third of its speed in about
/// a second.
pub const DRAG: f32 = 1.1;

/// Upward pull of warm, stirred dust in home air, in metres per second squared.
pub const LIFT: f32 = 0.6;

/// Least height of the middle of a puff over its ground, as a share of its radius: it rolls along
/// the ground half sunk, never under it.
pub const SUNK: f32 = 0.2;

/// Share of its life a sprite takes to grow to full opacity.
pub const FADE_IN: f32 = 0.08;

/// Metres a mark laid on a surface floats over it, so the surface does not hide it.
pub const LAY_LIFT: f32 = 0.015;

/// Wetness a trail is drawn with: 1 is as glossy as a wet surface gets.
pub const TRAIL_WET: f32 = 0.9;
