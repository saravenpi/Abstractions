//! Streaming caves around the local player. A scan looks for the portals near the player only once
//! it has moved [`RESCAN_M`] metres, and builds nothing itself: each new cave is built in a task, see
//! [`super::build`], and put in the world [`SPAWNS_PER_FRAME`] at a time once done.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::build::{Built, start, take_ready};
use super::plan::portals_near;
use super::tune::{RESCAN_M, SPAWNS_PER_FRAME};
use super::{ActiveCaves, LoadedCave, fauna, lights, minerals, props};
use crate::player::Player;
use crate::screens::Screen;
use crate::sim::PlayerId;
use crate::space::{Anchor, Frame as SpaceFrame, Placed};
use crate::world::rocks::Taken;
use crate::world::{NOT_ANIMALS, Terrain};

/// Distance in metres within which a cave streams in.
const STREAM_IN_M: f32 = 160.0;

/// Distance in metres past which a loaded cave despawns.
const STREAM_OUT_M: f64 = 190.0;

/// Distance in metres within which cave fauna spawn on living worlds.
const FAUNA_IN_M: f64 = 150.0;

/// Distance in metres past which cave fauna despawn.
const FAUNA_OUT_M: f64 = 180.0;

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
}

/// Despawns all loaded caves, drops the caves still building and clears the active map.
fn despawn_all(commands: &mut Commands, active: &mut ActiveCaves) {
    for (_, cave) in active.loaded.drain() {
        for critter in cave.fauna {
            commands.entity(critter).try_despawn();
        }
        commands.entity(cave.root).try_despawn();
    }
    active.building.clear();
    active.planet = None;
    active.scanned = None;
}

/// Puts the built cave `built` in the world: its root, its shell and collider, its flora, its three
/// lights and its mineral nodes. No geometry is made here.
fn spawn_cave(s: &mut CaveStream, built: Built) -> LoadedCave {
    let (shell_mat, _) = props::shared_materials(&mut s.active, &mut s.materials);
    let (pos, rot) = (built.frame.origin, built.frame.rot);
    let root = (
        Name::new("Cave"),
        Placed { pos, rot },
        Visibility::default(),
    );
    let root = s.commands.spawn((root, DespawnOnEnter(Screen::Title))).id();
    let shell = (Mesh3d(s.meshes.add(built.shell)), MeshMaterial3d(shell_mat));
    let solid = (RigidBody::Static, built.collider);
    let layers = CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL);
    s.commands
        .spawn((shell, solid, layers, Transform::default(), ChildOf(root)));
    let flora = Mesh3d(s.meshes.add(built.flora));
    let glow = MeshMaterial3d(s.materials.add(props::glow_material(built.glow)));
    s.commands
        .spawn((flora, glow, Transform::default(), ChildOf(root)));
    lights::spawn_cave_lights(&mut s.commands, &built.plan, root);
    let stores = (&mut *s.meshes, &mut *s.active, &mut *s.materials);
    minerals::spawn_cave_minerals(&mut s.commands, built.nodes, stores, (&s.taken, root));
    LoadedCave {
        root,
        entry_planet: built.entry_planet,
        frame: built.frame,
        fauna: Vec::new(),
        plan: built.plan,
    }
}

/// Despawns caves past [`STREAM_OUT_M`] and cave fauna past [`FAUNA_OUT_M`].
fn prune_distant(commands: &mut Commands, active: &mut ActiveCaves, player_planet: DVec3) {
    active.loaded.retain(|_, cave| {
        let dist = cave.entry_planet.distance(player_planet);
        if dist > FAUNA_OUT_M {
            cave.fauna
                .drain(..)
                .for_each(|e| commands.entity(e).try_despawn());
        }
        if dist > STREAM_OUT_M {
            commands.entity(cave.root).try_despawn();
        }
        dist <= STREAM_OUT_M
    });
}

/// Lazily populates cave fauna for active caves within [`FAUNA_IN_M`] on living planets.
fn populate_fauna(s: &mut CaveStream, terrain: &Terrain, player_planet: DVec3) {
    let Some(life) = terrain.globe().life() else {
        return;
    };
    for cave in s.active.loaded.values_mut() {
        if cave.fauna.is_empty() && cave.entry_planet.distance(player_planet) <= FAUNA_IN_M {
            cave.fauna = fauna::spawn_cave_fauna(
                &mut s.commands,
                &cave.plan,
                &cave.frame,
                life,
                (&mut s.meshes, &mut s.materials),
            );
        }
    }
}

/// Looks for the caves around `player_planet` on `terrain`, prunes those left behind, starts building
/// the new ones and peoples those near enough.
fn rescan(s: &mut CaveStream, terrain: &Terrain, player_planet: DVec3) {
    s.active.scanned = Some(player_planet);
    prune_distant(&mut s.commands, &mut s.active, player_planet);
    let chart = terrain.locate(player_planet);
    for portal in portals_near(terrain, Vec2::new(chart.x, chart.z), STREAM_IN_M) {
        let known = s.active.loaded.contains_key(&portal.id);
        if !known && !s.active.building.contains_key(&portal.id) {
            s.active.building.insert(portal.id, start(terrain, portal));
        }
    }
    populate_fauna(s, terrain, player_planet);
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
/// loads, so a body resumed in a cave finds its floor when play begins. The next scan then peoples
/// them.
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
