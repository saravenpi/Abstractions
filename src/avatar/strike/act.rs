//! Acts: what the hands do with the tool, one step at a time, and the key each act poses.

use bevy::prelude::*;

use super::deflect::Deflect;
use super::dir::Dir;
use super::feel::tune::STOW;
use super::held::Held;
use super::hurt::Hurt;
use super::key::{Key, carry, drawn, guard, slung};
use super::moves::{Chain, coiled};
use super::outcome::Outcome;
use super::path::Path;
use super::tune::{
    BRAKE, COAST, COCK, DRAW, GUARD_IN, LEAST_DRAW, OVERSHOOT, RECOVER, WINDUP_FLOOR,
};

/// What the hands are doing. Every time is seconds since the act began.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Act {
    /// Carrying the tool, ready.
    #[default]
    Ready,
    /// Cocking the tool back before a swing.
    Windup(f32),
    /// Swinging through, at the speed of the build.
    Swing(f32),
    /// Coming back to carrying.
    Recover(f32),
    /// Holding a guard up.
    Guard(f32),
    /// Drawing a spear back to throw it.
    Draw(f32),
    /// Shaken by the kickback of a blow: seconds left, and the share of the path where it landed.
    Stun(f32, f32),
    /// Slinging the tool over the back, before the wingsuit opens or the robot boards.
    Stow(f32),
}

/// The strike state of a body, on its root beside [`Held`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Strike {
    /// What the hands do.
    pub act: Act,
    /// The side the strike or the guard is on.
    pub dir: Dir,
    /// True once the swing under way has landed a blow, so it lands one only.
    pub landed: bool,
    /// The grip and the tip of the tool this frame and the one before, in the frame of the body.
    pub blade: [[Vec3; 2]; 2],
    /// The right shoulder this frame and the one before, in the frame of the body: the grip swings
    /// about it.
    pub shoulder: [Vec3; 2],
    /// What the body leaves of the strike: the arms and the torso, hurt or whole.
    pub hurt: Hurt,
    /// True once the swing under way has sounded its whoosh.
    pub sounded: bool,
    /// What the swing under way came to, a miss until it meets something.
    pub result: Outcome,
    /// The point the strike aims at, in the frame of the body: where the crosshair points, within
    /// the reach of the tool. Nothing aims straight ahead at the height of the chest.
    pub aim: Option<Vec3>,
    /// Where the body is in its string of blows.
    pub chain: Chain,
    /// The recent guard presses, which shrink the parry window when they come too fast.
    pub deflect: Deflect,
}

impl Strike {
    /// Returns the side the guard covers while one is up, for the attacks of animals to read.
    pub fn guarding(&self) -> Option<Dir> {
        matches!(self.act, Act::Guard(_)).then_some(self.dir)
    }

    /// Returns true while the guard was raised less than `window` seconds ago, shrunk by guard
    /// presses made too fast: a blow on its side now is parried, not only blocked. See
    /// [`Held::parry`] for the window of a tool.
    pub fn parries(&self, window: f32) -> bool {
        matches!(self.act, Act::Guard(t) if t < window * self.deflect.share())
    }
}

/// What the mouse buttons ask this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ask {
    /// The primary button went down: a swing, or a stab with a spear.
    pub strike: bool,
    /// The right mouse button went down with a spear in hand: its draw starts.
    pub throw: bool,
    /// The right mouse button is held: the draw goes on, and its release throws.
    pub holding: bool,
    /// The secondary button is held.
    pub guard: bool,
    /// The primary button is held: held long enough it winds the blow up heavy.
    pub charge: bool,
    /// The direction the mouse asks.
    pub dir: Dir,
}

/// How long each part of a swing takes, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    /// From carrying to cocked: 2·arc / ω, stretched by torque over the grip budget.
    pub windup: f32,
    /// Through the path at the speed of the build.
    pub swing: f32,
    /// Back to carrying: the arm brakes the tool for as long as it took to speed it up.
    pub recover: f32,
    /// How far past the follow-through the tool carries on, in shares of the path: more for a tool of
    /// more inertia about the hand.
    pub over: f32,
    /// From carrying to the cocked key: the whole wind-up of a light blow, the start of a heavy one,
    /// which coils on from there.
    pub cock: f32,
    /// How far into the recovery a click still chains the next blow of a string.
    pub chain: f32,
}

