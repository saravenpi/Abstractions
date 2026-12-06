//! Tuning of the mind of an animal in a fight: how it weighs its moves, how long it holds a delayed
//! blow, what it reads of the player and how long its rage lasts. Seconds, metres, radians and
//! unitless weights, each named below.

/// Moves an animal remembers, the last first, so it does not make the same one each time.
pub const RECENT: usize = 3;

/// Weight a move keeps for each time it is among the last [`RECENT`]: a move just made is picked
/// a third as often.
pub const VARIETY: f32 = 0.35;

/// Cosine of the angle off the way an animal faces past which the robot is in front of it.
pub const FRONT: f32 = 0.5;

/// Cosine of the angle off the way an animal faces past which the robot is behind it.
pub const BEHIND: f32 = -0.3;

/// Weight of a move that covers where the robot stands off the front: a tail behind, a spin or a
/// slam around.
pub const COVER: f32 = 3.0;

/// Weight of a tail swept at a robot on the flank: the tail reaches only part of the way round.
pub const FLANK_TAIL: f32 = 0.5;

/// Seconds the robot stands behind an animal before it turns to punish it.
pub const PUNISH_AFTER: f32 = 0.6;

/// Weight a move that covers the back gains once the robot stood behind for [`PUNISH_AFTER`].
pub const PUNISH: f32 = 3.0;

/// Seconds back the dodges of the player are counted over.
pub const READ_WINDOW: f32 = 3.0;

/// Dodges in [`READ_WINDOW`] past which the player is taken to roll a lot.
pub const DODGY: usize = 2;

/// Weight a move that covers ground around the body or runs gains on a player who rolls a lot.
pub const WIDE: f32 = 2.0;

/// Weight a light, quick blow gains while the player winds up a heavy one: it strikes first.
pub const QUICK: f32 = 2.5;

/// Weight a run or a big move gains on a player with little stamina left: it presses.
pub const PRESS: f32 = 1.8;

/// Share of its whole stamina under which the player is taken to be tired.
pub const SPENT: f32 = 0.3;

/// Least and most share of the wind-up a delayed blow holds at its peak.
pub const HOLD: (f32, f32) = (0.2, 0.5);

/// Odds added to a delay once the player dodged early twice: dodged during the wind-up, before the
/// blow came.
pub const EARLY: f32 = 0.25;

/// Early dodges the animal must see before it adds [`EARLY`].
pub const EARLY_TWICE: u8 = 2;

/// Odds added to a delay while the animal is enraged.
pub const RAGE_DELAY: f32 = 0.15;

/// Most odds a delay can reach.
pub const HOLD_MOST: f32 = 0.6;

/// Delays drawn per second of universe time: two machines starting the same attack within one draw
/// the same delay.
pub const TICKS: f64 = 1.0;

/// Share of its health an animal must lose since it last calmed to grow enraged.
pub const RAGE_HURT: f32 = 0.3;

/// Staggers within [`RAGE_RUN`] seconds of each other that enrage an animal.
pub const RAGE_BREAKS: u8 = 2;

/// Seconds between two staggers past which their run starts over.
pub const RAGE_RUN: f32 = 15.0;

/// Seconds an animal stays enraged, then seconds it stays tired after.
pub const RAGE_TIME: (f32, f32) = (20.0, 10.0);

/// Share of every wait between two attacks while enraged, and while tired.
pub const RAGE_PACE: (f32, f32) = (0.6, 1.4);

/// Share by which a tired animal winds up and recovers slower.
pub const TIRED_SLOW: f32 = 1.25;

/// Metres closer than the animal holding a turn a waiting one must be to take its turn from it.
pub const STEAL: f32 = 1.5;

/// Cosine of the angle off its way within which a waiting animal faces the robot, to take a turn.
pub const AHEAD: f32 = 0.7;

/// Seconds of circling a waiting animal checks the ground ahead for, and least metres.
pub const RING_LOOK: (f32, f32) = (1.0, 1.0);

/// Hip heights the ground may drop under a point of the ring before the point is over a ledge, and
/// least metres.
pub const DROP: (f32, f32) = (1.5, 1.0);

/// How hard the roar of an animal that grows enraged is pushed: the most a cry takes.
pub const ROAR_FORCE: u8 = 3;

/// Share of the height of the top of a body over which a robot within its footprint is on its back.
pub const BACK_RISE: f32 = 0.7;

/// Jumps or rolls of the player in [`READ_WINDOW`] past which a move it clears loses the most.
pub const KNOWN: usize = 3;

/// Most share of its weight a move a jump clears loses against a player who keeps jumping.
pub const JUMPED: f32 = 0.85;

/// Most share of its weight a move a roll clears loses against a player who keeps rolling.
pub const ROLLED: f32 = 0.5;

/// Weight a move gains for striking where the dodges of the move before it lead.
pub const COVERS: f32 = 1.0;

/// Upward speed in metres per second of a robot off the ground taken to be jumping.
pub const JUMP_RISE: f32 = 1.0;

/// Most share of its wind-up an attack that is not delayed still waits at its peak: no two blows of
/// one animal come on the same beat.
pub const BREATH: f32 = 0.25;
