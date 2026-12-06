//! Spawning, rebasing, and despawning placed chests and flickering torches on the active planet.

use abstractions_net::chest::{PlaceableKind, PlacedProp};
use avian3d::prelude::*;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::ChestWorld;
use super::prop_mesh::{PropAssets, make_assets};
use crate::player::Player;
use crate::screens::Screen;
use crate::space::{Anchor, Frame, Placed};
use crate::universe::BodyId;
use crate::world::Terrain;

/// Maximum distance in metres at which placed chests and torches are spawned.
const DRAW_RANGE: f64 = 96.0;

/// Base luminous intensity of a standing torch flame in lumens.
const TORCH_LUMENS: f32 = 3800.0;

/// Marker on the root entity of a spawned placed chest or torch.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropEntity {
    /// World prop identifier from [`PlacedProp::id`].
    pub id: u64,
    /// Whether this entity is a chest, a torch or a workbench.
    pub kind: PlaceableKind,
}

/// Marker on a torch's warm flickering point light.
#[derive(Component, Debug, Clone, Copy)]
pub struct TorchFlame {
    /// Deterministic phase offset so neighboring torches do not flicker in unison.
    pub phase: f32,
}

/// Computes the anchor-frame `(pos, rot)` of `prop` resting on `terrain`.
fn prop_pose(prop: &PlacedProp, anchor: &Anchor, terrain: &Terrain) -> (DVec3, DQuat) {
    let dir = DVec3::from(prop.dir.map(f64::from)).normalize_or(DVec3::Y);
    let base = if anchor.flat {
        DVec3::new(
            dir.x,
            f64::from(terrain.height(dir.x as f32, dir.z as f32)),
            dir.z,
        )
    } else {
        dir * (terrain.globe().radius() + f64::from(terrain.globe().height(dir)))
    };
    let up = if anchor.flat { DVec3::Y } else { dir };
    let half_h = match prop.kind {
        PlaceableKind::Chest | PlaceableKind::Hold => 0.24,
        PlaceableKind::Torch | PlaceableKind::Workbench => 0.425,
    };
    let rot = DQuat::from_rotation_arc(DVec3::Y, up) * DQuat::from_rotation_y(f64::from(prop.yaw));
    (base + up * half_h, rot)
}

/// Returns the mesh, the collider and the name of a placed prop of `kind`.
fn look(kind: PlaceableKind, assets: &PropAssets) -> (Handle<Mesh>, Collider, &'static str) {
    match kind {
        PlaceableKind::Chest | PlaceableKind::Hold => (
            assets.chest.clone(),
            Collider::cuboid(0.72, 0.48, 0.50),
            "Placed chest",
        ),
        PlaceableKind::Torch => (
            assets.torch.clone(),
            Collider::cuboid(0.14, 0.85, 0.14),
            "Placed torch",
        ),
        PlaceableKind::Workbench => (
            assets.bench.clone(),
            Collider::cuboid(1.10, 0.85, 0.60),
            "Placed workbench",
        ),
    }
}

/// Lights the torch `prop` drawn as `root` with its warm flickering flame.
fn kindle(commands: &mut Commands, prop: &PlacedProp, root: Entity) {
    let light = PointLight {
        color: Color::srgb(1.0, 0.62, 0.24),
        intensity: TORCH_LUMENS,
        range: 18.0,
        shadow_maps_enabled: false,
        ..default()
    };
    commands.spawn((
        TorchFlame {
            phase: (prop.id as f32) * 1.618,
        },
        light,
        Transform::from_xyz(0.0, 0.48, 0.0),
        ChildOf(root),
    ));
}

