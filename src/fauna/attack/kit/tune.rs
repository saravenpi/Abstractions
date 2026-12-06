//! Tuning of the kit: the data of every move the brain picks by, and the new attacks of the largest
//! animal and their answers. Lengths in metres or body lengths, times in seconds or wind-ups of the
//! body, energies in joules, as each says. The kit is built so no one input beats a whole body: each
//! row names the one answer of its move, and the moves of one body ask for different ones.
//!
//! The timings follow what action games found players read:
//! - A tell under about 0.27 s is a guess, not a read: every wind-up here is at least 0.45 s for the
//!   largest animal and 0.5 s for the others (https://ki.infil.net/reaction.html).
//! - A boss wind-up reads best at 1 to 1.5 s; past about 2 s a player counts instead of reacting, so
//!   only the big attacks reach `BIG_WIND`, and each leaves a rest a player can punish
//!   (https://gamedeveloper.com/design/opinion-boss-design---tips-from-a-combat-designer).
//! - The bigger the payoff, the longer the anticipation and the recovery: a crush rises highest and
//!   rests longest (https://www.slynyrd.com/blog/2018/9/8/pixelblog-9-melee-attacks).
//! - A delay or a feint keeps one tell for one attack, so a player learns it rather than guesses
//!   (https://www.wayline.io/blog/the-art-of-the-fakeout-combat-design).
//! - Each attack asks for its own answer, as each attack of the Valkyries of God of War does
//!   (https://blog.playstation.com/2019/02/01/how-santa-monica-studio-created-god-of-wars-greatest-challenge/).

use super::Answer::{Backstep, BreakSight, GetUnder, Jump, RunOut, Sidestep};
use super::Range::{Close, Far, Mid, Under};
use super::Then::{Fell, Retreat, Stand};
use super::{Answer, Gauge, Range, Then};
use crate::avatar::hurt::tune::FALL_AT;

/// Returns the kit data of a move made from `band` body lengths, striking `under` body lengths under the
/// body, made again after `cooldown` seconds, answered by `answer`, the body doing `then` after it.
const fn gauge(
    (range, band): (Range, (f32, f32)),
    under: f32,
    cooldown: f32,
    (answer, then): (Answer, Then),
) -> Gauge {
    Gauge {
        range,
        band,
        under,
        cooldown,
        answer,
        then,
    }
}

/// The attacks of the largest animal in the order of their numbers on the network: a stomp, a charge,
/// a spit, a roar, a quake, a pounce, a crush, a kick and a rift.
#[rustfmt::skip]
pub const SPECIALS: [Gauge; 9] = [
    gauge((Close, (0.0, 1.35)), 0.5, 4.0, (Jump, Stand)),
    gauge((Mid, (1.5, 6.0)), 0.0, 6.0, (Sidestep, Stand)),
    gauge((Far, (2.0, 4.1)), 0.0, 5.0, (BreakSight, Stand)),
    gauge((Close, (0.0, 1.5)), 1.5, 12.0, (RunOut, Stand)),
    gauge((Close, (0.0, 1.35)), 0.0, 8.0, (GetUnder, Stand)),
    gauge((Mid, (1.0, 4.0)), 0.4, 6.0, (Backstep, Fell)),
    gauge((Under, (0.0, 0.6)), 0.6, 8.0, (RunOut, Stand)),
    gauge((Close, (0.3, 1.0)), 0.0, 3.0, (GetUnder, Stand)),
    gauge((Far, (1.5, 6.0)), 0.0, 7.0, (Sidestep, Stand)),
];

