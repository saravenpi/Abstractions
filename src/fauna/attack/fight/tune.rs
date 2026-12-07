//! Tuning of how animals fight: the beat of each move, how they take turns and keep their distance,
//! and how the largest animal strings its attacks. Seconds, metres and shares, each named below.

/// Least seconds of wind-up of any attack. A player reads a cue and starts to move in about a quarter
/// second, and a wind-up and strike of under a third of a second cannot be read at all.
pub const WIND_FLOOR: f32 = 0.5;

/// Least seconds a blow can land in.
pub const ACTIVE_FLOOR: f32 = 0.1;

/// Least seconds of recovery after any attack: the opening a player punishes.
pub const RECOVER_FLOOR: f32 = 0.45;

/// Share of the first wind-up the second blow of a double move winds up for.
pub const CHAIN: f32 = 0.5;

/// Turns per second of the clock of an animal of the pick of its move among those that fit: it
/// changes many times a second, so an animal does not make the same move each time.
pub const ROLL: f32 = 7.31;

/// Share of its wind-up after which an attack stops tracking the robot and strikes where it was, at
/// the Relaxed level of the "Combat" setting, for every move alike.
pub const TRACK: f32 = 0.7;

/// Seconds an animal backs off after its attack before it may ask for a turn again.
pub const BACK_OFF: f32 = 0.9;

/// Least share of [`BACK_OFF`] an animal backs off for, and the most it adds: each back-off draws its
/// own, so a pack has no fixed beat.
pub const BACK_SPREAD: (f32, f32) = (0.6, 0.8);

/// Share of its top speed an animal that holds a turn and is watched by the robot curves in at, to
/// come at it from the flank.
pub const FLANK: f32 = 0.5;

/// Cosine of the angle off the way the robot faces within which it watches an animal.
pub const WATCHED: f32 = 0.6;

/// Seconds an animal holds a turn without attacking before it gives it up.
pub const PATIENCE: f32 = 3.5;

/// Metres past its strike a waiting animal keeps from the robot, and more per metre of its body.
pub const RING: (f32, f32) = (2.0, 0.5);

/// Metres further off an animal keeps while it backs off.
pub const BACK: f32 = 2.0;

/// Share of its top speed a waiting animal circles at.
pub const CIRCLE: f32 = 0.45;

/// Seconds a waiting animal circles one way before it turns about.
pub const SWAP: f32 = 1.8;

/// Seconds between two feints of a waiting animal, and seconds a feint lasts.
pub const FEINT: (f32, f32) = (2.2, 0.6);

/// Metres past its strike a feint steps in to.
pub const FEINT_HOLD: f32 = 0.6;

/// Seconds of waiting one metre nearer the robot is worth, when the turn goes to who waited longest.
pub const NEARER: f32 = 0.05;

/// Share every wind-up and every wait between two attacks takes at each level of the "Combat"
/// setting: Relaxed, Normal and Hard.
pub const GRIT: [f32; 3] = [1.3, 1.0, 0.8];

/// What one level of the "Combat" setting asks of the minds of the animals that fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dial {
    /// Odds from 0 to 1 that an attack holds at the peak of its wind-up before it strikes.
    pub delay: f32,
    /// Odds from 0 to 1 that a held attack is a feint, which a real attack follows at once.
    pub feint: f32,
    /// Animals that may close in and strike one robot at once.
    pub melee: usize,
    /// Animals that may attack one robot from afar at once besides them: a spit, a roar.
    pub ranged: usize,
    /// Share of its wind-up after which a light blow, a run and a big move stop tracking the robot.
    pub commit: [f32; 3],
    /// Radians a bite or a lunge may still turn toward the robot after it committed.
    pub bend: f32,
    /// True when an animal grows enraged after a share of its health lost or a run of staggers.
    pub rage: bool,
}

/// The minds of the animals at each level of the "Combat" setting. Relaxed fights as animals always
/// did: one attacker, no delays, every move committed at [`TRACK`]. Normal tracks late with the light
/// blows, early with the big ones, delays one attack in five, sends a second animal in once the first
/// swings, and lets a ranged attack join them. Hard delays more, feints and lets them grow enraged.
pub const DIALS: [Dial; 3] = [
    Dial {
        delay: 0.0,
        feint: 0.0,
        melee: 1,
        ranged: 0,
        commit: [TRACK; 3],
        bend: 0.0,
        rage: false,
    },
    Dial {
        delay: 0.2,
        feint: 0.0,
        melee: 2,
        ranged: 1,
        commit: [0.85, 0.6, 0.5],
        bend: 0.26,
        rage: false,
    },
    Dial {
        delay: 0.3,
        feint: 0.4,
        melee: 2,
        ranged: 1,
        commit: [0.85, 0.6, 0.5],
        bend: 0.26,
        rage: true,
    },
];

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

/// Seconds between two combos of the largest animal, whole, once wounded below half its health and
/// once near death below a quarter.
pub const COMBO_REST: (f32, f32, f32) = (2.0, 1.2, 0.8);

/// Least and most steps of a combo of the largest animal, and the seconds each later step waits:
/// whole, wounded or enraged, and near death.
pub const COMBO: [(u8, u8, f32); 3] = [(1, 2, 0.45), (2, 3, 0.3), (3, 4, 0.2)];

/// Share of the rest of an attack of the largest animal kept when another follows in its combo.
pub const CUT_REST: f32 = 0.3;

/// Seconds a step that needs the robot within its reach waits for it before the combo goes on.
pub const STEP_WAIT: f32 = 1.2;

/// Body lengths past its strike the largest animal keeps between two combos, and the share of its
/// top speed it circles at meanwhile.
pub const STALK: (f32, f32) = (0.3, 0.25);

/// Body lengths past its strike the largest animal backs off to when the robot is under its belly or
/// on its back and nothing it has strikes there, and the share of its top speed it steps aside at.
pub const UNDER_BACK: (f32, f32) = (0.6, 0.4);

/// Share of its top speed the largest animal steps round at to bring a robot on its flank or behind
/// it in front of it, when nothing it has strikes there.
pub const PIVOT: f32 = 0.35;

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
