//! Tuning constants of the ground: where a thing is put down, how near it is taken and drawn.

/// Distance ahead of the robot, past half the length of the thing, at which it is put down, in
/// metres: thrown forward clear of the robot, as in Minecraft, past the reach of the magnet along
/// the ground.
pub const AHEAD: f32 = 1.5;

/// Turns about the robot's up, in radians, at which a tool is tried in turn when another thing
/// lies where it would go: ahead, then to each side, then further around the feet.
pub const TURNS: [f32; 7] = [0.0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4];

/// Seconds a place a thing was put down at stays taken before the ground tells of the thing.
pub const RECENT: f64 = 10.0;

/// Longest drop from the middle of the robot down to the ground under a thing put down, in metres.
pub const FALL: f32 = 3.0;

/// Farthest from the robot the aim may land on a thing and the thing still be taken, in metres.
pub const REACH: f32 = 2.5;

/// Distance from the middle of the robot within which a thing on the ground ready to take is
/// drawn to it and taken, in metres: about 1.2 m along the ground from the feet.
pub const MAGNET: f32 = 1.5;

/// Seconds a thing on the ground takes to fly into the robot once it is drawn to it.
pub const PULL: f32 = 0.15;

/// Distance from the robot within which the things on the ground are drawn, in metres.
pub const DRAW: f64 = 150.0;

/// Seconds between two looks for things that came into or left the drawing distance.
pub const LOOK: f32 = 0.5;

/// Narrowest and widest a drawn heap is, in metres: a heap is as wide as the cube of its volume.
pub const HEAP_SIDE: (f32, f32) = (0.1, 0.8);

/// Thinnest a drawn tool is across, in metres.
pub const THIN: f32 = 0.03;

/// Mass of free room under which the pack takes nothing of a heap, in kilograms.
pub const CRUMB: f32 = 0.01;

/// How far from a break toward the robot a heap it spills is laid, and from how high over the ground
/// there the ray that finds it starts, in metres.
pub const SPILL: (f32, f32) = (0.4, 0.5);

/// Seconds after the ground was dug during which the things drawn near the dig are set on it again,
/// frame by frame: long enough for the dug ground to take a carve in, which it does within a frame
/// or two, a new region within a few.
pub const SETTLE: f32 = 0.5;

/// Farthest a thing on the ground drops to the floor of a hole dug under it, in metres: the deepest a
/// crater goes. With no floor that near it stays where it lies.
pub const DROP: f32 = 12.0;

/// Farthest a thing ground was filled over is lifted to the top of the fill, in metres: a little more
/// than the deepest fill of a level dig.
pub const LIFT: f32 = 2.5;

/// Least height between a thing and the ground under it for which it is moved, in metres.
pub const SLACK: f32 = 0.05;

/// Least depth of the craters under a thing for which the ground there counts as dug, in metres.
pub const DUG: f32 = 0.04;

/// Most new craters in one frame that are each remembered as a place to look at: past it every thing
/// drawn is looked at, as when a world loads.
pub const FRESH: usize = 8;
