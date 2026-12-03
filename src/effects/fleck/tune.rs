//! Tuning of the flecks.

/// Seconds a fleck flies at most before it is let go, whatever it met.
pub const LIFE: f32 = 8.0;

/// Roughness of a wet fleck, unitless: blood shines.
pub const WET: f32 = 0.12;

/// Least radius in metres of a dry fleck that is a chunk, which bounces and settles: a smaller one is
/// a speck of dust, gone where it lands.
pub const CHUNK_LEAST: f32 = 0.012;

/// Seconds of motion a drop is drawn stretched over: about the time the eye holds a picture of it.
pub const BLUR: f32 = 0.03;

/// Share of its speed into the ground a chunk keeps when it bounces: loose rock on soil.
pub const BOUNCE: f32 = 0.25;

/// Share of its speed along the ground a chunk loses when it bounces.
pub const SCUFF: f32 = 0.4;

/// Coefficient of friction of a chunk on the ground: tan 32 degrees, the angle of repose of loose
/// rock. On a slope steeper than that a chunk slides on.
pub const FRICTION: f32 = 0.625;

/// Metres per second under which a chunk is still enough to rest, or too slow to bounce.
pub const STILL: f32 = 0.3;

/// Metres under the terrain the ground a thrower names must lie for a fleck to land on it instead of
/// on the terrain: a cave floor does, a foot on the surface does not.
pub const CAVE: f32 = 2.5;

/// Seconds a chunk lies at rest before it fades, and the seconds it fades over.
pub const REST: (f32, f32) = (2.5, 1.5);

/// Radians per second a chunk tumbles at for each metre per second it leaves at, over its size in
/// metres: a small fast chunk spins fast.
pub const TUMBLE: f32 = 0.05;

/// Seconds a spark glows before it is cold, if it does not land first.
pub const SPARK_LIFE: f32 = 0.5;

/// Seconds a drop or a speck handed to the soft sheet flies at most before it meets its ground.
pub const DROP_LIFE: f32 = 3.0;

/// Irregular chips a chunk is drawn as, one of them by slot, so a burst of chunks is not one shape.
pub const CHIPS: usize = 4;
