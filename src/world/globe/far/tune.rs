//! Tuning of the far ball bake.

/// Depth of a hollow, in texel widths, at which a texel of the ball loses all of [`HOLLOW_GAIN`] of
/// its sky: how far its middle lies under the ring of ground one texel around it. A ring one texel
/// width higher stands about 34 degrees over the middle. A count of texel widths.
pub const HOLLOW_DEPTH: f32 = 1.0;

/// Most of the open sky a texel at the bottom of a hollow loses, the sine squared of a horizon 34
/// degrees up. A share of 1.
pub const HOLLOW_GAIN: f32 = 0.3;
