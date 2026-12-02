//! Tuning constants of aiming at things: how far the robot reaches and how the aim ray is read.

/// Farthest from the robot, in metres, the aim may land on a thing and the robot still use it:
/// about an arm and a step.
pub const REACH: f32 = 2.5;

/// Farthest reach any thing has, in metres: the aim ray goes this far past the robot.
pub const LONGEST: f32 = 4.0;

/// Distance in metres a thing may enter the aim ray behind the first solid it meets and still be
/// in sight: the faces of a thing and of the collider it stands on or in touch.
pub const EDGE: f32 = 0.05;

/// Smallest half side, in metres, of the box a thing is aimed at by: a javelin or a flat panel
/// would be too thin to aim at otherwise.
pub const THINNEST: f32 = 0.06;

/// Farthest behind the robot, along the aim, a thing may be in metres: in a view from behind, the
/// ray first passes over the ground the robot has its back to.
pub const BEHIND: f32 = 0.5;

/// Most levels of the tree of the robot read to tell its own colliders from a wall.
pub const DEPTH: usize = 6;
