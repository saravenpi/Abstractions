//! Tuning of the mind of an animal: how far it probes the ground, how often it thinks at each level,
//! when it counts as stuck and how it gets out.

/// Want of a way square to the wish, as a share: the wish itself counts 1, and ways are wanted down to a
/// little behind the side, about 104 degrees from the wish.
pub const SIDE: f32 = 0.25;

/// Danger within which of the least dangerous way a way is still open, from 0 to 1.
pub const BAND: f32 = 0.05;

/// Want added to the way an animal already goes, as a share of a full wish: the hysteresis that keeps
/// it from flipping between two ways as good as each other.
pub const HOLD: f32 = 0.2;

/// Danger of a thing that is in the way but not yet within a stride: a far wall, a body, a far rock.
pub const SOFT: f32 = 0.6;

/// Hip heights of the first probe ahead of a body: one stride.
pub const STRIDE: f32 = 1.2;

/// Least metres of the first probe ahead of a body, however small it is.
pub const STRIDE_MIN: f32 = 0.3;

/// Seconds of its speed between two probes along a way, so a running body sees a cliff in time to stop.
pub const AHEAD: f32 = 0.35;

/// Hip heights a body steps down at once: a fall deeper than this, and steeper than it walks, is a cliff.
pub const DROP: f32 = 1.0;

/// Body heights of water a swimmer needs over the bed where it swims and ahead of it.
pub const DRAFT: f32 = 1.5;

/// Metres per second of wish under which an animal has no goal: it shuffles on the spot, and nothing
/// of its mind runs.
pub const MOVING: f32 = 0.15;

/// Cosine of the angle between the wish now and the wish at its last thought past which an animal
/// thinks again at once: about 45 degrees.
pub const RETHINK: f32 = 0.7;

/// Seconds between two thoughts of an animal near a robot.
pub const THINK_NEAR: f32 = 0.1;

/// Seconds between two thoughts of an animal at mid distance from every robot.
pub const THINK_MID: f32 = 0.25;

/// Seconds between two thoughts of an animal far from every robot.
pub const THINK_FAR: f32 = 0.5;

/// Metres from the nearest robot past which an animal is far: one probe a way and no whiskers.
pub const MID: f32 = 90.0;

/// Seconds between two casts of the whiskers of an animal near a robot.
pub const WHISK_NEAR: f32 = 0.2;

/// Seconds between two casts of the whiskers of an animal at mid distance.
pub const WHISK_MID: f32 = 0.6;

/// Radians per second an animal of natural frequency 1 Hz turns its way at: a tonne turns at about
/// 110 degrees a second, a kilogram at about 340.
pub const TURN: f32 = 2.0;

/// Share of its speed an animal keeps while its way is square to the way it chose: it slows into a turn.
pub const TURN_SLOW: f32 = 0.3;

/// Seconds over which an animal with a goal must have moved, or it is stuck.
pub const WINDOW: f32 = 1.5;

/// Share of the way its wish would take it over [`WINDOW`] under which an animal is stuck.
pub const PROGRESS: f32 = 0.2;

/// Least metres an animal with a goal moves over [`WINDOW`] when it is not stuck.
pub const LEAST: f32 = 0.1;

/// Seconds a stuck animal goes aside or back before it tries its goal again.
pub const DETOUR: f32 = 1.5;

/// Times in a row an animal gets stuck before it gives its goal up.
pub const TRIES: u8 = 3;

/// Windows of free movement after which an animal forgets it was stuck.
pub const FREE: u8 = 3;

/// Seconds an animal that gave its goal up stands before it tries again.
pub const GIVE_UP: f32 = 6.0;

/// Want of the uphill ways of a fleeing animal, as a share of its wish: prey runs for high ground.
pub const UPHILL: f32 = 0.2;

/// Want of the way to its place in the herd of a fleeing animal, as a share of its wish: a herd flees
/// together.
pub const TOGETHER: f32 = 0.35;

/// Cosine of the half angle of the cone towards what it flees that a fleeing animal shuns: 50 degrees.
pub const FACE: f32 = 0.64;

/// Body heights under the surface of the water a swimmer comes up to.
pub const SURFACE: f32 = 0.5;

/// Radians per second of the slow rise and dive of a swimmer between the bed and the surface: a whole
/// number of turns over the wrap of the rig's clock, about 42 seconds a dive.
pub const DIVE_RATE: f32 = 0.15;

/// Share of its top speed a swimmer or a flyer climbs and dives at.
pub const CLIMB: f32 = 0.5;

/// Metres from its goal within which another body is not in the way: the goal is that body, or beside it.
pub const BESIDE: f32 = 0.5;

/// Least share of its speed an animal keeps on a way it wants little: a detour is walked, not run.
pub const KEEN_LEAST: f32 = 0.4;

/// Cosine of the angle off its wish past which an animal is astray: about 72 degrees.
pub const ASTRAY: f32 = 0.3;

/// Seconds an animal goes astray before it gives its goal up for a while.
pub const PATIENCE: f32 = 8.0;

/// Share of its top speed an animal in a fight backs off at when it is nearer the robot than it keeps.
pub const BACK_SPEED: f32 = 0.6;

/// Metres past where it keeps within which an animal in a fight circles the robot: farther off it only
/// closes.
pub const CIRCLE_BAND: f32 = 4.0;

/// How much faster the largest animal of a planet turns its way than its mass alone allows, unitless:
/// its long strides carry it round, so it keeps the player in front of it.
pub const BOSS_TURN: f32 = 2.0;
