//! The body in the wind-up: before an attack the whole body prepares, not only the part that makes
//! it, and after it the body is off balance.
//!
//! The hips drop by a share of the hip height that grows with the commitment of the attack, the weight
//! moves back, a trample or a downward swipe rears, a charge or a lunge ducks its head end, a tail
//! sweep turns the flank. The blow throws the weight forward and the recovery shows it off balance
//! for as long as the animal is open, then everything is back at ease. The part that strikes turns on
//! its joints: the neck bends back and throws the head out, a forefoot lifts and strikes, the tail
//! cocks and sweeps. Each move is drawn by the curves of [`crate::fauna::motion::curve`]: a counter-move
//! first, a tremble while held, a strike that speeds into contact and swings past it, and a settle;
//! the moves that are more than their kind have their own gesture (see [`super::brace_moves`]).

use bevy::math::{Vec3, Vec3Swizzles};

use super::brace_moves::gesture;
use super::kinds::Kind;
use super::timing::Attacking;
use super::tune::{
    COMMIT, CROUCH, DRAW_BACK, DUCK, FLANK, FLICK, HEAD_DOWN, LASH, OFF_BALANCE, PAW, REAR, STAMP,
    WEIGHT,
};
use crate::fauna::beast::Beast;
use crate::fauna::motion::brace::Brace;
use crate::fauna::motion::curve::{Spans, ease, spring, swing};
use crate::fauna::motion::frame::Kind as Chain;
use crate::fauna::motion::tune::THROW_DIP;
use crate::player::BODY_LENGTH;

/// Returns how loaded the body is and how far its weight is thrown, each 0 to 1, `t` seconds into a
/// beat of `wind` seconds of wind-up, `blow` of blow and `recover` of recovery: loaded builds in the
/// wind-up and is released in the blow, thrown is the blow and then dies away over the recovery.
pub fn spans(t: f32, (wind, blow, recover): (f32, f32, f32)) -> (f32, f32) {
    let wind = wind.max(f32::EPSILON);
    let recover = recover.max(f32::EPSILON);
    if t < wind {
        (ease(t / wind), 0.0)
    } else if t < wind + blow {
        let r = ease((t - wind) / blow.max(f32::EPSILON));
        (1.0 - r, r)
    } else {
        (0.0, 1.0 - ease((t - wind - blow) / recover))
    }
}

/// Returns the brace of an animal of body length `length` metres making `attack`: the gesture of its
/// move (see [`gesture`]) on the curves of its spans, held at the peak for its hold, thrown short for
/// a feint, its follow-through on the spring of a body of its size. The wind-up of a second blow draws
/// the striking part back from where the first left it, so the pose never jumps.
pub fn moved(attack: &Attacking, length: f32) -> Brace {
    let spans = Spans {
        wind: attack.wind,
        hold: attack.hold,
        active: attack.active,
        recover: attack.recover,
        feint: attack.feint,
    };
    let mut now = swing(attack.t, spans, spring(length));
    let kept = attack.carry * (1.0 - attack.t / attack.wind.max(f32::EPSILON)).max(0.0);
    now.thrown = now.thrown.max(kept);
    gesture(attack.mv, now, length)
}

/// Returns the brace of a body `length` metres long in an attack of `kind`, `load` wound up and
/// `thrown` out, each 0 to 1: the hips drop by [`CROUCH`] of the hip height times the commitment, the
/// weight moves back by [`WEIGHT`] body lengths times it, the body rears, ducks or turns its flank as
/// the attack asks, and the same amounts run the other way as the weight is thrown.
pub fn shaped(kind: Kind, (load, thrown): (f32, f32), length: f32) -> Brace {
    let commit = COMMIT[kind as usize];
    let (rear, duck, turn) = match kind {
        Kind::Trample => (REAR[0], 0.0, 0.0),
        Kind::Swipe => (REAR[1], 0.0, 0.0),
        Kind::Charge => (0.0, DUCK[0], 0.0),
        Kind::Lunge => (0.0, DUCK[1], 0.0),
        Kind::Sweep => (0.0, 0.0, FLANK),
        Kind::Bite => (0.0, 0.0, 0.0),
    };
    Brace {
        drop: CROUCH * commit * load,
        shift: WEIGHT * length * commit * (load - thrown),
        pitch: (rear - duck) * commit * load - OFF_BALANCE * commit * thrown,
        yaw: turn * (load - thrown),
        ..striker(kind, (load, thrown))
    }
}

/// Returns the brace of a body whose tail balances an attack `load` wound up and `thrown` out: the
/// tail lifts with the wind-up and whips down past rest with the blow.
fn balanced(load: f32, thrown: f32) -> Brace {
    Brace {
        flick: FLICK.0 * (load - (1.0 + FLICK.1) * thrown),
        ..Brace::default()
    }
}

/// Returns the brace of the part that makes an attack of `kind`, `load` wound up and `thrown` out,
/// each 0 to 1, the body itself at ease: a bite or a lunge draws the neck back and opens the jaw, then
/// throws the head out along the neck's reach; a charge drops the head and drives the horns ahead; a
/// swipe lifts a forefoot and strikes ahead with it; a trample lifts the forefeet and stamps them
/// down; a tail sweep cocks the tail and sweeps it through. In every other attack the tail lifts
/// with the wind-up and whips down as the blow is thrown, and swings to the side away from a
/// swiping paw. Joints turn, lengths stay.
fn striker(kind: Kind, (load, thrown): (f32, f32)) -> Brace {
    let at_ease = balanced(load, thrown);
    match kind {
        Kind::Bite | Kind::Lunge => Brace {
            neck: DRAW_BACK * load,
            reach: thrown,
            gape: load,
            ..at_ease
        },
        Kind::Charge => Brace {
            neck: -HEAD_DOWN * load.max(thrown),
            reach: thrown,
            ..at_ease
        },
        Kind::Swipe => Brace {
            lift: PAW[0] * (load + 0.5 * thrown).min(1.0),
            claw: PAW[1] * thrown,
            lash: -0.5 * LASH * (load - thrown),
            ..at_ease
        },
        Kind::Trample => Brace {
            lift: STAMP[0] * load,
            claw: STAMP[1] * thrown,
            ..at_ease
        },
        Kind::Sweep => Brace {
            lash: LASH * (load - thrown),
            ..Brace::default()
        },
    }
}

/// Returns the dip that throws the head of `beast` at a robot whose middle is at `foe` in its frame:
/// the slope from the root of its neck down to the nearest height of the robot, less the dip a head
/// thrown at nothing has. It is 0 for a body with no neck.
pub(super) fn dip(beast: &Beast, foe: Vec3) -> f32 {
    let neck = beast.motion.strands.iter().find(|s| s.kind == Chain::Neck);
    let Some(&root) = neck.and_then(|s| s.points.first()) else {
        return 0.0;
    };
    let half = 0.5 * BODY_LENGTH;
    let level = root.y.clamp(foe.y - half, foe.y + half);
    let ahead = (foe - root).xz().length().max(0.1);
    ((root.y - level) / ahead).clamp(-1.0, 2.0) - THROW_DIP
}

/// Sets the brace of `beast`, `length` metres long, for its `attack` on a robot whose middle is at
/// `foe` in its frame, or at ease when it makes none.
pub fn hold(beast: &mut Beast, attack: Option<&Attacking>, (length, foe): (f32, Vec3)) {
    let held = attack.map_or(Brace::default(), |a| Brace {
        dip: dip(beast, foe),
        ..moved(a, length)
    });
    if beast.motion.brace != held {
        beast.motion.brace = held;
    }
}