/// The moves of every animal in the order of their numbers on the network: a trample, a sweep, a
/// swipe, a lunge, a bite, a charge, a snap, a rake, a grab, a slam, a rear, a spin, a leap, a toss, a
/// rush and a dive. A sweep and a spin go low and trip, a leap bowls the robot over, and the light
/// blows of the jaws and the claws hit and back off.
#[rustfmt::skip]
pub const MOVES_KIT: [Gauge; 16] = [
    gauge((Mid, (0.5, 4.0)), 0.3, 4.0, (Sidestep, Stand)),
    gauge((Close, (0.3, 1.2)), 0.0, 2.0, (Jump, Fell)),
    gauge((Close, (0.3, 0.9)), 0.0, 1.5, (Backstep, Retreat)),
    gauge((Close, (0.5, 1.4)), 0.0, 2.5, (GetUnder, Retreat)),
    gauge((Close, (0.3, 0.8)), 0.0, 1.2, (Backstep, Retreat)),
    gauge((Mid, (2.0, 6.0)), 0.0, 5.0, (Sidestep, Stand)),
    gauge((Close, (0.3, 0.7)), 0.0, 0.8, (Backstep, Retreat)),
    gauge((Close, (0.3, 0.9)), 0.0, 2.5, (Backstep, Retreat)),
    gauge((Close, (0.3, 0.8)), 0.0, 4.0, (Sidestep, Stand)),
    gauge((Under, (0.0, 1.0)), 0.6, 5.0, (RunOut, Stand)),
    gauge((Close, (0.2, 0.8)), 0.2, 4.0, (Sidestep, Stand)),
    gauge((Close, (0.0, 1.2)), 0.0, 4.0, (Jump, Fell)),
    gauge((Mid, (0.8, 4.0)), 0.0, 3.0, (Backstep, Fell)),
    gauge((Close, (0.3, 0.8)), 0.0, 3.0, (Sidestep, Stand)),
    gauge((Mid, (2.0, 4.0)), 0.0, 3.0, (Sidestep, Stand)),
    gauge((Mid, (0.5, 3.0)), 0.0, 3.0, (RunOut, Stand)),
];

/// Seconds between the two slams of a stomp, in air times of the robot's jump: longer than one jump,
/// so a single jump timed on the first ring lands into the second, and each ring asks its own jump.
pub const ECHO: f32 = 1.3;

/// Height of the second ring of a quake, in apexes of the robot's jump: a wall of dust no jump clears.
/// The robot gets inside it, under the body where it starts, or out of its reach.
pub const QUAKE_WALL: f32 = 1.4;

/// Share of the reach of a stomp a ring runs at, unitless: the second ring of a stomp runs at this
/// times the speed of the first, so the gap between them grows as they go out.
pub const ECHO_PACE: f32 = 0.8;

/// Wind-up and rest of a crush, in wind-ups of the body: it rises on its legs, then sits down hard,
/// and stays down a long while, the opening of the attack.
pub const CRUSH: (f32, f32) = (1.3, 1.6);

/// The gesture of a crush, as shares of the hip height: how far the hips rise in the wind-up, how far
/// they drop as it sits (the belly onto the ground), and how much flatter the torso lands. A tall rise
/// before a heavy fall reads from the first frames: the longer the anticipation, the bigger the payoff
/// a player expects (https://gamedeveloper.com/design/adding-weight-to-your-game-design-part-2-anticipation).
pub const SIT: (f32, f32, f32) = (0.15, 0.9, 0.12);

/// The gesture of a kick: how high the hind legs cock in the wind-up and buck out in the blow, as
/// shares of the leg, the radians the head end drops as they buck, and the share of the hip height
/// the hips sink in the wind-up. Unlike every forward blow, the weight goes forward first.
pub const BUCK: (f32, f32, f32, f32) = (0.3, 0.8, 0.35, 0.15);

/// How high the right forefoot lifts before the second slam of a stomp, as a share of the leg: the
/// second ring is told by its own foot coming down.
pub const ECHO_LIFT: f32 = 0.5;

/// Body lengths of the low ring a crush sends out past the edge of its belly: a jump clears it.
pub const CRUSH_RING: f32 = 0.4;

