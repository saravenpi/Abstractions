//! The pick of a move. Each move the body has and the place fits is weighed: by where the robot
//! stands (in front, on a flank, behind) against where the move strikes, by how long the robot has
//! stood behind, by what the player does (rolling or jumping a lot, winding up a heavy blow, out of
//! stamina, with the dodges each move is cleared by read off its shape, `super::shape`),
//! and by how often the animal made it lately. Then a roll picks one by its weight, so the animal
//! stays hard to read. A robot behind a body that has nothing to strike there gets no move: the
//! animal turns to face it.

use super::read::Read;
use super::score::dodge;
use super::shape::of;
use super::tune::{
    BEHIND, COVER, DODGY, FLANK_TAIL, FRONT, PRESS, PUNISH, PUNISH_AFTER, QUICK, RECENT, VARIETY,
    WIDE,
};
use super::{Class, Cover, class, cover};
use crate::fauna::attack::fight::moves::Move;

/// Where the robot is and what the player does, as an animal picking its move sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Situation {
    /// Cosine of the angle between the way the animal faces and the way to the robot.
    pub cos: f32,
    /// Seconds the robot has stood behind the animal.
    pub behind: f32,
    /// What the animals have seen the player do.
    pub read: Read,
}

/// Returns the weight of a move striking at `cover` on a robot at cosine `cos`, `behind` seconds
/// behind: every move in front, a move that covers the place it stands elsewhere, more once the
/// robot lingered behind, and none for a move that cannot reach it.
fn placed(cover: Cover, (cos, behind): (f32, f32)) -> f32 {
    let punish = if behind >= PUNISH_AFTER { PUNISH } else { 1.0 };
    match cover {
        Cover::Front if cos > FRONT => 1.0,
        Cover::Around if cos > FRONT => 1.0,
        Cover::Front => 0.0,
        Cover::Behind if cos > FRONT => 0.0,
        Cover::Behind if cos > BEHIND => FLANK_TAIL,
        Cover::Behind | Cover::Around => COVER * punish,
    }
}

/// Returns the weight a move of `class` covering `cover` takes from what `read` saw of the player.
fn answer(class: Class, cover: Cover, read: &Read) -> f32 {
    let wide = cover == Cover::Around || class == Class::Run;
    let rolls = if read.dodged() >= DODGY && wide {
        WIDE
    } else {
        1.0
    };
    let quick = if read.heavy && class == Class::Light {
        QUICK
    } else {
        1.0
    };
    let press = if read.tired && class != Class::Light {
        PRESS
    } else {
        1.0
    };
    rolls * quick * press
}

/// Returns the weight of `mv` in `situation` for an animal whose last moves were `last`.
pub fn weight(mv: Move, situation: &Situation, last: &[Option<Move>; RECENT]) -> f32 {
    let (class, cover) = (class(mv), cover(mv));
    let place = placed(cover, (situation.cos, situation.behind));
    let used = last.iter().filter(|m| **m == Some(mv)).count();
    let read = &situation.read;
    let cleared = dodge(&of(mv), (read.jumped(), read.dodged()));
    place * answer(class, cover, read) * cleared * VARIETY.powi(used as i32)
}

/// Returns the move among `moves` that `roll`, from 0 to 1, falls on when each takes its weight in
/// `situation`, or nothing when none can reach the robot.
pub fn pick(
    moves: impl Iterator<Item = Move> + Clone,
    situation: &Situation,
    last: &[Option<Move>; RECENT],
    roll: f32,
) -> Option<Move> {
    let total: f32 = moves.clone().map(|m| weight(m, situation, last)).sum();
    if total <= 0.0 {
        return None;
    }
    let mut left = roll.clamp(0.0, 1.0) * total;
    let mut weighed = moves.filter(|m| weight(*m, situation, last) > 0.0);
    let mut chosen = weighed.next();
    for mv in weighed {
        left -= chosen.map_or(0.0, |c| weight(c, situation, last));
        if left < 0.0 {
            break;
        }
        chosen = Some(mv);
    }
    chosen
}
