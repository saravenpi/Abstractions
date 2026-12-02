//! The ring of dust of a stomp: a low ridge of the dust of the ground, in its colour, that runs out
//! over the ground from where the forefeet landed. Every vertex of the ring is laid on the drawn ground
//! under it, so it follows slopes and hollows all the way round. It is the shake of the ground made
//! visible: it strikes a robot only where its crest passes it on the ground, and less the farther out.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::Vec3Swizzles;
use bevy::mesh::VertexAttributeValues::{Float32x3, Float32x4};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::tune::{SLAM, WAVE_HIGH, WAVE_LEFT, WAVE_LIFT, WAVE_SIDES, WAVE_SPEED, WAVE_WIDTH};
use crate::avatar::blow::Blow;
use crate::fauna::ground::Heights;
use crate::fauna::place::Spot;
use crate::fauna::tune::MAX_STEP;
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::screens::Screen;
use crate::space::{Anchor, Placed};
use crate::world::{Chunks, Terrain};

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
}

/// What the waves read and write.
#[derive(SystemParam)]
pub struct Shock<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time>,
    terrain: Res<'w, Terrain>,
    chunks: Option<Res<'w, Chunks>>,
    anchor: Res<'w, Anchor>,
    meshes: ResMut<'w, Assets<Mesh>>,
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    blows: MessageWriter<'w, Blow>,
}

/// Returns vertex `side` of ring `ring` of `wave` in its frame: ring 0 is its inner foot, 1 its crest
/// and 2 its outer foot. Each lies on `ground`, the height of the drawn ground over `(x, z)`, the
/// crest [`WAVE_HIGH`] over it.
pub fn vertex(wave: &Wave, (ring, side): (usize, usize), ground: &dyn Fn(Vec2) -> f32) -> Vec3 {
    let out = [-WAVE_WIDTH, 0.0, WAVE_WIDTH][ring.min(2)];
    let angle = side as f32 / WAVE_SIDES as f32 * TAU;
    let at = wave.centre + Vec2::from_angle(angle) * (wave.radius + out).max(0.0);
    let lift = WAVE_LIFT + if ring == 1 { WAVE_HIGH } else { 0.0 };
    Vec3::new(at.x, ground(at) + lift, at.y)
}

/// Writes `wave` into `mesh` on `ground`: its three rings, the crest opaque and the feet clear, all of
/// it fading as it nears its reach. The buffers of the mesh are taken out and put back, so their room
/// is kept.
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
    for ring in 0..3 {
        for side in 0..WAVE_SIDES {
            positions.push(vertex(wave, (ring, side), ground).to_array());
            colours.push([1.0, 1.0, 1.0, if ring == 1 { shown } else { 0.0 }]);
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
}

/// Builds the mesh of a wave: three rings of [`WAVE_SIDES`] vertices joined into two bands, all folded
/// onto the origin until [`lay`] writes them.
pub fn mesh() -> Mesh {
    let (count, n) = (3 * WAVE_SIDES, WAVE_SIDES as u32);
    let mut indices = Vec::with_capacity(12 * WAVE_SIDES);
    for ring in 0..2 {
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

/// Returns true when `wave`, whose crest was `was` metres out a frame ago, passes over a robot whose
/// middle is at `robot` in its frame, standing over ground `floor` high: the ridge, as wide as it is
/// drawn, crosses the body of the robot, and the soles of the robot are not over its crest.
pub fn passes(wave: &Wave, was: f32, robot: Vec3, floor: f32) -> bool {
    let out = robot.xz().distance(wave.centre);
    let band = WAVE_WIDTH + BODY_RADIUS;
    let soles = robot.y - 0.5 * BODY_LENGTH - BODY_RADIUS;
    out >= was - band && out <= wave.radius + band && soles - floor <= WAVE_HIGH
}

/// Returns the share of the shake of a stomp left where the crest of `wave` is now: all of it at the
/// feet, falling evenly to [`WAVE_LEFT`] where the ring dies.
pub fn left(wave: &Wave) -> f32 {
    let gone = (wave.radius / wave.reach.max(1e-3)).clamp(0.0, 1.0);
    1.0 - (1.0 - WAVE_LEFT) * gone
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

/// Sends the blow of `wave` to the robot at render position `robot` when its crest, `was` metres out
/// a frame ago, passes it on `ground`, with the share of the shake left there. A wave strikes once.
fn strike(
    (anchor, blows): (&Anchor, &mut MessageWriter<Blow>),
    wave: &mut Wave,
    (was, robot): (f32, Vec3),
    ground: &dyn Fn(Vec2) -> f32,
) {
    let local = wave.spot.local(anchor.to_frame(robot));
    if wave.struck || !passes(wave, was, local, ground(local.xz())) {
        return;
    }
    wave.struck = true;
    let centre = Vec3::new(wave.centre.x, local.y, wave.centre.y);
    let from = anchor.to_render(wave.spot.planet(centre));
    let up = anchor.rotation_to_render(wave.spot.rot) * Vec3::Y;
    let share = left(wave);
    blows.write(Blow {
        at: robot,
        joules: SLAM.0 * share,
        cut: false,
        dir: (robot - from).normalize_or(up),
        momentum: SLAM.1 * share,
        by: None,
        kind: crate::combat::Blow::Blast,
        parryable: false,
    });
}

/// Runs every wave out at [`WAVE_SPEED`], lays its ring on the drawn ground again, strikes the robot
/// its crest passes, and takes away a wave that reached its end.
pub fn spread(
    mut s: Shock,
    mut waves: Query<(Entity, &mut Wave, &Mesh3d)>,
    heights: Local<Heights>,
) {
    if s.terrain.is_changed() {
        heights.clear();
    }
    heights.regrid();
    let dt = s.time.delta_secs().min(MAX_STEP);
    let robot = s.robot.single().ok().map(|t| t.translation);
    let (terrain, chunks): (&Terrain, Option<&Chunks>) = (&s.terrain, s.chunks.as_deref());
    for (entity, mut wave, mesh) in &mut waves {
        let was = wave.radius;
        if was >= wave.reach {
            s.commands.entity(entity).despawn();
            continue;
        }
        wave.radius = was + WAVE_SPEED * dt;
        let spot = wave.spot;
        let slant = spot.slant(terrain, wave.centre);
        let drawn = |x: f32, z: f32| heights.drawn(terrain, chunks, x, z);
        let ground = |at: Vec2| spot.ground_near(terrain, (&slant, at), drawn);
        if let Some(mut mesh) = s.meshes.get_mut(&mesh.0) {
            lay(&mut mesh, &wave, &ground);
        }
        if let Some(robot) = robot {
            strike((&s.anchor, &mut s.blows), &mut wave, (was, robot), &ground);
        }
    }
}
