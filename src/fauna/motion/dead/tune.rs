//! Tuning of the death of a body: how it comes to lie on the ground and how long that takes.

/// Metres every part of a dead body keeps over the ground: it rests on the ground, never in it.
pub const CLEAR: f32 = 0.01;

/// Radians a body that comes to lie on its side rolls about its length.
pub const SIDE: f32 = 1.45;

/// Radians a body that lies on its belly rolls about its length: it slumps a little to one side.
pub const BELLY: f32 = 0.2;

/// Width over height of the torso past which a body lies on its belly: too broad to roll on its side.
pub const BROAD: f32 = 1.4;

/// Legs past which a body lies on its belly, as a spider or a centipede does.
pub const MANY: usize = 4;

/// Radians under level a dead leg bone hangs at most, so a leg on top of a body lying on its side
/// reaches out over the ground instead of hanging down through the belly.
pub const DROOP: f32 = 1.2;

/// Radians under level a link of a neck, a tail or a spine, a head or a wing hangs at most: straight down.
pub const SAG: f32 = std::f32::consts::FRAC_PI_2;

/// Radians over level a limp part rises at most to keep off the ground.
pub const RISE: f32 = 0.6;

/// Weight, against the way it pointed, of the way out from the middle of the torso that a limp part
/// turns to as it falls, so the legs splay out and the neck and the tail reach away from the body.
pub const OUT: f32 = 0.5;

/// Radians a leg folds at each joint past its first bone, at most: the front legs toward the tail,
/// the hind legs toward the head.
pub const KNEE: f32 = 0.7;

/// Radians a link of a neck, a tail or a spine curls toward the back of the body, at most.
pub const CURL: f32 = 0.3;

/// Least share of [`KNEE`] and [`CURL`] a joint bends by; the key of the carcass draws the rest.
pub const BEND_LEAST: f32 = 0.6;

/// Angles a limp part tries for each part hanging limp from it, to know whether that part can still
/// keep off the ground.
pub const TRIES: usize = 5;

/// Halvings in the search for how far a limp part hangs.
pub const SEARCH: usize = 12;

/// Latest start of the buckling of the front and of the hind legs, in fall times: the key of the
/// carcass draws each.
pub const DELAY: f32 = 0.25;

/// Fall times the legs take to buckle once they start.
pub const BUCKLE: f32 = 0.4;

/// Start and length in fall times of the sag of the neck and the head to the ground.
pub const NECK: (f32, f32) = (0.25, 0.75);

/// Start and length in fall times of the drop of the tail.
pub const TAIL: (f32, f32) = (0.15, 0.6);

/// Start and length in fall times of the roll from the belly onto the side.
pub const ROLL: (f32, f32) = (0.45, 0.55);

/// Radians the torso pitches toward the end whose legs buckle first.
pub const PITCH: f32 = 0.35;

/// Hip height in metres and gravity in metres per second squared of a body whose fall time is one
/// second: a bigger body or a lighter gravity falls slower, as a pendulum swings.
pub const PACE: (f32, f32) = (1.0, 9.81);

/// Shortest and longest fall time in seconds.
pub const PACE_SPAN: (f32, f32) = (0.5, 3.0);

/// Radians the first bone of a leg turns ahead for the front legs and back for the hind legs, at the
/// first and the last rank, so the legs of one side lie side by side instead of in one another.
pub const SPREAD: f32 = 0.35;

/// Radians a limp part turns about the vertical at its joint, tried in this order, to find a way that
/// keeps it out of the torso and the limbs already laid.
pub const TWISTS: [f32; 7] = [0.0, 0.35, -0.35, 0.7, -0.7, 1.1, -1.1];

/// Times a limb is turned at its joint out of the limb it went into, at most, in one pose.
pub const PUSHES: usize = 6;

/// Radians a limb turns at its joint in one push, at most.
pub const PUSH_MOST: f32 = 0.5;

/// Metres past touching a limb is pushed out of another, so the two rest on each other.
pub const SLACK: f32 = 0.002;
