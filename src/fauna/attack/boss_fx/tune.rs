//! Tuning of the globs of spit in flight and of their splash. Sizes are in metres or in radii of the
//! glob, times in seconds.

/// Seconds of motion a glob is drawn stretched over along its flight: the time the eye holds it.
pub const BLUR: f32 = 0.03;

/// Width of the trail of a glob at its head, in radii of the glob.
pub const TRAIL_WIDE: f32 = 1.4;

/// Seconds between two drops a glob sheds in flight.
pub const SHED: f32 = 0.05;

/// Radius of a drop shed in flight or thrown by a splash, in radii of its glob.
pub const DROP: f32 = 0.2;

/// Share of the speed of a glob a drop it sheds keeps, and how far off its way it leans, unitless.
pub const SHED_LOOK: (f32, f32) = (0.85, 0.15);

/// Share of its speed a glob keeps off the surface it strikes, along its flight mirrored off it.
pub const REBOUND: f32 = 0.35;

/// How far the drops of a splash lean off the mirrored flight toward any way out of the surface.
pub const SCATTER: f32 = 0.6;

/// Radius of the wet mark a glob leaves, in radii of the glob, at first and the metres per second it
/// spreads at; seconds it lasts; its opacity.
pub const MARK: (f32, f32, f32, f32) = (2.5, 1.5, 8.0, 0.85);

/// Share of its colour the wet mark keeps: wet spit darkens what it soaks.
pub const MARK_TONE: f32 = 0.75;

/// Metres between the heights the slope of the ground under a glob is read from.
pub const SLOPE_SPAN: f32 = 0.25;

/// Metres ahead of its next step a glob looks for a solid in its way, past the way it flies in a frame.
pub const LOOK_AHEAD: f32 = 0.5;

/// Linear RGB colour of the dust a stomp raises on the floor of a cave chamber: dark grey rock.
pub const CAVE_DUST: [f32; 3] = [0.16, 0.15, 0.14];
