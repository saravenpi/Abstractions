//! The door of the habitat: one leaf that slides along the front wall on a rail. A motor pushes it for
//! half of its way and brakes it for the other half, so its mass sets how long it takes. It blocks
//! the doorway until it has slid far enough for a body to pass. It moves only when a player uses it,
//! and stays as it was left: a body that walks up to it never opens it, and a body in the doorway
//! only stops it from shutting.
//!
//! The leaf is a child of the doorway, which stays put and is aimed at by its [`OPENING`]: an open
//! leaf has slid outside the front wall, where no aim from the hall can reach it, but the doorway it
//! left is always in sight from both sides.

use avian3d::prelude::*;
use bevy::camera::primitives::Aabb;
use bevy::math::{Affine3A, Vec3A};
use bevy::prelude::*;

use super::habitat::{DOOR, DOORWAY, SIZE, THICK};
use super::tune::{DOOR_AREAL, DOOR_FORCE, DOOR_PASS};
use super::works::Works;

/// Width, height and thickness of the door leaf in metres: the doorway with a margin all round.
pub const LEAF: Vec3 = Vec3::new(DOORWAY.x + 0.1, DOORWAY.y + 0.04, 0.08);

/// Distance in metres the leaf slides to clear the doorway.
pub const SLIDE: f32 = LEAF.x + 0.05;

/// The box the aim lands on to use the door, in the frame of the shut leaf: the hole of the doorway
/// through the front wall, from the face of the wall in the hall to the face of the shut leaf
/// outside.
pub const OPENING: Aabb = Aabb {
    center: Vec3A::new(0.0, (DOORWAY.y - LEAF.y) * 0.5, -THICK.0 * 0.5),
    half_extents: Vec3A::new(DOORWAY.x * 0.5, DOORWAY.y * 0.5, (THICK.0 + LEAF.z) * 0.5),
};

/// The door of the habitat of this world.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Door {
    /// Whether the door was last asked open. In a session every player holds the same value.
    pub open: bool,
    /// Whether a body stands in the doorway, which stops the door from shutting on it. It never
    /// opens the door.
    pub held: bool,
    /// How far the motor has run, from 0 with the door shut to 1 with the door open.
    pub phase: f32,
}

impl Door {
    /// Returns the phase of the motor `dt` seconds on: toward open while the door is asked open,
    /// toward shut while it is asked shut, and still while it is asked shut with a body in the
    /// doorway, so it never shuts on that body and never opens for it either.
    pub fn run(&self, dt: f32) -> f32 {
        match (self.open, self.held) {
            (false, true) => self.phase,
            (open, _) => stepped(self.phase, open, dt),
        }
    }

    /// Returns true when the leaf has slid far enough for a body to pass the doorway.
    pub fn passable(&self) -> bool {
        travel(self.phase) >= DOOR_PASS
    }
}

/// Marks the leaf of the door, a child of the doorway that slides.
#[derive(Component, Debug, Clone, Copy)]
pub struct Leaf;

/// Marks the solid box that closes the doorway while the door is shut, a child of the base.
#[derive(Component, Debug, Clone, Copy)]
pub struct Barrier;

/// Where the leaf of the door hangs, in the frame of the base.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hinge {
    /// Centre of the leaf with the door shut.
    pub shut: Vec3,
    /// The way the leaf slides to open, as long as it goes.
    pub slide: Vec3,
    /// Turn of the leaf.
    pub rot: Quat,
}

impl Hinge {
    /// Returns the hinge of the door of a habitat standing at `pose` in the frame of the base.
    pub fn on(pose: Affine3A) -> Self {
        let front = SIZE.z * 0.5 + LEAF.z * 0.5;
        Self {
            shut: pose.transform_point3(Vec3::new(DOOR.x, LEAF.y * 0.5, front)),
            slide: pose.transform_vector3(Vec3::X * SLIDE),
            rot: Quat::from_mat3a(&pose.matrix3),
        }
    }

    /// Returns the centre of the leaf when the motor has run `phase` of its way, in the frame of
    /// the doorway, where the shut leaf stands at the origin.
    pub fn at(&self, phase: f32) -> Vec3 {
        self.rot.inverse() * self.slide * travel(phase)
    }
}

/// Returns the seconds the door takes to open or to shut: the motor pushes the mass of the leaf
/// over half of [`SLIDE`] and brakes it over the other half, `2 sqrt(d m / F)`.
pub fn seconds() -> f32 {
    let mass = LEAF.x * LEAF.y * DOOR_AREAL;
    2.0 * (SLIDE * mass / DOOR_FORCE).sqrt()
}

/// Returns the share of its way the leaf has slid when the motor has run `phase` of its time: a
/// constant push, then a constant brake.
pub fn travel(phase: f32) -> f32 {
    let t = phase.clamp(0.0, 1.0);
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - 2.0 * (1.0 - t) * (1.0 - t)
    }
}

/// Returns the phase of the motor `dt` seconds after `phase`, running toward open or toward shut.
pub fn stepped(phase: f32, open: bool, dt: f32) -> f32 {
    let step = dt.max(0.0) / seconds();
    (phase + if open { step } else { -step }).clamp(0.0, 1.0)
}

/// Runs the motor of the door as [`Door::run`] says, slides the leaf with it, and takes the box out
/// of the doorway once a body can pass and puts it back when it no longer can. A door at rest
/// writes nothing.
pub fn slide(
    mut commands: Commands,
    (time, works): (Res<Time>, Res<Works>),
    mut door: ResMut<Door>,
    mut leaves: Query<&mut Transform, With<Leaf>>,
    barriers: Query<(Entity, Has<ColliderDisabled>), With<Barrier>>,
) {
    let phase = door.run(time.delta_secs());
    let moved = Door { phase, ..*door };
    door.set_if_neq(moved);
    let Some(kit) = works.kit.as_ref() else {
        return;
    };
    let at = kit.hinge.at(phase);
    for mut leaf in leaves.iter_mut().filter(|leaf| leaf.translation != at) {
        leaf.translation = at;
    }
    let free = moved.passable();
    for (barrier, _) in barriers.iter().filter(|(_, off)| *off != free) {
        let mut doorway = commands.entity(barrier);
        match free {
            true => doorway.insert(ColliderDisabled),
            false => doorway.remove::<ColliderDisabled>(),
        };
    }
}
