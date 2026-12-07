//! Tuning constants of the metered exposure.

/// Illuminance in lux of a full day under the home star, in the game scale: the sun at its
/// zenith, 12,000, plus pi times the day sky of 650. At it the camera keeps the reference exposure
/// the whole game was tuned at. Unit: lux.
pub const REFERENCE_LUX: f32 = 14_000.0;

/// Stops of exposure the camera moves per stop of light that changes while the day dims, down to
/// [`DUSK_OPEN`]: a third of the way, as the owner tuned dusk and cloud, so a dull day still reads
/// dull. Past it the camera follows every stop of the night. Unit: stops per stop.
pub const FOLLOW: f32 = 0.35;

/// Stops the exposure brightens the picture over the reference while it follows a third of each
/// stop, reached under about 1,900 lux, a deep dusk. The sky, the fog and the clouds are painted
/// colours tuned at this gain and keep it past it: the night sky is not painted brighter for the
/// eye opening further. Unit: stops of EV100.
pub const DUSK_OPEN: f32 = 1.0;

/// Most stops the exposure darkens the picture under the reference, for light brighter than the
/// reference day. Unit: stops of EV100.
pub const DARKEN_LIMIT: f32 = 0.5;

/// The brightest the camera opens, as an EV100: a handheld camera at ISO 800, f/2.8 and 1/30 s,
/// about EV100 5, reached under about 150 lux. Under rock, where no sky light comes, and in the open
/// night alike, the eye opens this far and no further: a full moon and a moonless night both lie
/// past it, so a moonless night shows a twenty-fifth of a moonlit one, dark but not black, a
/// flashlight lights the ground some 15 m out, and the starlight of the Earth, 0.001 lux, stays
/// black. Unit: EV100.
pub const DARKEST_EV: f32 = 5.0;

/// Time constant in seconds of the camera going toward a darker exposure, when the scene gets
/// brighter: the eye closes quickly. Unit: seconds.
pub const TO_BRIGHT: f32 = 1.5;

/// Time constant in seconds of the camera going toward a brighter exposure, when the scene
/// gets darker: the eye opens slowly. Unit: seconds.
pub const TO_DARK: f32 = 5.0;

/// Change in EV100 below which the camera is not written again. Unit: stops.
pub const STEP: f32 = 0.01;

/// Time constant in seconds of the white balance: chromatic adaptation is 90 percent complete
/// after about a minute (Fairchild and Reniff, 1995), which is 26 seconds of time constant.
/// Unit: seconds.
pub const ADAPT_SECONDS: f32 = 26.0;

/// Reflectance of the field the eye adapts to: the mean grey of a land surface. Unit: none.
pub const MEAN_ALBEDO: f32 = 0.2;

/// The CAT02 factor `F` for an average surround. Unit: none.
pub const SURROUND: f32 = 1.0;

/// Change in the chromaticity of the white below which the camera is not written again.
pub const WHITE_STEP: f32 = 1.0e-4;

/// The linear colour of the light of the Sun, a black body at 5,780 K (`universe::chroma`), its
/// brightest channel 1. The game draws the daylight of the Sun as its neutral light, so the
/// balance is the identity under it and a redder or bluer star is measured against it. A test
/// holds it to the computed colour. Unit: linear RGB.
pub const SUN_LIGHT: bevy::math::Vec3 = bevy::math::Vec3::new(1.0, 0.8797, 0.8227);
