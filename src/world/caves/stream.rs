//! Streaming caves around the local player. A scan looks for the portals near the player only once
//! it has moved [`RESCAN_M`] metres, and builds nothing itself: each new cave is built in a task, see
//! [`super::build`], and put in the world [`SPAWNS_PER_FRAME`] at a time once done.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::build::{Built, start, take_ready};
use super::flesh::FleshMaterial;
use super::plan::{CavePortal, portals_near};
use super::tune::{RESCAN_M, SPAWNS_PER_FRAME};
use super::{ActiveCaves, CaveRock, Cavern, LoadedCave, fungi, lights, minerals, props};
use crate::player::Player;
use crate::screens::Screen;
use crate::sim::PlayerId;
use crate::space::{Anchor, Frame as SpaceFrame, Placed};
use crate::world::ground::NodeMaterial;
use crate::world::props::PropAssets;
use crate::world::rocks::Taken;
use crate::world::{NOT_ANIMALS, Terrain};

/// Distance in metres within which a cave streams in.
const STREAM_IN_M: f32 = 160.0;

/// Distance in metres past which a loaded cave despawns.
const STREAM_OUT_M: f64 = 190.0;

/// Bundled system parameters for cave streaming.
#[derive(SystemParam)]
pub(super) struct CaveStream<'w, 's> {
    /// Entity command queue.
    commands: Commands<'w, 's>,
    /// Active terrain view.
    terrain: Option<Res<'w, Terrain>>,
    /// Render anchor and active frame.
    anchor: Option<Res<'w, Anchor>>,
    /// Local player transform query.
    players: Query<'w, 's, (&'static Transform, &'static PlayerId), With<Player>>,
    /// Quarry ledger for persistent cave mineral depletion.
    taken: Res<'w, Taken>,
    /// Active cave state resource.
    active: ResMut<'w, ActiveCaves>,
    /// Mesh asset store.
    meshes: ResMut<'w, Assets<Mesh>>,
    /// Material asset store.
    materials: ResMut<'w, Assets<StandardMaterial>>,
    /// Store of the materials of the mineral nodes.
    stones: ResMut<'w, Assets<NodeMaterial>>,
    /// The ground material the rock of a cave is drawn with, once made.
    ground: Option<Res<'w, PropAssets>>,
    /// The store of the material its living flora is drawn with, where the renderer runs.
    flesh: Option<ResMut<'w, Assets<FleshMaterial>>>,
}

/// Despawns all loaded caves, and the animals living in them with them, drops the caves still
/// building and clears the active map.
fn despawn_all(commands: &mut Commands, active: &mut ActiveCaves) {
    for (_, cave) in active.loaded.drain() {
        commands.entity(cave.root).try_despawn();
    }
    active.building.clear();
    active.planet = None;
    active.scanned = None;
}

/// Spawns the shell `shell` of a cave under `root`, solid with `collider`, marked as its rock and drawn
/// with the ground material once it is made.
fn spawn_rock(s: &mut CaveStream, (shell, collider): (Mesh, Collider), root: Entity) {
    let shell = Mesh3d(s.meshes.add(shell));
    let solid = (RigidBody::Static, collider);
    let layers = CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL);
    let rock = (shell, solid, layers, CaveRock);
    let mut rock = s
        .commands
        .spawn((rock, Transform::default(), ChildOf(root)));
    if let Some(ground) = s.ground.as_deref() {
        rock.insert(MeshMaterial3d(ground.material.clone()));
    }
}

