//! The ring of dust of a stomp: a low ridge of the dust of the ground, in its colour, that runs out
//! over the ground from where the forefeet landed. Every vertex of the ring is laid on the ground under
//! it, the drawn terrain or the floor of the cave chamber the animal stomps in, so it follows slopes
//! and hollows all the way round. Its cross-section is rounded and fades to nothing at both feet, so
//! it reads as a soft swell of dust. It is the shake of the ground made visible: it strikes a robot
//! only where its crest passes it on the ground, and less the farther out.

mod run;
mod tune;

pub use run::spread;
#[cfg(test)]
pub use run::{left, passes};
pub use tune::{PROFILE, RINGS};

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::tune::{WAVE_HIGH, WAVE_LIFT, WAVE_SIDES, WAVE_SPEED, WAVE_WIDTH};
use crate::fauna::beast::Beast;
use crate::fauna::place::Spot;
use crate::fauna::shelter::Struck;
use crate::player::Player;
use crate::screens::Screen;
use crate::space::{Anchor, Placed};
use crate::world::{Chunks, SolidGround};

/// A ring of dust running out over the ground from where the forefeet of a stomp landed.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    /// The flat frame it runs in, the frame of the animal.
    pub spot: Spot,
    /// Where it started, `(x, z)` in that frame.
    pub centre: Vec2,
    /// Metres from the centre to its crest now.
    pub radius: f32,
    /// Metres from the centre at which it dies.
    pub reach: f32,
    /// True once it struck the robot.
    pub struck: bool,
    /// Metres per second its crest runs out at.
    pub speed: f32,
    /// Metres its crest stands over the ground: a robot whose soles are higher is passed under.
    pub high: f32,
}

impl Wave {
    /// Returns a low ring of a stomp in the frame `spot` from `centre`, its crest `radius` metres out,
    /// dying `reach` metres out, already spent on the robot when `struck`: its crest [`WAVE_HIGH`] high,
    /// running at [`WAVE_SPEED`].
    pub fn low(spot: Spot, centre: Vec2, (radius, reach): (f32, f32), struck: bool) -> Self {
        Self {
            spot,
            centre,
            radius,
            reach,
            struck,
            speed: WAVE_SPEED,
            high: WAVE_HIGH,
        }
    }
}

/// What the waves read and write.
#[derive(SystemParam)]
pub struct Shock<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    /// The solid ground the rings lie on.
    ground: SolidGround<'w>,
    chunks: Option<Res<'w, Chunks>>,
    anchor: Res<'w, Anchor>,
    meshes: ResMut<'w, Assets<Mesh>>,
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    blows: Struck<'w, 's>,
    beasts: Query<'w, 's, &'static Beast>,
}

/// Returns vertex `side` of ring `ring` of `wave` in its frame: the rings run from its inner foot over
/// its crest to its outer foot, as [`PROFILE`] lays them. Each lies on `ground`, the height of the
/// ground over `(x, z)`, the crest as high as the wave stands over it.
pub fn vertex(wave: &Wave, (ring, side): (usize, usize), ground: &dyn Fn(Vec2) -> f32) -> Vec3 {
    let (out, rise, _) = PROFILE[ring.min(RINGS - 1)];
    let angle = side as f32 / WAVE_SIDES as f32 * TAU;
    let at = wave.centre + Vec2::from_angle(angle) * (wave.radius + out * WAVE_WIDTH).max(0.0);
    Vec3::new(at.x, ground(at) + WAVE_LIFT + rise * wave.high, at.y)
}

/// Writes `wave` into `mesh` on `ground`: its rings, the crest opaque, the shoulders less and the feet
/// clear, all of it fading as it nears its reach. The buffers of the mesh are taken out and put back,
/// so their room is kept.
pub fn lay(mesh: &mut Mesh, wave: &Wave, ground: &dyn Fn(Vec2) -> f32) {
    let (Some(Float32x3(mut positions)), Some(Float32x4(mut colours))) = (
        mesh.remove_attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR),
    ) else {
        return;
    };
    positions.clear();
    colours.clear();
    let gone = (wave.radius / wave.reach.max(1e-3)).clamp(0.0, 1.0);
    let shown = 1.0 - gone.powi(4);
    for (ring, (_, _, alpha)) in PROFILE.iter().enumerate() {
        for side in 0..WAVE_SIDES {
            positions.push(vertex(wave, (ring, side), ground).to_array());
            colours.push([1.0, 1.0, 1.0, alpha * shown]);
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
}

/// Builds the mesh of a wave: [`RINGS`] rings of [`WAVE_SIDES`] vertices joined into bands, all folded
/// onto the origin until [`lay`] writes them.
pub fn mesh() -> Mesh {
    let (count, n) = (RINGS * WAVE_SIDES, WAVE_SIDES as u32);
    let mut indices = Vec::with_capacity(6 * (RINGS - 1) * WAVE_SIDES);
    for ring in 0..(RINGS - 1) as u32 {
        for side in 0..n {
            let (a, b) = (ring * n + side, ring * n + (side + 1) % n);
            indices.extend([a, b, b + n, a, b + n, a + n]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; count])
    .with_inserted_indices(Indices::U32(indices))
}

/// Spawns `wave` with its mesh and a material of its own in the linear RGB colour `dust` of the
/// ground it was raised from, lit by the sun as the ground is, placed in its frame.
pub fn spawn(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
    wave: Wave,
    dust: [f32; 3],
) {
    let raised = StandardMaterial {
        base_color: Color::linear_rgb(dust[0], dust[1], dust[2]),
        perceptual_roughness: 1.0,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    };
    let look = (
        Mesh3d(meshes.add(mesh())),
        MeshMaterial3d(materials.add(raised)),
        NotShadowCaster,
    );
    let placed = Placed {
        pos: wave.spot.origin,
        rot: wave.spot.rot,
    };
    let shown = (Transform::default(), Visibility::default());
    let marks = (wave, placed, DespawnOnEnter(Screen::Title));
    commands.spawn((Name::new("Dust ring"), look, shown, marks));
}
