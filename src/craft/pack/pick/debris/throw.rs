//! Throwing debris at a break and taking it away once it has lain its life. A chunk is one of a few
//! faceted chips of the fleck pool, a dynamic body under the gravity of the planet, free in render
//! space and carried by the rebases of the anchor; the camera and the aim look through it.

use avian3d::prelude::*;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::super::Hewn;
use super::super::tune::{DEBRIS, DEBRIS_BOUNCE, DEBRIS_SIZE, DEBRIS_SPEED, DIRT};
use super::{Chunk, Pile};
use crate::audio::Outer;
use crate::condition::luck;
use crate::effects::chip;
use crate::screens::Screen;
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Rebased, local_gravity, up};
use crate::view::Unseen;
use crate::world::Terrain;

/// Shapes of chip a chunk wears.
const SHAPES: u32 = 4;

/// Density of a chunk, in kilograms per cubic metre: stone.
const DENSITY: f32 = 2700.0;

impl Pile {
    /// Returns the mesh and the collider of chip shape `n`, made on first use.
    fn shape(&mut self, meshes: &mut Assets<Mesh>, n: u32) -> (Handle<Mesh>, Collider) {
        if self.shapes.is_empty() {
            for k in 0..SHAPES {
                let mesh = chip(k + 11);
                let points: Vec<Vec3> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                    Some(VertexAttributeValues::Float32x3(corners)) => {
                        corners.iter().map(|c| Vec3::from_array(*c)).collect()
                    }
                    _ => Vec::new(),
                };
                let hull = Collider::convex_hull(&points).unwrap_or(Collider::sphere(0.4));
                self.shapes.push((meshes.add(mesh), hull));
            }
        }
        self.shapes[(n % SHAPES) as usize].clone()
    }

    /// Returns the material of `colour` (linear RGB), made on first use: one for each colour in 8
    /// bits, so the stones of a planet make a few.
    fn look(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        colour: [f32; 3],
    ) -> Handle<StandardMaterial> {
        let key = colour.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        if let Some((_, handle)) = self.looks.iter().find(|(k, _)| *k == key) {
            return handle.clone();
        }
        let handle = materials.add(StandardMaterial {
            base_color: Color::linear_rgb(colour[0], colour[1], colour[2]),
            perceptual_roughness: 0.9,
            ..default()
        });
        self.looks.push((key, handle.clone()));
        handle
    }
}

/// Returns the place, the velocity, the spin and the side of chunk `n` of a break at `at` whose up is
/// `up`, rolled by `key`: thrown up and out over a wide cone, tumbling.
fn flight(at: Vec3, up: Vec3, (n, key): (u32, u32)) -> (Vec3, Vec3, Vec3, f32) {
    let roll = |salt: u32| luck(key ^ n.wrapping_mul(0x9e37_79b9) ^ salt);
    let (u, v) = up.any_orthonormal_pair();
    let turn = std::f32::consts::TAU * (n as f32 + roll(0x11)) / DEBRIS.0 as f32;
    let out = u * turn.cos() + v * turn.sin();
    let dir = (up * (0.8 + 0.5 * roll(0x23)) + out * (0.4 + 0.6 * roll(0x35))).normalize_or(up);
    let speed = DEBRIS_SPEED * (0.6 + 0.4 * roll(0x47));
    let spin = Vec3::new(roll(0x59), roll(0x6b), roll(0x7d)) * 16.0 - Vec3::splat(8.0);
    let side = DEBRIS_SIZE.0 + (DEBRIS_SIZE.1 - DEBRIS_SIZE.0) * roll(0x8f);
    (at + up * 0.12 + out * 0.05, dir * speed, spin, side)
}

/// One break that throws debris: where, its up, the gravity there, the material of its chunks and
/// the roll of their flight.
struct Break {
    /// Where it broke, in render space.
    at: Vec3,
    /// Unit up of the ground there.
    up: Vec3,
    /// Gravity there, in metres per second squared in render space.
    fall: Vec3,
    /// Material of the chunks.
    look: Handle<StandardMaterial>,
    /// Roll of the flight of the chunks.
    key: u32,
}

/// Returns chunk `n` of the break `broke`, a dynamic body of one of the chip shapes of `pile`.
fn chunk(pile: &mut Pile, meshes: &mut Assets<Mesh>, broke: &Break, n: u32) -> impl Bundle {
    let (at, velocity, spin, side) = flight(broke.at, broke.up, (n, broke.key));
    let (mesh, hull) = pile.shape(meshes, n.wrapping_add(broke.key));
    let body = (
        RigidBody::Dynamic,
        hull,
        ColliderDensity(DENSITY),
        Restitution::new(DEBRIS_BOUNCE.0),
        Friction::new(DEBRIS_BOUNCE.1),
        GravityScale(0.0),
        ConstantLinearAcceleration(broke.fall),
        LinearVelocity(velocity),
        AngularVelocity(spin),
    );
    let place = Transform::from_translation(at).with_scale(Vec3::splat(side));
    let drawn = (Mesh3d(mesh), MeshMaterial3d(broke.look.clone()), place);
    (
        Chunk,
        drawn,
        body,
        Rebased,
        Unseen,
        DespawnOnEnter(Screen::Title),
    )
}

/// What a break reads: the anchor, the world and the settings.
type Scene<'w> = (
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Terrain>>,
    Option<Res<'w, Persistent<Settings>>>,
);

/// Throws the chunks of every break judged this frame, in the colour of what broke, making room in
/// the pile first: half as many with Reduce motion on.
pub(crate) fn burst(
    mut hewn: MessageReader<Hewn>,
    (anchor, terrain, settings): Scene,
    (time, mut pile, mut gone): (Res<Time>, ResMut<Pile>, Local<Vec<Entity>>),
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut commands: Commands,
) {
    let (Some(anchor), Some(terrain)) = (anchor, terrain) else {
        return;
    };
    let wanted = match settings.is_some_and(|s| s.gameplay.reduce_motion) {
        true => DEBRIS.0 / 2,
        false => DEBRIS.0,
    };
    let now = time.elapsed_secs();
    for (index, blow) in hewn.read().filter(|blow| blow.broke).enumerate() {
        let throw = pile.admit(wanted, &mut gone);
        gone.drain(..)
            .for_each(|chunk| commands.entity(chunk).try_despawn());
        let colour = match blow.outer {
            Outer::Soil => DIRT,
            _ => blow.mineral.linear(),
        };
        let broke = Break {
            at: blow.at,
            up: up(&anchor, blow.at),
            fall: local_gravity(&anchor, terrain.globe(), blow.at),
            look: pile.look(&mut materials, colour),
            key: (now * 1000.0) as u32 ^ (index as u32).wrapping_mul(977),
        };
        for n in 0..throw as u32 {
            let id = commands
                .spawn(chunk(&mut pile, &mut meshes, &broke, n))
                .id();
            pile.push(id, now);
        }
    }
}

/// Takes away every chunk that has lain its life.
pub(crate) fn settle(
    time: Res<Time>,
    (mut pile, mut gone): (ResMut<Pile>, Local<Vec<Entity>>),
    mut commands: Commands,
) {
    pile.expire(time.elapsed_secs(), &mut gone);
    gone.drain(..)
        .for_each(|chunk| commands.entity(chunk).try_despawn());
}