/// Puts the built cave `built` in the world: its root carrying its plan, its shell and collider,
/// marked as its rock, its flora, its fungi, its lights and its mineral nodes. No geometry is made here.
fn spawn_cave(s: &mut CaveStream, built: Built) -> LoadedCave {
    let (pos, rot) = (built.frame.origin, built.frame.rot);
    let root = (
        Name::new("Cave"),
        Placed { pos, rot },
        Visibility::default(),
    );
    let root = s.commands.spawn((root, DespawnOnEnter(Screen::Title))).id();
    spawn_rock(s, (built.shell, built.collider), root);
    lights::spawn_cave_lights(&mut s.commands, &built.plan, &built.lamps, root);
    let stores = (&mut *s.meshes, &mut *s.materials, s.flesh.as_deref_mut());
    let flora = (built.flora, built.crystals, built.glow);
    let grown = (&built.plan, built.fungi);
    fungi::spawn_flora(&mut s.commands, stores, flora, grown, (&s.taken, root));
    let stores = (&mut *s.meshes, &mut *s.active, &mut *s.stones);
    minerals::spawn_cave_minerals(&mut s.commands, built.nodes, stores, (&s.taken, root));
    s.commands.entity(root).insert(Cavern(built.plan));
    LoadedCave {
        root,
        entry_planet: built.entry_planet,
    }
}

/// Despawns caves past [`STREAM_OUT_M`], and the animals living in them with them.
fn prune_distant(commands: &mut Commands, active: &mut ActiveCaves, player_planet: DVec3) {
    active.loaded.retain(|_, cave| {
        let far = cave.entry_planet.distance(player_planet) > STREAM_OUT_M;
        if far {
            commands.entity(cave.root).try_despawn();
        }
        !far
    });
}

/// Looks for the caves around `player_planet` on `terrain`, prunes those left behind and starts
/// building the new ones.
fn rescan(s: &mut CaveStream, terrain: &Terrain, player_planet: DVec3) {
    s.active.scanned = Some(player_planet);
    prune_distant(&mut s.commands, &mut s.active, player_planet);
    let chart = terrain.locate(player_planet);
    let portals = portals_near(terrain, Vec2::new(chart.x, chart.z), STREAM_IN_M);
    let near = |p: &CavePortal| {
        let entry = terrain.embed(p.entry_xz.x, p.entry_y, p.entry_xz.y);
        entry.distance(player_planet) <= f64::from(STREAM_IN_M)
    };
    for portal in portals.into_iter().filter(near) {
        let known = s.active.loaded.contains_key(&portal.id);
        if !known && !s.active.building.contains_key(&portal.id) {
            s.active.building.insert(portal.id, start(terrain, portal));
        }
    }
}

/// Streams caves near the local player while on a planet surface, doing no work in space and none
/// while the player stays within [`RESCAN_M`] of the last scan.
pub(super) fn scan_caves(mut s: CaveStream) {
    let Some(anchor) = s.anchor.as_deref().copied() else {
        return;
    };
    let SpaceFrame::Surface(body) = anchor.frame else {
        if s.active.planet.is_some() {
            despawn_all(&mut s.commands, &mut s.active);
        }
        return;
    };
    let local = s.players.iter().find(|(_, id)| **id == PlayerId::LOCAL);
    let (Some(terrain), Some((tf, _))) = (s.terrain.as_deref().cloned(), local) else {
        return;
    };
    if s.active.planet != Some(body) {
        despawn_all(&mut s.commands, &mut s.active);
        s.active.planet = Some(body);
    }
    let player_planet = anchor.to_frame(tf.translation);
    if s.active
        .scanned
        .is_none_or(|at| at.distance(player_planet) >= RESCAN_M)
    {
        rescan(&mut s, &terrain, player_planet);
    }
}

/// Puts finished caves in the world: [`SPAWNS_PER_FRAME`] in play, every one at once while the world
/// loads, so a body resumed in a cave finds its floor when play begins.
pub(super) fn finish_caves(mut s: CaveStream, screen: Res<State<Screen>>) {
    let loading = *screen.get() == Screen::Loading;
    for built in take_ready(&mut s.active.building, SPAWNS_PER_FRAME, loading) {
        let id = built.plan.id;
        let cave = spawn_cave(&mut s, built);
        s.active.loaded.insert(id, cave);
        s.active.scanned = None;
    }
}

/// Returns true while a cave is building.
pub(super) fn building(active: Res<ActiveCaves>) -> bool {
    !active.building.is_empty()
}
