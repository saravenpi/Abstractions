//! Tuning constants of the scene lights.

/// Lowest height of a light above the horizon, as a sine, at which its shadows come on.
pub const SHADOW_HEIGHT: f32 = 0.02;

/// Sine of height under [`SHADOW_HEIGHT`] a light must sink before its shadows go off again, so a
/// light that hovers at the threshold does not switch its shadow maps on and off. Unit: sine.
pub const SHADOW_BAND: f32 = 0.01;

/// Share of its lux floor a light keeps its shadows down to once they are on, for the same reason.
/// Unit: share of 1.
pub const SHADOW_KEEP: f32 = 0.8;

/// Sine of height over [`SHADOW_HEIGHT`] through which the shadow of the sun grows from nothing to
/// whole, in the shaders that light by the place (`SHADOW_DAWN` in `daylight.wesl`), so the shadow
/// maps coming on or going off show no step. Unit: sine.
#[cfg(test)]
pub const SHADOW_RISE: f32 = 0.06;

/// Distance from the camera in metres at which the first shadow cascade ends, whatever the reach.
/// It holds the robot and the companion in third person: at 12 m one texel of a 2048 map is under
/// 2 cm, so a leg 10 cm wide is five texels and the 5 by 5 filter of the shadow keeps its shape.
/// The first cascade used to end at a quarter of the reach, 28 m: 4.3 cm texels, which the filter
/// smeared over 20 cm, more than a limb, so the robot cast a blob. Unit: metres.
pub const FIRST_BOUND: f32 = 12.0;

/// Half the diagonal of the far face of the view of the game camera per metre of depth: the 75 degree
/// vertical field of view on a 16 by 9 picture, `tan(37.5°) * sqrt(1 + (16/9)²)`. Bevy sizes a
/// cascade by that face, so it gives the size of a texel of the first cascade. Unit: none.
pub const VIEW_SPREAD: f32 = 1.565;

/// Depth bias of the shadow maps in texels of the first cascade: it only covers the rounding of the
/// depth, since the normal bias already lifts a lit face clear of its own texel. Half a texel keeps the
/// shadow of a foot on the ground it stands on. Unit: texels.
pub const DEPTH_TEXELS: f32 = 0.5;

/// Normal bias of the shadow maps in texels, which Bevy scales by the texel of each cascade: the 13-tap
/// filter of its shadows reads about two texels round a point, so a face at a slant to the sun needs a
/// lift of up to that much, times the sine of the slant, to show no acne. Bevy's own default, now set by
/// name. Unit: texels.
pub const NORMAL_TEXELS: f32 = 1.8;

/// Share of a cascade that overlaps the next, so the cascades blend. A share of 1.
pub const OVERLAP: f32 = 0.2;

/// Illuminance in lux of the moon below which it casts no shadow: a sixth of a full moon, about
/// what the night ambient light already gives, so a shadow would not read.
pub const MOON_SHADOW_LUX: f32 = 60.0;

/// Illuminance in lux below which the light of a lamp is lost in the ambient light of the night,
/// about a sixtieth of it (the night is about 310 lux), and where its range ends. It is what the
/// 3.5 m range of the lamp of the robot, 850 lm, gives under the inverse square law. Unit: lux.
pub const LOCAL_FLOOR_LUX: f32 = 5.5;

/// Steps per octave the size of a shadow cascade is rounded up to, so a field of view that
/// breathes with pitch, speed and shake changes the size of a shadow texel only when it crosses a
/// step, and far shadow edges stop swimming. Eight steps cost at most 9 percent of the sharpness.
pub const CASCADE_STEPS: f32 = 8.0;
