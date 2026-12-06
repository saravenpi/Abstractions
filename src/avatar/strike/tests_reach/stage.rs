//! The scene of the reach matrix: the robot at the origin of its frame facing -Z on flat ground,
//! grown animals of four sizes standing broadside ahead of it, and the views a player aims through.

use bevy::camera::primitives::Aabb;
use bevy::prelude::*;

use super::super::super::tune::SOLE_Y;
use crate::combat::Capsule;
use crate::fauna::motion::Motion;
use crate::life::body::shape::geometry;
use crate::life::body::{Body, build};
use crate::life::{Activity, Guild, Habitat, History, Plan, Role, World};

/// The masses of the size classes, in kilograms: a rat, a fox, a deer, a horse.
pub const MASSES: [f32; 4] = [0.4, 5.0, 60.0, 600.0];

/// The seed every animal of the matrix grows from.
const SEED: u64 = 7;

/// An animal as the blows and the crosshair see it: the box of each part and where it is placed, in
/// the frame of the robot.
pub struct Animal {
    /// The box of each part in its own frame, and its place.
    pub parts: Vec<(GlobalTransform, Aabb)>,
}

impl Animal {
    /// Returns the hurtbox of every part, as the sweep of a blow reads it.
    pub fn capsules(&self) -> Vec<Capsule> {
        self.parts
            .iter()
            .map(|(placed, aabb)| {
                Capsule::boxed(placed, aabb.center.into(), aabb.half_extents.into())
            })
            .collect()
    }

    /// Returns the middle of the box that holds every hurtbox: where a player puts the crosshair.
    pub fn centre(&self) -> Vec3 {
        let (low, high) = self
            .capsules()
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), c| {
                let r = Vec3::splat(c.radius);
                (l.min(c.from.min(c.to) - r), h.max(c.from.max(c.to) + r))
            });
        low.midpoint(high)
    }
}

/// Returns a home-like world.
fn world() -> World {
    World {
        gravity: 9.81,
        pressure: 1.0,
        temperature: 288.0,
        flux: 1.0,
        radius: 6371.0,
        ocean: 0.6,
        star: 5780.0,
        tilt: 0.0,
        liquids: [0.6, 0.0375, 0.0375, 0.6],
    }
}

/// The plan and archetype of the grazer of the matrix, on four legs.
pub const GRAZER: (Plan, u8) = (Plan::Skeletal, 0);

/// Returns the body of a ground grazer of `form`, its plan and archetype, and `mass` kilograms.
pub fn grown(form: (Plan, u8), mass: f32) -> Body {
    let role = Role {
        guild: Guild::Grazer,
        habitat: Habitat::Ground,
        activity: Activity::Day,
        niche: 0.5,
        range: 0.2,
        centre: 0.4,
        level: 2.0,
    };
    let history = History {
        mass,
        lifespan: 3600.0,
        clutch: 2,
        group_min: 1,
        group_max: 8,
        care: 0.5,
        speed: 3.0,
        range: 200.0,
    };
    build((1, SEED), form, &role, &history, &world())
}

/// Returns the grazer of `mass` kilograms standing broadside on the ground of the robot, its near
/// side `gap` metres ahead of the robot's centre.
pub fn animal(mass: f32, gap: f32) -> Animal {
    placed(&grown(GRAZER, mass), gap)
}

/// Returns `body` standing broadside on the ground of the robot, its near side `gap` metres ahead of
/// the robot's centre.
pub fn placed(body: &Body, gap: f32) -> Animal {
    let parts = posed(body);
    let near = Animal {
        parts: parts
            .iter()
            .map(|(t, a)| (GlobalTransform::from(*t), *a))
            .collect(),
    }
    .capsules()
    .iter()
    .map(|c| c.from.z.max(c.to.z) + c.radius)
    .fold(f32::MIN, f32::max);
    let shift = Vec3::new(0.0, SOLE_Y, -gap - near);
    let moved = |t: Transform| GlobalTransform::from(t.with_translation(t.translation + shift));
    Animal {
        parts: parts.into_iter().map(|(t, a)| (moved(t), a)).collect(),
    }
}

/// Returns every part of `body` standing at the origin facing +X, placed with its box.
fn posed(body: &Body) -> Vec<(Transform, Aabb)> {
    let pose = Motion::new(body, Vec3::ZERO, Vec3::X, SEED).pose(body);
    body.parts
        .iter()
        .zip(pose)
        .filter_map(|(part, (at, rotation, scale))| {
            let corners = geometry(part).faces.into_iter().flat_map(|f| f.corners);
            let (low, high) =
                corners.fold((Vec3::MAX, Vec3::MIN), |(l, h), c| (l.min(c), h.max(c)));
            let placed = Transform {
                translation: at,
                rotation,
                scale,
            };
            low.cmple(high)
                .all()
                .then(|| (placed, Aabb::from_min_max(low, high)))
        })
        .collect()
}

/// How the player sees: through the eyes, or over the right shoulder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// First person: the eyes on the head.
    First,
    /// Third person: the orbit over the right shoulder.
    Third,
}

/// Returns where the camera of `view` is and which way it looks with the crosshair on `target`:
/// the camera orbits its pivot, so the look and the place are solved together.
pub fn view(view: View, target: Vec3) -> (Vec3, Vec3) {
    let (pivot, boom) = match view {
        View::First => (Vec3::Y * 0.48, Vec3::new(0.0, 0.22, -0.16)),
        View::Third => (Vec3::Y * 0.8, Vec3::new(0.45, 0.15, 3.6)),
    };
    let (mut eye, mut dir) = (pivot, (target - pivot).normalize());
    for _ in 0..32 {
        let turn = Quat::from_euler(EulerRot::YXZ, (-dir.x).atan2(-dir.z), dir.y.asin(), 0.0);
        eye = pivot + turn * boom;
        dir = (target - eye).normalize();
    }
    (eye, dir)
}
