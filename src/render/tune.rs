//! Tuning constants of the renderer: the pace meshes and images are sent to the GPU at.

/// Most bytes of meshes and images uploaded to the GPU in one frame, in bytes: a burst of streamed
/// chunks spreads over a few frames instead of stalling one.
pub const UPLOAD_BYTES: usize = 64 << 20;

/// Frames a new mesh is marked changed, in frames: a burst of up to this many times
/// [`UPLOAD_BYTES`] is uploaded before the last mark.
pub const FRESH_FRAMES: u8 = 8;
