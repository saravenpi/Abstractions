//! Tuning of how animals fight: the beat of each move, how they take turns and keep their distance,
//! and how the largest animal strings its attacks. Seconds, metres and shares, each named below.

use super::super::tune::{DASH, RECOVER, STRIKE};

/// Least seconds of wind-up of any attack. A player reads a cue and starts to move in about a quarter
/// second, and a wind-up and strike of under a third of a second cannot be read at all.
pub const WIND_FLOOR: f32 = 0.4;

/// Least seconds a blow can land in.
pub const ACTIVE_FLOOR: f32 = 0.1;

/// Least seconds of recovery after any attack: the opening a player punishes.
pub const RECOVER_FLOOR: f32 = 0.45;

/// Each move in the order of its number on the network: its wind-up in wind-ups of the body, its
/// strike in seconds, its recovery in wind-ups of the body, and its blows. The first six are the
/// attacks animals always made, with the beat they always had.
pub const MOVES: [(f32, f32, f32, u8); 9] = [
    (1.0, DASH, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, STRIKE, RECOVER, 1),
    (1.0, DASH, RECOVER, 1),
    (0.6, 0.12, 0.9, 1),
    (1.0, 0.16, 1.6, 2),
    (1.3, 0.24, 2.2, 1),
];

/// Share of the first wind-up the second blow of a double move winds up for.
pub const CHAIN: f32 = 0.5;

/// Body length in metres under which an animal with a mouth also snaps: a quick, light nip.
pub const SNAP_LENGTH: f32 = 2.0;

/// Turns per second of the clock of an animal of the pick of its move among those that fit: it
/// changes many times a second, so an animal does not make the same move each time.
pub const ROLL: f32 = 7.31;

/// Share of its wind-up after which an attack stops tracking the robot and strikes where it was.
pub const TRACK: f32 = 0.7;

/// Animals that may hold a turn to attack one robot at once. One, as in the brawlers where the
/// others circle and wait.
pub const ATTACKERS: usize = 1;

/// Seconds an animal backs off after its attack before it may ask for a turn again.
pub const BACK_OFF: f32 = 1.4;

/// Seconds an animal holds a turn without attacking before it gives it up.
pub const PATIENCE: f32 = 5.0;

/// Metres past its strike a waiting animal keeps from the robot, and more per metre of its body.
pub const RING: (f32, f32) = (2.0, 0.5);

/// Metres further off an animal keeps while it backs off.
pub const BACK: f32 = 2.0;

/// Share of its top speed a waiting animal circles at.
pub const CIRCLE: f32 = 0.3;

/// Seconds a waiting animal circles one way before it turns about.
pub const SWAP: f32 = 2.5;

/// Seconds between two feints of a waiting animal, and seconds a feint lasts.
pub const FEINT: (f32, f32) = (3.2, 0.6);

/// Metres past its strike a feint steps in to.
pub const FEINT_HOLD: f32 = 0.6;

/// Seconds of waiting one metre nearer the robot is worth, when the turn goes to who waited longest.
pub const NEARER: f32 = 0.05;

/// Share every wind-up and every wait between two attacks takes at each level of the "Combat"
/// setting: Relaxed, Normal and Hard.
pub const GRIT: [f32; 3] = [1.3, 1.0, 0.8];

/// Least and most seconds of the wind-up of an attack of the largest animal of a planet, before the
/// "Combat" setting: a player reads it, and must answer it at once.
pub const BOSS_WIND: (f32, f32) = (0.45, 0.7);

/// Most seconds of the wind-up of its stomp, the one big attack it is allowed to tell longer.
pub const BIG_WIND: f32 = 1.0;

/// Least and most seconds of the rest the spans of its attacks are shares of: its openings.
pub const BOSS_REST: (f32, f32) = (0.8, 1.4);

/// Froude number of the run of the largest animal: its long legs carry it at the square root of this
/// times the gravity times its hip height, as a gallop does, when that is faster than its kind runs.
pub const BOSS_FROUDE: f32 = 2.5;

/// Seconds between two combos of the largest animal, whole and once wounded.
pub const COMBO_REST: (f32, f32) = (2.0, 1.2);

/// Cosine of the angle off the way the largest animal faces past which the robot is behind it.
pub const BEHIND: f32 = -0.3;

/// Share of the rest of an attack of the largest animal kept when another follows in its combo.
pub const CUT_REST: f32 = 0.3;

/// Seconds a step that needs the robot within its reach waits for it before the combo goes on.
pub const STEP_WAIT: f32 = 1.2;

/// Body lengths past its strike the largest animal keeps between two combos, and the share of its
/// top speed it circles at meanwhile.
pub const STALK: (f32, f32) = (0.3, 0.25);

/// Seconds ahead the largest animal aims the later steps of a combo along the way the robot moves:
/// a player who dodges the same way twice runs into the second blow.
pub const LEAD: f32 = 0.5;

/// Rate per second at which the kept way of the robot follows its speed.
pub const DRIFT: f32 = 6.0;

/// Fastest in metres per second the largest animal takes the robot to move: a jump of the frame of
/// the animal is not a run.
pub const RUN_MOST: f32 = 15.0;

/// First number of the specials of the largest animal in a swing, the same as on the network.
pub const BOSS_MOVES: u16 = 16;
