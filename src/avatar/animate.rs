//! The animation system: advances the clock and the blend, then writes every segment's transform.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::blend::{Weights, asked, blended};
use super::clock::Clock;
use super::hurt::Reel;
use super::hurt::limp::{limp, on_feet};
use super::neck::Neck;
use super::own::Own;
use super::pose::Pose;
use super::react::React;
use super::rig::{SEGS, Seg, globals, locals};
use super::strike::Layer;
use super::touch::tune::RISE_SECONDS;
use super::{AvatarPose, Mode};
use crate::condition::{Condition, Wounded};
use crate::player::wrap;

/// Longest simulated frame in seconds, to survive hitches.
const MAX_DT: f32 = 0.1;

/// Fastest the flight path pitch, the bank and the load the poses read may change, per second:
/// faster than any flight turns them, so only the step at a touch-down is spread out.
const TRIM_RATE: f32 = 8.0;

/// Seconds a full crouch or stand takes to ease in, so a step on a remote body never snaps.
const CROUCH_SECONDS: f32 = 0.15;

/// The animation state of the body.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Anim {
    /// How much of each mode is in the pose.
    pub weights: Weights,
    /// Everything that moves forward with time.
    pub clock: Clock,
    /// The pose applied last.
    pub pose: Pose,
    /// Pitch of the flight path the winged poses lie along: the one asked, on the turn the body
    /// has reached, so that a loop is followed all the way round.
    pub path: f32,
    /// Where the head looks, inside the reach of the neck.
    pub neck: Neck,
    /// The state posed last, for what reads the body after it is posed.
    pub input: AvatarPose,
    /// The bank and the felt load the poses read: the real ones, followed at a bounded rate,
    /// because the gear drops both in one step when the body touches down. The bank goes the
    /// short way round, so a body rolling on round is followed through the half turn.
    pub trim: Vec2,
    /// How prone the poses lay the body (`x`) and how far they spread the wings (`y`): the
    /// gear's at once in the air, followed down at the rate of getting up anywhere else, because
    /// the gear stands the body up and folds the wings in a few frames as it touches down while
    /// the flight poses still blend out.
    pub lie: Vec2,
}

/// Returns whether the winged modes hold none of the weight of a blend, and whether they hold all of it.
fn winged(weights: &Weights) -> (bool, bool) {
    let held = |winged: bool| {
        let of = Mode::ALL.into_iter().zip(weights.0);
        of.filter(|(mode, _)| mode.winged() == winged)
            .any(|(_, weight)| weight > 0.0)
    };
    (!held(true), !held(false))
}

/// Returns the flight path pitch to pose with, from the one `held` and the one `asked`, which
/// comes wrapped to half a turn around zero.
///
/// The body follows the asked pitch the short way round, so it never jumps when the asked
/// pitch wraps at the top of a loop. Whole turns are dropped only where that shows nothing:
/// with no winged pose in the blend (`none`), and on the frame the body leaves a blend made of
/// winged poses alone (`leaving`), so that it rights itself the short way and ends upright.
pub fn followed(held: f32, asked: f32, (none, leaving): (bool, bool)) -> f32 {
    let held = if leaving { wrap(held) } else { held };
    match none || (asked - held).abs() <= PI {
        true => asked,
        false => held + wrap(asked - held),
    }
}

impl Anim {
    /// Eases the flight path pitch, the bank and the load toward `input` over `dt` seconds.
    fn ease_trim(&mut self, input: &AvatarPose, dt: f32) {
        let (none, whole) = winged(&self.weights);
        let leaving = whole && !input.mode.winged();
        let goal = followed(self.path, input.pitch, (none, leaving));
        self.path = if leaving { wrap(self.path) } else { self.path };
        let turn = if none { f32::MAX } else { TRIM_RATE * dt };
        self.path += (goal - self.path).clamp(-turn, turn);
        let want = Vec2::new(self.trim.x + wrap(input.bank - self.trim.x), input.load);
        self.trim += (want - self.trim).clamp_length_max(TRIM_RATE * dt);
        self.trim.x = wrap(self.trim.x);
    }

