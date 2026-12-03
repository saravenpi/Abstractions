//! The pool of flecks: the shared meshes of a drop and of a chunk, the materials by colour, and the
//! fixed set of entities.

use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::rest::Kind;
use super::tune::WET;
use crate::condition::luck;
use crate::screens::Screen;
use crate::space::Rebased;

/// Number of fleck entities, made once per world.
pub const SLOTS: usize = 192;

/// One pooled fleck.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Fleck {
    /// True while it flies.
    pub live: bool,
    /// Velocity in render space, in metres per second.
    pub velocity: Vec3,
    /// Seconds it has flown.
    pub age: f32,
    /// Radius in metres.
    pub radius: f32,
    /// What the thrower tagged it with.
    pub tag: Option<u16>,
    /// What it is.
    pub kind: Kind,
    /// Radians per second it tumbles at, about each render axis.
    pub spin: Vec3,
    /// The plane of the cave floor it lands on, as the way from the fleck to a point of it and its unit
    /// up; nothing for the terrain. The way is kept from the fleck, so a rebase that moves the fleck
    /// moves its floor with it.
    pub plane: Option<(Vec3, Vec3)>,
    /// True once it bounced.
    pub bounced: bool,
    /// Seconds it has rested on the ground, once it rests.
    pub rest: Option<f32>,
}

/// The shared meshes, the materials made so far and how many flecks fly.
#[derive(Resource, Debug, Default)]
pub struct Flecks {
    /// Unit sphere, a metre across: a drop or a spark.
    pub drop: Handle<Mesh>,
    /// A lump of rock a metre across, faceted and uneven: a chunk.
    pub rock: Handle<Mesh>,
    /// The material of each colour, in 8 bits a channel, wet or not, glowing or not.
    looks: Vec<([u8; 3], bool, bool, Handle<StandardMaterial>)>,
    /// Flecks that fly now.
    pub live: usize,
}

impl Flecks {
    /// Returns the material of `colour` (linear RGB), made on first use: one for each colour in 8
    /// bits, so a planet whose animals bleed alike makes a few. A colour brighter than 1 glows, as a
    /// spark does: its material emits it.
    pub fn look(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        colour: [f32; 3],
        wet: bool,
    ) -> Handle<StandardMaterial> {
        let peak = colour.into_iter().fold(1.0_f32, f32::max);
        let key = colour
            .map(|c| (c / peak).clamp(0.0, 1.0) * 255.0)
            .map(|c| c.round() as u8);
        let glow = peak > 1.0;
        let found = self
            .looks
            .iter()
            .find(|(k, w, g, _)| *k == key && *w == wet && *g == glow);
        if let Some((.., handle)) = found {
            return handle.clone();
        }
        let emissive = match glow {
            true => LinearRgba::rgb(colour[0], colour[1], colour[2]),
            false => LinearRgba::BLACK,
        };
        let handle = materials.add(StandardMaterial {
            base_color: Color::linear_rgb(colour[0] / peak, colour[1] / peak, colour[2] / peak),
            perceptual_roughness: if wet { WET } else { 1.0 },
            emissive,
            ..default()
        });
        self.looks.push((key, wet, glow, handle.clone()));
        handle
    }
}

/// Run condition: some fleck flies.
pub fn flying(flecks: Res<Flecks>) -> bool {
    flecks.live > 0
}

/// Returns the slot a new fleck takes: a free one, else the one that has flown longest. `ages` holds
/// each slot's age, or nothing for a free one.
pub fn claim(ages: impl Iterator<Item = Option<f32>>) -> usize {
    let mut best = (0, f32::NEG_INFINITY);
    for (slot, age) in ages.enumerate() {
        let score = age.unwrap_or(f32::INFINITY);
        if score > best.1 {
            best = (slot, score);
        }
    }
    best.0
}

/// Returns a lump of rock about a metre across: an icosphere whose corners are pushed in and out by a
/// fixed roll, with flat faces, so a chunk reads as broken stone and its tumble shows.
pub fn rock() -> Mesh {
    let Ok(mut mesh) = Sphere::new(0.5).mesh().ico(1) else {
        return Sphere::new(0.5).mesh().uv(6, 4);
    };
    if let Some(VertexAttributeValues::Float32x3(corners)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for (i, corner) in corners.iter_mut().enumerate() {
            let push = 0.75 + 0.5 * luck(i as u32 ^ 0x5eed);
            *corner = (Vec3::from_array(*corner) * push).to_array();
        }
    }
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

/// Makes the shared meshes and spawns the flecks when gameplay starts, unless they exist. They are free
/// entities in render space, marked to follow anchor rebases.
pub fn spawn(
    mut commands: Commands,
    mut flecks: ResMut<Flecks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing: Query<(), With<Fleck>>,
) {
    if !existing.is_empty() {
        return;
    }
    flecks.drop = meshes.add(Sphere::new(0.5).mesh().uv(8, 6));
    flecks.rock = meshes.add(rock());
    flecks.looks.clear();
    flecks.live = 0;
    let look = flecks.look(&mut materials, [0.5; 3], false);
    for _ in 0..SLOTS {
        commands.spawn((
            Fleck::default(),
            Mesh3d(flecks.drop.clone()),
            MeshMaterial3d(look.clone()),
            Transform::from_scale(Vec3::ZERO),
            Visibility::Hidden,
            Rebased,
            NotShadowCaster,
            DespawnOnEnter(Screen::Title),
        ));
    }
}