/// Spawns one placed chest or torch entity with mesh, collider, and torch point light.
fn spawn_prop(
    commands: &mut Commands,
    assets: &PropAssets,
    prop: &PlacedProp,
    anchor: &Anchor,
    terrain: &Terrain,
) {
    let (pos, rot) = prop_pose(prop, anchor, terrain);
    let shown = Transform::from_translation(anchor.to_render(pos))
        .with_rotation(anchor.rotation_to_render(rot));
    let (mesh, collider, name) = look(prop.kind, assets);
    let root = commands
        .spawn((
            PropEntity {
                id: prop.id,
                kind: prop.kind,
            },
            Name::new(name),
            DespawnOnExit(Screen::Gameplay),
            Placed { pos, rot },
            shown,
            Visibility::default(),
            RigidBody::Static,
            collider,
            Mesh3d(mesh),
            MeshMaterial3d(assets.mat.clone()),
        ))
        .id();
    if prop.kind == PlaceableKind::Torch {
        kindle(commands, prop, root);
    }
}

/// Asset stores needed to build or reuse [`PropAssets`].
type Stores<'w> = (
    Option<Res<'w, PropAssets>>,
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
);

/// The drawn prop entities.
type Drawn<'w, 's> = Query<'w, 's, (Entity, &'static PropEntity, &'static Placed)>;

/// Player transform and drawn prop entities for proximity streaming.
type DrawnProps<'w, 's> = (
    Query<'w, 's, &'static Transform, With<Player>>,
    Drawn<'w, 's>,
);

/// Where the robot stands on a planet: the body, its place in the frame and the terrain.
type Here<'a> = Option<(BodyId, DVec3, &'a Terrain)>;

/// Despawns the drawn props that left `world`, the body or the range of the robot `here`, and
/// notes the ids of those kept in `seen`.
fn cull(
    commands: &mut Commands,
    world: &ChestWorld,
    here: Here,
    drawn: &Drawn,
    seen: &mut Vec<u64>,
) {
    seen.clear();
    for (entity, prop, placed) in drawn {
        let keep = here.is_some_and(|(body, me, _)| {
            world
                .chests
                .find(prop.id)
                .is_some_and(|p| p.body == body && placed.pos.distance(me) < DRAW_RANGE * 1.25)
        });
        if keep {
            seen.push(prop.id);
        } else {
            commands.entity(entity).despawn();
        }
    }
}

/// Spawns nearby placed props on the active planet and despawns removed or distant ones.
pub(super) fn sync(
    mut commands: Commands,
    (world, anchor, terrain): (Res<ChestWorld>, Res<Anchor>, Option<Res<Terrain>>),
    (cached, mut meshes, mut materials): Stores,
    (robot, drawn): DrawnProps,
    mut seen: Local<Vec<u64>>,
) {
    let here = match (anchor.frame, robot.single(), terrain.as_deref()) {
        (Frame::Surface(body), Ok(at), Some(t)) => Some((body, anchor.to_frame(at.translation), t)),
        _ => None,
    };
    cull(&mut commands, &world, here, &drawn, &mut seen);
    let Some((body, me, terrain)) = here else {
        return;
    };
    let mut assets = cached.map(|a| (*a).clone());
    let had = assets.is_some();
    let fresh = world
        .chests
        .props
        .iter()
        .filter(|p| p.body == body && p.kind != PlaceableKind::Hold && !seen.contains(&p.id));
    for prop in fresh {
        if prop_pose(prop, &anchor, terrain).0.distance(me) <= DRAW_RANGE {
            let kit = assets.get_or_insert_with(|| make_assets(&mut meshes, &mut materials));
            spawn_prop(&mut commands, kit, prop, &anchor, terrain);
        }
    }
    if let Some(kit) = assets.filter(|_| !had) {
        commands.insert_resource(kit);
    }
}

/// Smoothly flickers every active torch [`PointLight`] with a warm firelight curve.
pub(super) fn flicker(time: Res<Time>, mut flames: Query<(&TorchFlame, &mut PointLight)>) {
    let t = time.elapsed_secs();
    for (flame, mut light) in &mut flames {
        let p = t * 5.2 + flame.phase;
        let wave = 0.09 * p.sin() + 0.05 * (p * 2.31).sin() + 0.03 * (p * 4.7).cos();
        light.intensity = TORCH_LUMENS * (1.0 + wave);
    }
}
