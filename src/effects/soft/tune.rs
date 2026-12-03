//! Tuning of the soft sprites. Sizes are in metres, times in seconds, rates per second.

/// Sprites alive at once: puffs of gas, marks laid on surfaces, sparks and drops. A new one past this
/// takes the slot of the one nearest its end.
pub const SPRITES: usize = 256;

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

/// Fade code of a corner, unitless: at or under it the corner glows and adds its light, and the metres
/// it fades in over before what is behind it are `HOT - code`.
pub const HOT: f32 = -2.0;

/// Times the light of a glowing sprite over its colour, unitless: hot gas and sparks are brighter than
/// anything lit, so they bloom.
pub const GLOW: f32 = 3.0;

/// Seconds of flight a streak is drawn over: about the time the eye holds a picture of a spark.
pub const STRETCH: f32 = 0.035;

/// Longest a streak is drawn, in metres, however fast it flies.
pub const STREAK_MAX: f32 = 2.5;

/// Share of the opacity of a streak left at its tail: its head, the leading edge, is the brightest.
pub const TAIL: f32 = 0.25;

/// Linear RGB colours hot gas and sparks cool through: orange, then the dim red of their end.
pub const COOLING: ([f32; 3], [f32; 3]) = ([1.0, 0.42, 0.08], [0.32, 0.045, 0.015]);

/// Share of its life a hot sprite takes to cool from its colour to orange; it reddens over the rest.
pub const TURN: f32 = 0.3;

/// Upward pull of hot gas in home air, in metres per second squared: it rises faster than dust.
pub const HOT_LIFT: f32 = 2.5;

/// Drag on a spark or a drop in home air, per second: small, as for a dense grain.
pub const FALL_DRAG: f32 = 0.35;

/// Share of its speed into the ground a spark keeps when it skips off it.
pub const SKIP: f32 = 0.3;
