//! Tuning constants of the renderer: the pixel look, consistent across every window size, and
//! the pace meshes and images are sent to the GPU at.

/// Rows of game pixels the screen aims at: the window is drawn at the whole pixel scale that
/// brings its rows nearest this, so every window keeps about this vertical detail.
pub const REFERENCE_ROWS: u32 = 540;

/// Colour levels per channel kept by the banding, in levels.
pub const LEVELS: f32 = 40.0;

/// Most bytes of meshes and images uploaded to the GPU in one frame, in bytes: a burst of streamed
/// chunks spreads over a few frames instead of stalling one.
pub const UPLOAD_BYTES: usize = 64 << 20;

/// Frames a new mesh is marked changed, in frames: a burst of up to this many times
/// [`UPLOAD_BYTES`] is uploaded before the last mark.
pub const FRESH_FRAMES: u8 = 8;
