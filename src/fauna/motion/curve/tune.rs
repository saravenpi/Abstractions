//! Tuning of the attack curves and of the poses of each move: the counter-move, the hold, the
//! follow-through and how far each part of the body goes.

/// Size of the counter-move at the start of a wind-up: the load dips below rest by about a quarter of
/// this, the other way, before it builds. Unitless.
pub const COUNTER: f32 = 0.45;

/// Share of the load a held wind-up gives up as it trembles, and the tremble in hertz: a muscle held
/// at its limit shivers.
pub const TREMBLE: (f32, f32) = (0.06, 7.0);

/// Share of the strike a part goes past its strike pose before it springs back: this plan's start
/// value, between 5 and 15 percent, to tune on the probe.
pub const OVERSHOOT: f32 = 0.1;

/// Share of the recovery the body stays thrown out, swinging about its strike pose, before it comes
/// home.
pub const LULL: f32 = 0.25;

/// Share of a strike a feint throws, and the seconds it takes at least: a checked lunge.
pub const FEINT: (f32, f32) = (0.3, 0.12);

/// Frequency of the follow-through spring over the frequency of the body, and its least, in hertz:
/// the overshoot peaks within a tenth of a second, while the blow still lands.
pub const OVER_RATE: (f32, f32) = (2.0, 2.0);

/// Least and most damping of the follow-through spring: always below critical, so it overshoots.
pub const OVER_DAMP: (f32, f32) = (0.4, 0.7);

/// Width and height of a body over its length, to guess its mass from its length alone.
pub const BULK: f32 = 0.4;

/// Damping of the neck and of the tail while the body attacks: looser than at ease, so the head
/// drops after a slam and the tail whips after a spin.
pub const LAG: [f32; 2] = [0.55, 0.3];

/// Hip heights a joint of a neck or a tail keeps over the floor while the body attacks, and the tip
/// of a neck, which carries the head.
pub const FLOOR_CLEAR: [f32; 2] = [0.05, 0.3];

/// Hip heights a braced torso and the tip of a neck keep under the roof of a cave.
pub const ROOF_CLEAR: f32 = 0.4;

/// Radians a slam rears on the hind legs, hip heights it falls, and the share its torso squashes.
pub const SLAM: (f32, f32, f32) = (0.45, 0.35, 0.12);

/// Radians a rear stands up on the hind legs, and how high it lifts each forefoot, as a share of the
/// leg.
pub const REAR_UP: (f32, f32) = (0.8, 0.6);

/// Radians a spin turns the other way first, hip heights it crouches, radians it leans into the turn,
/// and the share of a turn it carries past its end.
pub const SPIN: (f32, f32, f32, f32) = (0.4, 0.15, 0.15, 0.04);

/// Hip heights a leap crouches, rises at the top of its arc and crouches again as it lands, the share
/// of the leg it tucks its feet by, and radians it pitches nose up then down in the air.
pub const LEAP: (f32, f32, f32, f32, f32) = (0.35, 0.6, 0.3, 0.25, 0.3);

/// Radians a toss flings the head up about the root of the neck, and pitches the forequarters up.
pub const TOSS: (f32, f32) = (0.7, 0.25);

/// Hip heights a rush runs low.
pub const RUSH_LOW: f32 = 0.2;

/// Radians a dive pitches nose down, and radians each wing folds back along the body.
pub const DIVE: (f32, f32) = (0.6, 1.2);

/// Radians a roar lifts the head, then drops it as it thrusts it out, the share of the reach of the
/// neck it thrusts, radians it rears, and the share its chest swells.
pub const ROAR: (f32, f32, f32, f32, f32) = (0.6, 0.3, 0.6, 0.15, 0.12);
