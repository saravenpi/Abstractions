//! Tuning constants of a fight: hit-stop, weights, sweeps, poise and the defence of the robot.
//! Times are seconds, energies joules, lengths metres.

/// Energy of a blow from which it lands [`super::Weight::Heavy`], then [`super::Weight::Crushing`],
/// in joules: a thrust of the arm carries 60 J, a full swing 100 to 300 J, a charge 450 to 1500 J.
pub const WEIGHT_JOULES: [f32; 2] = [100.0, 600.0];

/// Hit-stop of a blow in frames at 60 frames per second: a base, frames per square root of joule,
/// and the most. A 50 J nip pauses 4 frames, a 200 J swing 6.5, an 800 J slam 11 and anything
/// past 1000 J 12. Smash freezes both fighters for 0.65 frames per percent of damage plus 6, to
/// 30 (https://www.ssbwiki.com/Hitlag).
pub const STOP_FRAMES: [f32; 3] = [2.0, 0.32, 12.0];

/// Share of its hit-stop a blow a guard took pauses, unitless.
pub const GUARD_STOP: f32 = 0.5;

/// Share of its hit-stop a round from a gun pauses, unitless: Sakurai gives projectiles less, so a
/// burst of fire does not stutter.
pub const SHOT_STOP: f32 = 0.5;

/// Most a blade turns about its grip in one step of its sweep, in radians: a chord of the arc at
/// this turn strays 0.5 % of the radius from the arc.
pub const SWEEP_TURN: f32 = 0.2;

/// Most the head of a blade travels in one step of its sweep, in metres.
pub const SWEEP_TRAVEL: f32 = 0.1;

/// Most steps a sweep between two frames is cut into.
pub const SWEEP_STEPS: u32 = 24;

/// Shares along the blade from the grip whose paths a sweep follows, the head first.
pub const SWEEP_SAMPLES: [f32; 5] = [1.0, 0.75, 0.5, 0.25, 0.0];

/// Poise of an animal per square root of its mass, in joules per kg^0.5: 190 J for 60 kg, about two
/// full swings, and 1100 J for a body of two tonnes.
pub const POISE: f32 = 25.0;

/// Seconds without a blow after which poise is whole again: Elden Ring refills the poise of its
/// enemies after 6 to 15 seconds by their size.
pub const POISE_REST: f32 = 6.0;

/// Stamina of the robot when rested, in points.
pub const STAMINA: f32 = 100.0;

/// Stamina a dodge costs, in points.
pub const DODGE_COST: f32 = 25.0;

/// Stamina a swing costs, in points: a base and a share per kilogram of the tool.
pub const SWING_COST: [f32; 2] = [8.0, 6.0];

/// Stamina a full draw of the bow costs, in points, paid by the share of the draw as the arrow
/// leaves.
pub const DRAW_COST: f32 = 10.0;

/// Stamina a blocked blow costs per joule that the guard takes, in points.
pub const GUARD_COST: f32 = 0.06;

/// Seconds after spending stamina before it comes back.
pub const STAMINA_REST: f32 = 0.8;

/// Stamina that comes back each second once it does, in points.
pub const STAMINA_REGEN: f32 = 40.0;

/// Share of its pace stamina comes back at while a guard is up, unitless: the Souls games slow it
/// behind a raised shield.
pub const GUARD_REGEN: f32 = 0.5;

/// Share of its stamina the robot needs back before it stops being winded, unitless.
pub const WINDED_UNTIL: f32 = 0.3;

/// Share of its walking speed a winded robot keeps, unitless.
pub const WINDED_PACE: f32 = 0.6;

/// Cosine between the way a blow came from and the facing of the robot above which a raised guard
/// meets it, unitless: the front 150 degrees.
pub const GUARD_FRONT: f32 = 0.26;

/// Seconds the dash of a dodge drives the body, from the push to the hand-over to the walk. The
/// pose rises after it, so the player moves again before the body is fully up, as a game returns
/// control before the follow-through ends
/// (https://www.gamedeveloper.com/production/the-12-principles-of-animation-in-video-games).
pub const DODGE_TIME: f32 = 0.6;

/// Metres the dash of a dodge covers on flat ground: two and a half times the height of the robot,
/// far enough to leave the reach of a swing.
pub const DODGE_REACH: f32 = 4.5;

/// Speed the dash of a dodge hands over at, in metres per second: under the walk of 5 m/s, so a
/// held key runs on from it and none brakes to a stop in a fifth of a metre.
pub const DODGE_EXIT: f32 = 3.0;

/// Seconds into a dodge during which no blow touches the robot, start and end: 12 frames at 30
/// frames per second, against 13 to 14 for a roll of Elden Ring at light and medium load
/// (https://eldenring.wiki.gg/wiki/Invincibility_Frames).
pub const DODGE_IFRAMES: [f32; 2] = [0.0, 0.4];

/// Seconds after the dash before another dodge may start: 8 frames at 30 frames per second, the
/// recovery of a light roll of Elden Ring (https://eldenring.wiki.gg/wiki/Equip_Load). With the
/// stamina each dodge costs, it keeps a dodge from being spammed.
pub const DODGE_RECOVERY: f32 = 0.27;

/// Share of its full health a poisoned animal loses each second, unitless: 14 seconds of poison
/// take 21 percent. Monster Hunter World poison takes 80 to 130 points over 18 to 25 seconds from
/// a monster of a few thousand (https://monsterhunterworld.wiki.fextralife.com/Poison).
pub const POISON_DRAIN: f32 = 0.015;

/// Share of its full health a burning animal loses each second, unitless: 6 seconds of fire take
/// 21 percent, as fast as poison is slow.
pub const BURN_DRAIN: f32 = 0.035;

/// Mass up to which poison and fire drain their whole share of health each second, in kilograms;
/// a larger body loses less, by the fourth root of its mass: a body of two tonnes 42 percent of it.
pub const AIL_KG: f32 = 60.0;

/// Share of its top speed a sleeping animal keeps, unitless.
pub const SLEEP_PACE: f32 = 0.45;

/// Share of its top speed a poisoned animal keeps, unitless.
pub const POISON_PACE: f32 = 0.85;
