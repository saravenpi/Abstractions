//! The gesture of each move, laid on the brace of its kind. A slam rears on the hind legs and falls
//! flat, the torso squashing; a rear stands up and brings the forefeet down one after the other; a
//! spin turns the whole body once about its hips, the tail trailing and whipping past; a leap crouches,
//! arcs with its feet tucked and lands on bending legs; a toss drops the head and flings it up; a rush
//! runs low; a dive folds the wings and pitches down. Every other move is its kind. The amounts are in
//! [`crate::fauna::motion::curve::tune`].

use std::f32::consts::{PI, TAU};

use super::brace::shaped;
use super::fight::moves::Move;
use super::kinds::Kind;
use super::tune::{DRAW_BACK, DUCK, HEAD_DOWN, LASH, OFF_BALANCE, STAMP};
use crate::fauna::motion::brace::Brace;
use crate::fauna::motion::curve::tune::{
    DIVE, LEAP, OVERSHOOT, REAR_UP, RUSH_LOW, SLAM, SPIN, TOSS,
};
use crate::fauna::motion::curve::{Swing, ease};

/// Returns the brace of a body `length` metres long making `mv` at `swing`: the gesture of the move
/// over the brace of its kind, every amount kept within its range.
pub fn gesture(mv: Move, swing: Swing, length: f32) -> Brace {
    let plain = |kind: Kind| shaped(kind, (swing.load, swing.thrown), length);
    match mv {
        Move::Slam => slam(swing, plain(Kind::Trample)),
        Move::Rear => rear(swing, plain(Kind::Trample)),
        Move::Spin => spin(swing, plain(Kind::Sweep)),
        Move::Leap => leap(swing, plain(Kind::Bite)),
        Move::Toss => toss(swing, plain(Kind::Charge)),
        Move::Rush => rush(swing, plain(Kind::Bite)),
        Move::Dive => dive(swing, plain(Kind::Bite)),
        _ => plain(mv.kind()),
    }
    .sane()
}

/// Returns a slam at `s` over the trample `base`: it rears on its hind legs with its forefeet up as
/// it loads, then falls flat by [`SLAM`], pitched forward off balance, its torso squashing, its feet
/// landing where they stood.
fn slam(s: Swing, base: Brace) -> Brace {
    let (rear, fall, squash) = SLAM;
    Brace {
        pitch: rear * s.load - OFF_BALANCE * s.thrown,
        pivot: 1.0,
        drop: base.drop + fall * s.thrown,
        lift: STAMP[0] * s.load,
        claw: 0.0,
        squash: squash * s.thrown,
        neck: DRAW_BACK * s.load,
        ..base
    }
}

/// Returns a rear at `s` over the trample `base`: it stands up on its hind legs by [`REAR_UP`] with
/// both forefeet high, and through the strike brings the left forefoot down, then the right, each on
/// the ground where it stood, the body falling forward as they land.
fn rear(s: Swing, base: Brace) -> Brace {
    let (up, lift) = REAR_UP;
    let (only, high, late) = match s.k {
        k if k <= 0.0 => (0, lift * s.load, 0.0),
        k if k < 0.5 => (-1, lift * (1.0 - 2.0 * k), lift),
        k => (1, lift * (2.0 - 2.0 * k).max(0.0), 0.0),
    };
    Brace {
        pitch: up * s.load - OFF_BALANCE * s.thrown,
        pivot: 1.0,
        only,
        lift: high,
        late,
        claw: 0.0,
        neck: DRAW_BACK * s.load,
        gape: s.load,
        ..base
    }
}

/// Returns a spin at `s` over the sweep `base`: it turns a little the other way as it crouches, then
/// once about its hips, leaning in, its feet stepping after it and its tail trailing on its spring,
/// carried a share of [`SPIN`] past the full turn and back.
fn spin(s: Swing, base: Brace) -> Brace {
    let (cock, low, lean, past) = SPIN;
    let turn = match s.k {
        k if k <= 0.0 => -cock * s.load,
        k if k < 1.0 => -cock + (TAU + cock) * ease(k),
        _ => TAU * (1.0 + past * s.over / OVERSHOOT),
    };
    Brace {
        turn,
        yaw: 0.0,
        roll: lean * (PI * s.k).sin(),
        drop: low * s.load.max(s.thrown),
        lash: LASH * s.load,
        ..base
    }
}

/// Returns a leap at `s` over the bite `base`: it crouches by [`LEAP`], springs up on an arc with its
/// feet tucked, nose up then down, its jaws thrown out, and lands on legs that bend under the load
/// and spring back.
fn leap(s: Swing, base: Brace) -> Brace {
    let (crouch, arc, tuck, land, nose) = LEAP;
    let air = (PI * s.k).sin();
    let feet = (arc + tuck) * air;
    Brace {
        drop: crouch * s.load.max(0.0) + land * s.thrown,
        rise: arc * air,
        lift: feet,
        hind: feet,
        pitch: nose * (TAU * s.k).sin() - 0.5 * OFF_BALANCE * s.thrown,
        ..base
    }
}

/// Returns a toss at `s` over the charge `base`: the head drops with the horns forward as it loads,
/// then is flung up about the root of the neck by [`TOSS`], the forequarters lifting with it.
fn toss(s: Swing, base: Brace) -> Brace {
    let (up, rear) = TOSS;
    Brace {
        neck: -HEAD_DOWN * s.load + up * s.thrown,
        pitch: base.pitch + rear * s.thrown,
        reach: 0.5 * s.thrown,
        ..base
    }
}

/// Returns a rush at `s` over the bite `base`: the body runs low by [`RUSH_LOW`], head end down,
/// through the whole strike.
fn rush(s: Swing, base: Brace) -> Brace {
    let low = s.load.max(s.thrown).max(0.0);
    Brace {
        drop: RUSH_LOW * low,
        pitch: base.pitch - DUCK[0] * low,
        ..base
    }
}

/// Returns a dive at `s` over the bite `base`: the wings fold back as it loads and stay folded through
/// the strike, the body pitched nose down by [`DIVE`], and spread again as it pulls out.
fn dive(s: Swing, base: Brace) -> Brace {
    let folded = match s.k {
        k if k <= 0.0 => s.load,
        k if k < 1.0 => 1.0,
        _ => s.thrown,
    };
    Brace {
        fold: folded,
        pitch: base.pitch - DIVE.0 * folded,
        gape: folded,
        ..base
    }
}
