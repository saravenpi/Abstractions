//! The start of a move by an animal that holds a turn: the brain picks it among the moves the body
//! has, the place fits and the ground has room for, draws whether it holds or feints, and stretches
//! it when the animal is tired. Its voice tells when it grows enraged.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::super::super::area::Ground;
use super::super::super::foe::shape;
use super::super::super::span::Drawn;
use super::super::super::timing::Attacking;
use super::super::super::tune::RUN_SLACK;
use super::super::moves::Move;
use super::super::tune::{Dial, ROLL};
use super::Brain;
use super::pick::{Situation, pick};
use super::read::Read;
use super::tune::{ROAR_FORCE, TIRED_SLOW};
use super::vary::{breath, odds, vary};
use crate::audio::spatial::tune::CALL;
use crate::audio::{AudioCue, Call, Origin, Sound};
use crate::fauna::beast::Beast;
use crate::fauna::signs::tune::HALF_LEVEL;
use crate::life::signs::calls::{Cry, voice};
use crate::life::{Rung, Species};
use crate::space::Anchor;

/// What a move starts from: the planet, the "Combat" setting, the clock and what the animals saw of
/// the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start {
    /// Gravity of the planet in metres per second squared.
    pub gravity: f32,
    /// Share every wind-up takes.
    pub grit: f32,
    /// Universe time in seconds.
    pub now: f64,
    /// What the level asks of the minds of the animals.
    pub dial: Dial,
    /// What the animals saw of the player.
    pub read: Read,
}

/// Returns the move `beast` of `species` with `brain` makes at the robot at `foe` in its frame on
/// `ground` under `gravity`: among those its body has, its place fits and the ground has room for,
/// the one its clock rolls by their weights.
fn choose(
    (beast, brain): (&Beast, &Brain),
    species: &Species,
    (foe, ground): (Vec3, &Ground),
    (read, gravity): (Read, f32),
) -> Option<Move> {
    let (gap, facing) = shape(beast, foe);
    let drawn = Drawn::of(beast, species);
    let (broken, root) = (beast.wits.broken, beast.motion.root.at);
    let placed = |m: &Move| m.can(species, broken) && m.fits(&drawn, (gap, facing), gravity);
    let fits = |m: &Move| placed(m) && m.room(ground, &drawn, (root, gap), gravity);
    let situation = Situation {
        cos: facing.dot(gap.normalize_or_zero()),
        behind: brain.behind,
        read,
    };
    let roll = (beast.motion.time * ROLL + beast.motion.beat.seed).fract();
    pick(
        Move::CODES.into_iter().filter(fits),
        &situation,
        &brain.last,
        roll,
    )
}

/// Returns `mv` begun by `beast` of `species` with `brain` at the robot at `foe` in its frame: held at
/// its peak or a feint as drawn for it, else a short breath at its peak, slower when it is tired,
/// and a run long enough to cover the distance at its top speed, [`RUN_SLACK`] times over, so one
/// opened from far off reaches the robot.
fn begin(
    mv: Move,
    (beast, brain): (&Beast, &mut Brain),
    species: &Species,
    (foe, start): (Vec3, &Start),
) -> Attacking {
    let maker = (species.body.length, species.boss);
    let slow = if brain.rage.tired() { TIRED_SLOW } else { 1.0 };
    let world = (start.gravity, start.grit * slow);
    let wind = Attacking::of(mv, maker, world).wind;
    let chance = odds(&start.dial, (brain.early, brain.rage.angry()), brain.held);
    let key = beast.lead.key();
    let (delay, feint) = vary(key, start.now, (chance, start.dial.feint), wind);
    let hold = if delay > 0.0 {
        delay
    } else {
        breath(key, start.now, wind)
    };
    let mut begun = Attacking::varied(mv, maker, world, (hold, feint));
    begun.recover *= slow;
    if mv.dashes() && !feint {
        let gap = (foe - beast.motion.root.at).xz().length();
        let run = RUN_SLACK * gap / species.history.speed.max(0.1);
        begun.active = begun.active.max(run);
    }
    brain.used(mv, delay > 0.0);
    begun
}

/// Starts the move the brain of the animal `entity` picks at the robot at `foe` in its frame on
/// `ground`, if any fits; with none, the animal turns to face the robot.
pub fn open(
    commands: &mut Commands,
    (entity, beast, brain): (Entity, &Beast, &mut Brain),
    species: &Species,
    (foe, ground): (Vec3, &Ground),
    start: &Start,
) {
    let read = (start.read, start.gravity);
    let Some(mv) = choose((beast, brain), species, (foe, ground), read) else {
        return;
    };
    let begun = begin(mv, (beast, brain), species, (foe, start));
    commands.entity(entity).insert(begun);
}

/// Sends the roar of `beast` of `species`, in the voice life at `rung` gives it, from where it stands:
/// the threat at its hardest, as it grows enraged.
pub fn roar(
    calls: &mut MessageWriter<Sound>,
    anchor: &Anchor,
    beast: &Beast,
    (species, rung): (&Species, Rung),
) {
    let head = beast.motion.root.at + Vec3::Y * species.body.height;
    let call = Call {
        voice: voice(species, rung),
        cry: Cry::Threat,
        one: (beast.index % 256) as u8,
        mass: species.history.mass,
        force: ROAR_FORCE,
    };
    let reach = CALL * HALF_LEVEL * species.history.mass.max(1e-3).cbrt();
    calls.write(Sound {
        cue: AudioCue::Call(call),
        from: Origin::At(anchor.to_render(beast.spot.planet(head)), reach),
    });
}