/// Wind-up and rest of a kick, in wind-ups of the body: a short tell, the animal shifts its weight
/// off the leg that kicks, and a short opening.
pub const KICK: (f32, f32) = (0.7, 0.8);

/// Seconds a kick takes to arrive: a leg thrown out as fast as a swipe.
pub const KICK_STRIKE: f32 = 0.2;

/// Shares of the leg a kick reaches out past the side of the body, and of the hip height it rises to.
pub const KICK_REACH: (f32, f32) = (1.1, 1.2);

/// Cosine of the angle from straight ahead past which a kick strikes: to the sides and behind. In
/// front the head bites.
pub const KICK_CONE: f32 = 0.5;

/// Wind-up and rest of a rift, in wind-ups of the body: it rears and drives its forefeet into the
/// ground, then stands as the line of spikes runs out.
pub const RIFT: (f32, f32) = (1.2, 1.0);

/// Body lengths a rift runs out to along the ground.
pub const RIFT_REACH: f32 = 6.0;

/// Metres per second the head of a rift runs at along the ground.
pub const RIFT_SPEED: f32 = 9.0;

/// Metres either side of its line a spike of a rift strikes: a sidestep of two robot widths clears it.
pub const RIFT_WIDE: f32 = 0.6;

/// Height of the spikes of a rift, in apexes of the robot's jump: no jump clears them.
pub const RIFT_HIGH: f32 = 1.4;

/// Metres between two eruptions of the spike line, each a burst of the ground thrown up.
pub const RIFT_STEP: f32 = 1.2;

/// Share of the energy of the rising ground a spike gives the robot that harms, unitless.
pub const RIFT_HARM: f32 = 0.3;

/// Reach in metres of the cracks and the dust of one burst of a rift, and the mass in kilograms of the
/// rock it throws up, for its thud.
pub const RIFT_ROCK: (f32, f32) = (1.2, 150.0);

/// Seconds the tail of a charging body swings after its run, as it skids round, and the radians of
/// its arc either side of straight behind.
pub const TAIL_SWING: (f32, f32) = (0.35, 2.2);

/// Seconds a puddle of spit stays where a glob landed and burns, as long as its wet mark is drawn.
pub const PUDDLE_LIFE: f32 = 6.0;

/// Radius of a puddle in radii of its glob: the wet mark as it is first laid.
pub const PUDDLE: f32 = 2.5;

/// Joules a puddle harms a robot whose soles stand in it with, each [`PUDDLE_TICK`] seconds.
pub const PUDDLE_BURN: f32 = 8.0;

/// Metres over or under a puddle the soles of a robot may be and still stand in it.
pub const PUDDLE_DEEP: f32 = 0.3;

/// Seconds between two burns of a puddle.
pub const PUDDLE_TICK: f32 = 0.5;

/// Seconds ahead of the robot's drift a volley leads its globs by, as a share of their flight time:
/// the middle glob goes where the robot will be.
pub const VOLLEY_LEAD: f32 = 1.0;

/// How far apart the globs of a volley come down: the share of the lead each glob past the middle
/// adds or takes, unitless, and the metres across the line of the throw between two globs.
pub const VOLLEY_SPREAD: (f32, f32) = (0.5, 1.2);

/// Most globs in one volley.
pub const VOLLEY_MOST: usize = 5;

/// Body lengths a light blow that landed backs its body off by, through its recovery.
pub const RETREAT: f32 = 1.0;

/// Speed in metres per second a blow that fells the robot gives it at least: 5 % past [`FALL_AT`],
/// the speed at which a robot on its feet loses its footing. A trip or a pin lays it down.
pub const FELL: f32 = 1.05 * FALL_AT;

/// Metres over the top of its torso the soles of a robot on the back of a body may be and still be
/// bucked off by its slam or its rear: a robot that jumped higher, or off, is not.
pub const RIDE_CLEAR: f32 = 0.4;