impl Timing {
    /// Returns the timing of `held` along `path`: a swing turns at the build's spin after a wind-up
    /// of 2·arc / ω, a thrust moves at its thrust speed after cocking back over [`COCK`] times its
    /// length; no wind-up is shorter than [`WINDUP_FLOOR`]. The cocked key ends the wind-up and the
    /// whole recovery chains: the moves of [`super::moves`] narrow both.
    pub fn of(held: &Held, path: &Path) -> Self {
        let (speed, windup) = match path {
            Path::Sweep { .. } => (held.swing.spin, held.swing.windup),
            Path::Line { .. } => {
                let thrust = held.swing.thrust.max(f32::EPSILON);
                (thrust, COCK * path.length() / thrust)
            }
        };
        let recover = RECOVER.max(BRAKE * windup);
        Self {
            windup: windup.max(WINDUP_FLOOR),
            swing: path.length() / speed.max(f32::EPSILON),
            recover,
            over: OVERSHOOT * held.swing.inertia / (held.swing.inertia + COAST),
            cock: windup.max(WINDUP_FLOOR),
            chain: recover,
        }
    }
}

/// Returns the act that follows a ready body asked `ask`: a guard, a draw when the right mouse
/// button goes down on a tool made to be thrown, else a wind-up on a click, a spear stabbing.
fn ready(ask: &Ask, thrown: bool) -> Act {
    match (ask.guard, ask.throw && thrown, ask.strike) {
        (true, _, _) => Act::Guard(0.0),
        (false, true, _) => Act::Draw(0.0),
        (false, false, true) => Act::Windup(0.0),
        _ => Act::Ready,
    }
}

/// Returns `same` of the new time `t + dt`, or `then` once that reaches `length`.
fn timed(t: f32, dt: f32, length: f32, (then, same): (Act, fn(f32) -> Act)) -> Act {
    match t + dt >= length {
        true => then,
        false => same(t + dt),
    }
}

/// Returns the act after `act` has run `dt` more seconds under `ask`, and the share of a full draw
/// when a spear is let go this step. A click while the tool comes back starts the next blow.
pub fn next(act: Act, ask: &Ask, timing: &Timing, thrown: bool, dt: f32) -> (Act, Option<f32>) {
    let act = match act {
        Act::Ready => ready(ask, thrown),
        Act::Windup(t) => timed(t, dt, timing.windup, (Act::Swing(0.0), Act::Windup)),
        Act::Swing(t) => timed(t, dt, timing.swing, (Act::Recover(0.0), Act::Swing)),
        Act::Recover(_) if ask.strike => Act::Windup(0.0),
        Act::Recover(t) => timed(t, dt, timing.recover, (Act::Ready, Act::Recover)),
        Act::Stun(left, _) if left <= dt => Act::Recover(0.0),
        Act::Stun(left, at) => Act::Stun(left - dt, at),
        Act::Guard(t) if ask.guard => Act::Guard(t + dt),
        Act::Guard(_) => Act::Ready,
        Act::Stow(t) => timed(t, dt, STOW, (Act::Ready, Act::Stow)),
        Act::Draw(t) => return draw(t, ask, dt),
    };
    (act, None)
}

/// Returns the act of a spear drawn for `t` seconds under `ask`: cancelled by the guard, thrown on
/// release of the right mouse button when drawn far enough.
fn draw(t: f32, ask: &Ask, dt: f32) -> (Act, Option<f32>) {
    let share = (t / DRAW).min(1.0);
    match (ask.guard, ask.holding) {
        (true, _) => (Act::Ready, None),
        (false, true) => (Act::Draw(t + dt), None),
        (false, false) if share >= LEAST_DRAW => (Act::Recover(0.0), Some(share)),
        (false, false) => (Act::Ready, None),
    }
}

/// Returns the key `act` poses along `path` with `timing`, guarding on the side `dir`.
pub fn key(act: Act, path: &Path, timing: &Timing, dir: Dir) -> Key {
    let share = |t: f32, length: f32| t / length.max(f32::EPSILON);
    match act {
        Act::Ready => carry(),
        Act::Windup(t) => coiled(
            carry().toward(&path.at(0.0), share(t, timing.cock)),
            t,
            timing,
        ),
        Act::Swing(t) => path.led(share(t, timing.swing)),
        Act::Recover(t) => {
            let s = share(t, timing.recover);
            let past = path.at(1.0 + timing.over * (std::f32::consts::PI * s).sin());
            past.toward(&carry(), s)
        }
        Act::Guard(t) => carry().toward(&guard(dir), share(t, GUARD_IN)),
        Act::Draw(t) => carry().toward(&drawn(), share(t, DRAW)),
        Act::Stun(_, at) => path.at(at),
        Act::Stow(t) => carry().toward(&slung(), share(t, STOW)),
    }
}
