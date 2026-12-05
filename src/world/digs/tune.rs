//! Tuning of the colour of dug ground: the warm dark grey of the rock a dig lays bare.

/// Least and greatest sRGB value, the mean of the three channels, of bared rock: dark enough to read as
/// stone under the soil, never as dark as a hole. Unit: sRGB channel, 0 to 1.
pub const BEDROCK_VALUE: (f32, f32) = (0.28, 0.42);

/// Factors on each sRGB channel of bared rock: more red than green and more green than blue, a warm
/// grey-brown that sky light cannot turn teal. Unit: factor on the value.
pub const BEDROCK_WARM: [f32; 3] = [1.12, 1.0, 0.86];