    /// Advances the animation by `dt` seconds of the state `input` and returns the new pose.
    pub fn step(&mut self, input: &AvatarPose, dt: f32) -> Pose {
        let ease = dt / CROUCH_SECONDS;
        let crouch = self.input.crouch + (input.crouch - self.input.crouch).clamp(-ease, ease);
        self.input = AvatarPose { crouch, ..*input };
        self.clock.tick(&self.input, dt);
        self.ease_trim(input, dt);
        let aloft =
            input.mode.winged() || matches!(input.mode, Mode::Jump | Mode::Fall | Mode::BootFall);
        let drop = if aloft { f32::MAX } else { dt / RISE_SECONDS };
        self.lie = Vec2::new(input.prone, input.wings).max(self.lie - drop);
        let (flat, dodged) = (self.clock.belly > 0.0, self.clock.dodged);
        self.weights.step(input.mode, dt, (flat, dodged));
        let flown = AvatarPose {
            pitch: self.path,
            bank: self.trim.x,
            load: self.trim.y,
            prone: self.lie.x,
            wings: self.lie.y,
            ..self.input
        };
        let look = self
            .neck
            .step(asked(&self.weights, &flown, &self.clock), dt);
        self.pose = blended(&self.weights, &AvatarPose { look, ..flown }, &self.clock);
        self.pose
    }

    /// Returns how far the neck sits from where it sits standing upright, in metres in the frame
    /// of the body, as far as the body is in the water: a swimmer lying along its way carries its
    /// head ahead and lower. It reads the pose applied last.
    pub fn neck(&self) -> Vec3 {
        let wet: f32 = Mode::ALL
            .into_iter()
            .zip(self.weights.eased())
            .filter_map(|(mode, weight)| mode.wet().then_some(weight))
            .sum();
        let neck = |pose: &Pose| globals(pose)[Seg::Head as usize].translation;
        (neck(&self.pose) - neck(&Pose::default())) * wet
    }
}

/// Marks a segment entity of the body.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bone(pub Seg);

/// The segment entities of one body, on its root, in the order of [`Seg::ALL`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Skeleton(pub [Entity; SEGS]);

/// What a body is posed from: its pose, its input, its skeleton, and the layers laid over the pose.
type Posed = (
    Entity,
    &'static mut Anim,
    &'static AvatarPose,
    &'static Skeleton,
    (
        Option<&'static Layer>,
        Option<&'static Wounded>,
        Option<&'static Reel>,
        Option<&'static React>,
    ),
);

/// Poses every body from its own input, with the strike layer, the stagger and the reaction to a
/// blow laid over it: every segment turns in its joint, nothing else moves.
pub fn animate(
    (time, own, hurt): (Res<Time>, Own, Option<Res<Condition>>),
    mut bodies: Query<Posed>,
    mut bones: Query<&mut Transform, With<Bone>>,
) {
    let dt = time.delta_secs().min(MAX_DT);
    let mine = own.body().map(|(_, body)| body);
    for (body, mut anim, input, skeleton, (layer, wounded, reel, react)) in &mut bodies {
        let pose = anim.step(input, dt);
        anim.pose = layer.map_or(pose, |layer| layer.apply(pose));
        anim.pose = reel.map_or(anim.pose, |reel| reel.apply(anim.pose));
        let fallen = reel.is_some_and(|reel| reel.fall);
        anim.pose = react.map_or(anim.pose, |react| react.apply(anim.pose, fallen));
        let own = hurt.as_deref().filter(|_| mine == Some(body));
        let hurt = wounded.map(|wounded| &wounded.0).or(own);
        if let Some(hurt) = hurt.filter(|_| on_feet(input.mode)) {
            anim.pose = limp(anim.pose, hurt, input.speed);
        }
        let frames = locals(&anim.pose);
        for (bone, frame) in skeleton.0.into_iter().zip(frames) {
            if let Ok(mut transform) = bones.get_mut(bone) {
                transform.set_if_neq(frame);
            }
        }
    }
}
