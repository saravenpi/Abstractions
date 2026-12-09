//! Tuning of the stars the sky shows: how far the air makes them flicker.

/// Share of its light a star loses or gains through the air at the zenith of a home atmosphere,
/// the swing of its brightness from its mean. Scintillation grows with the air a star is seen
/// through, as 1 over the sine of its altitude, which `starfield.wesl` takes. Naked-eye
/// scintillation at the zenith is a few per cent; this is a tuning value, not a measurement. A
/// share of its light, from 0 to 1.
pub const TWINKLE_DEPTH: f32 = 0.05;
