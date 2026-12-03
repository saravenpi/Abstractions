//! Hitstop of a blow of the robot: the animal it struck freezes and shakes from [`SHAKE`] to
//! nothing, the camera too when the local robot struck it. It keeps no clock of its own: it runs for
//! as long as the one pause of every hit, [`crate::combat::HitStop`], and lets the animal go when
//! that ends. Client-side only: the server keeps simulating.

use bevy::prelude::*;

use super::hit::Hit;
use super::outcome::Outcome;
use super::recoil::{gain, steady};
use super::tune::{SHAKE, STOP_WAIT};
use crate::combat::HitStop;
use crate::fauna::{Frozen, Part};
use crate::render::GameCamera;
use crate::settings::{Persistent, Settings};

/// The hitstop under way, if any.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Hitstop {
    /// Seconds left of the pause of the fight.
    pub left: f32,
    /// Seconds the pause of the fight lasted at its longest.
    pub total: f32,
    /// The animal struck, frozen meanwhile.
    pub victim: Option<Entity>,
    /// Strength of the shake, 0 to 1, from the settings; 0 when the local robot is not in it for
    /// the camera.
    pub camera: f32,
    /// Unit direction of the blow in render space: the way the animal and the camera are kicked.
    pub along: Vec3,
    /// How hard the blow kicks the camera, from 0.5 to 2, by its energy.
    pub gain: f32,
    /// Offset laid on the parts of the animal last frame, in their frames.
    shaken: Vec3,
    /// Frames shown so far, which flip the shake.
    frame: u32,
    /// Local camera translation written last frame and the offset it held.
    pub(super) lens: [Vec3; 2],
}

impl Hitstop {
    /// Returns the unit direction of the blow in the frame of the animal struck: the axis its parts
    /// shake along.
    fn way(&self, roots: &Query<&GlobalTransform>) -> Vec3 {
        self.victim
            .and_then(|v| roots.get(v).ok())
            .map(|g| g.rotation().inverse() * self.along)
            .filter(|w| w.length_squared() > 1e-6)
            .map_or(Vec3::X, Vec3::normalize)
    }

    /// Returns the share of the shake left, 1 at the start to 0 at the end, flipping every frame.
    fn shake(&self) -> f32 {
        let flip = if self.frame.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        flip * (self.left / self.total.max(f32::EPSILON)).max(0.0)
    }

    /// Follows the pause of the fight `pause` for one more frame and returns true once it is over: it
    /// ran and ended, or it never started within [`STOP_WAIT`] frames.
    pub fn follow(&mut self, pause: &HitStop) -> bool {
        self.frame += 1;
        self.left = pause.left;
        self.total = self.total.max(pause.left);
        self.left <= 0.0 && (self.total > 0.0 || self.frame > STOP_WAIT)
    }
}

/// Run condition: a hitstop has a victim to shake or to let go.
pub fn active(stop: Res<Hitstop>) -> bool {
    stop.victim.is_some()
}

/// Freezes the animal of the first blow that lands while none is frozen, unless the hitstop setting
/// is off or the blow missed. `local` is the body of the local robot.
pub fn start(
    mut hits: MessageReader<Hit>,
    settings: Res<Persistent<Settings>>,
    mut stop: ResMut<Hitstop>,
    local: super::input::Robot,
    mut commands: Commands,
) {
    let Some(hit) = hits.read().last().copied() else {
        return;
    };
    let strength = settings.gameplay.hitstop.clamp(0.0, 1.0);
    if strength <= 0.0 || hit.outcome == Outcome::Miss || stop.victim.is_some() {
        return;
    }
    let ours = local.body() == Some(hit.attacker);
    *stop = Hitstop {
        victim: Some(hit.victim),
        camera: if ours {
            settings.gameplay.hitstop_camera()
        } else {
            0.0
        },
        along: hit.along,
        gain: gain(hit.blow.energy) * hit.outcome.kick(),
        ..default()
    };
    commands.entity(hit.victim).try_insert(Frozen);
}

/// The parts of animals, which the shake moves.
type Parts<'w, 's> = Query<'w, 's, &'static mut Transform, (With<Part>, Without<GameCamera>)>;

/// The game camera and where it is, which the shake moves when the local robot is in it.
type Lens<'w, 's> = Option<
    Single<
        'w,
        's,
        (&'static mut Transform, &'static GlobalTransform),
        (With<GameCamera>, Without<Part>),
    >,
>;

/// Runs the hitstop one frame on the clock of the fight: the animal and the camera shake less and
/// less, and once the pause ends both come back to rest and the animal is let go.
pub fn hold(
    pause: Res<HitStop>,
    mut stop: ResMut<Hitstop>,
    (children, mut parts, roots): (Query<&Children>, Parts, Query<&GlobalTransform>),
    lens: Lens,
    mut commands: Commands,
) {
    let done = stop.follow(&pause);
    let share = if done { 0.0 } else { stop.shake() };
    let victim = stop.victim;
    let offset = stop.way(&roots) * SHAKE * share;
    let delta = offset - stop.shaken;
    stop.shaken = offset;
    for child in victim
        .iter()
        .flat_map(|v| children.get(*v).into_iter().flatten())
    {
        if let Ok(mut part) = parts.get_mut(*child) {
            part.translation += delta;
        }
    }
    if let Some(camera) = lens {
        let (mut local, global) = camera.into_inner();
        steady(&mut local, global, &mut stop, share);
    }
    if done {
        if let Some(victim) = victim {
            commands.entity(victim).try_remove::<Frozen>();
        }
        *stop = Hitstop::default();
    }
}
