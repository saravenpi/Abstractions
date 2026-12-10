//! Tuning of the stars the sky shows: how far the air makes them flicker.

/// Share of its light a star loses or gains through the air at the zenith of a home atmosphere,
/// the swing of its brightness from its mean. Scintillation grows with the air a star is seen
/// through, as 1 over the sine of its altitude, which `starfield.wesl` takes. Naked-eye
/// scintillation at the zenith is a few per cent; this is a tuning value, not a measurement. A
/// share of its light, from 0 to 1.
pub const TWINKLE_DEPTH: f32 = 0.05;

/// Angular radius of the core of a star's point spread, the part every star has whatever its
/// light. Unit: radians.
pub const CORE_RADIUS: f32 = 0.0035;

/// How far the halo of a star reaches, in cores, per root of its linear light. The scatter of a
/// point falls as the inverse square of the distance, so the radius where it sinks into the dark
/// grows as the root of the light that falls on it. Unit: cores per root of linear light.
pub const HALO_GAIN: f32 = 4.0;

/// Most the halo of a star reaches, in cores, however bright the star. Unit: cores.
pub const HALO_MOST: f32 = 8.0;

/// Light, as the base 10 logarithm, at which a star reaches [`GAIN_FLOOR`]. Below it the gain stays
/// at the floor, so the faintest stars of the sky still show. A red dwarf of a hundredth of the Sun
/// seen from 10 light-years sits here. Unit: decades of linear light (log10 of light).
pub const STAR_FAINT: f32 = -4.0;

/// Decades of light a star climbs from [`GAIN_FLOOR`] to [`GAIN_CEIL`]. The gain rises by the same
/// step for each step of light across this span. The Sun seen from 5.6 light-years is at the
/// ceiling, from 10 light-years at 2.9 and from 50 light-years at 1.2. A red dwarf of 0.07 Suns
/// seen from 10 light-years is at 1.5. Unit: decades of linear light (log10 of light).
pub const STAR_SPAN: f32 = 2.5;

/// Least gain of a star, so that the faintest stars of the sky still show. The gain of a star
/// reaches this at [`STAR_FAINT`] and stays here below it. Unit: linear light.
pub const GAIN_FLOOR: f32 = 0.5;

/// Most gain of a star, so that the sky does not blow out. Above 1.8, the threshold of the bloom,
/// so the brightest cores bloom. Unit: linear light.
pub const GAIN_CEIL: f32 = 3.5;

/// Light past which a star gains more than [`GAIN_CEIL`] allows: the sun of the sky, which no other
/// star comes near. Below it every star keeps the plain gain. Unit: the base 10 logarithm of the
/// linear light, as the flux of the star field.
pub const SUN_TOP: f32 = 2.0;

/// Decades of gain a star gains per decade of light past [`SUN_TOP`]. Set so the sun keeps its
/// speck at about the luminance of its disc, 8 at the edge of the disc, and still shows about 5.5
/// at the edge of its system, where the other stars stop at [`GAIN_CEIL`]. A tuning value, not a
/// measurement. Unit: ratio.
pub const SUN_SLOPE: f32 = 0.06;
