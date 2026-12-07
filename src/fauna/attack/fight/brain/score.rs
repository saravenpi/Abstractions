//! The score of a move by what it covers (see `super::shape`). A move scores nothing when it strikes
//! no zone the robot is in, or when it was made twice running. Otherwise it scores its weight, less
//! for each time it was made lately, less when the player keeps answering it (a player who jumps every
//! time sees fewer of the moves a jump clears), and more when it covers the dodge that answers the
//! move before it: a ring that a jump clears, then a spit at where the robot lands.

use super::super::combo::Step;
use super::read::Read;
use super::shape::Shape;
use super::tune::{COVERS, JUMPED, KNOWN, RECENT, ROLLED, VARIETY};
use super::zone::Zone;

/// What a pick of a move remembers and reads of the fight.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Memory {
    /// The last steps made, the latest first.
    pub recent: [Option<Step>; RECENT],
    /// Jumps of the player lately.
    pub jumps: usize,
    /// Rolls of the player lately.
    pub rolls: usize,
}

impl Memory {
    /// Returns the memory of `recent` steps against a player of whom `read` saw so much.
    pub fn of(recent: [Option<Step>; RECENT], read: &Read) -> Self {
        Self {
            recent,
            jumps: read.jumped(),
            rolls: read.dodged(),
        }
    }
}

/// Returns the share of its weight a move of `shape` keeps against a player who jumped `jumps` and
/// rolled `rolls` times lately: a move a jump clears loses up to [`JUMPED`] of it once the player
/// jumped [`KNOWN`] times, and one a roll clears up to [`ROLLED`].
pub fn dodge(shape: &Shape, (jumps, rolls): (usize, usize)) -> f32 {
    let seen = |n: usize| n.min(KNOWN) as f32 / KNOWN as f32;
    (1.0 - JUMPED * seen(jumps) * shape.jump) * (1.0 - ROLLED * seen(rolls) * shape.roll)
}

/// Returns true when `step` was the last two steps of `recent`: a third would be one too many.
pub fn twice(step: Step, recent: &[Option<Step>; RECENT]) -> bool {
    recent.len() >= 2 && recent[0] == Some(step) && recent[1] == Some(step)
}

/// Returns the share a move of `next` gains after one of `last`: [`COVERS`] times how much it
/// strikes where the dodges that clear `last` lead.
fn follow(last: &Shape, next: &Shape) -> f32 {
    let jump = last.jump * (1.0 - next.jump);
    let roll = last.roll * (1.0 - next.roll);
    1.0 + COVERS * 0.5 * (jump + roll)
}

/// Returns the score of `step` on a robot in `zone`, with `memory`.
pub fn score(step: Step, zone: Zone, memory: &Memory) -> f32 {
    let shape = step.shape();
    if !shape.covers(zone) || twice(step, &memory.recent) {
        return 0.0;
    }
    let used = memory.recent.iter().filter(|s| **s == Some(step)).count();
    let after = memory.recent[0].map_or(1.0, |last| follow(&last.shape(), &shape));
    let answered = dodge(&shape, (memory.jumps, memory.rolls));
    shape.weight * VARIETY.powi(used as i32) * answered * after
}

/// Returns the step among `steps` that `roll`, from 0 to 1, falls on when each takes its score on a
/// robot in `zone` with `memory`, or nothing when none scores.
pub fn choose(
    steps: impl Iterator<Item = Step> + Clone,
    zone: Zone,
    memory: &Memory,
    roll: f32,
) -> Option<Step> {
    let scored = steps
        .map(|s| (s, score(s, zone, memory)))
        .filter(|(_, w)| *w > 0.0);
    let total: f32 = scored.clone().map(|(_, w)| w).sum();
    let mut left = roll.clamp(0.0, 1.0) * total;
    let found = scored.clone().find(|(_, w)| {
        left -= w;
        left < 0.0
    });
    found.or_else(|| scored.last()).map(|(s, _)| s)
}
