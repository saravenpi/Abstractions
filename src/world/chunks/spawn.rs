//! Main thread side of chunk streaming: turns finished chunk data into entities.

use avian3d::prelude::*;
use bevy::camera::visibility::NoAutoAabb;
use bevy::ecs::system::SystemParam;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;

use super::blend::{Blend, Shaped, opening};
use super::budget::{Budget, COVERED, Shares};
use super::build::{ChunkData, NodeData};
use super::detail::Detail;
use super::dither::Shadowless;
use super::morph::as_parent;
use super::nodes::Node;
use super::place::{Sited, pose};
use super::plan::Loaded;
use super::reach::Reach;
use super::turf::Turf;
use crate::screens::Screen;
use crate::space::Placed;
use crate::world::digs::Digs;
use crate::world::focus::Frames;
use crate::world::globe::ChunkId;
use crate::world::mesh::{Frame, Rings, leaf_coord};
use crate::world::props::{Cover, PropAssets, Stone, spawn_props};
use crate::world::rocks::Taken;
use crate::world::trees::Felled;
use crate::world::vox::Vox;
use crate::world::{CHUNK_SIZE, GROUND, Planet, Terrain, WorldReady};

/// Meshes, the shared material and terrain, for spawning and refining chunks.
#[derive(SystemParam)]
pub struct Spawner<'w> {
    pub(super) assets: Res<'w, PropAssets>,
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    pub(super) terrain: Res<'w, Terrain>,
    pub(super) ready: Res<'w, WorldReady>,
    reach: Option<Res<'w, Reach>>,
    budget: Option<Res<'w, Budget>>,
    frames: Frames<'w>,
    pub(super) taken: Option<Res<'w, Taken>>,
    pub(super) felled: Option<Res<'w, Felled>>,
    pub(super) digs: Option<Res<'w, Digs>>,
    pub(super) vox: Option<Res<'w, Vox>>,
    pub(super) planet: Option<Res<'w, Planet>>,
}

impl Spawner<'_> {
    /// Returns what the render distance setting asks of the streamer.
    pub fn reach(&self) -> Reach {
        self.reach.as_deref().copied().unwrap_or(Reach::of(None))
    }

    /// Returns the terrain levels by ring on the streamed planet.
    pub fn rings(&self) -> Rings {
        self.reach().levels(self.terrain.globe())
    }

    /// Returns the milliseconds this frame may spend on each kind of streamed work.
    pub fn shares(&self) -> Shares {
        self.budget.as_ref().map_or(COVERED, |budget| budget.0)
    }

    /// Returns the view node `id` is built in: the chart of its face, rooted on the block that holds its low
    /// corner. It depends on the node alone, not on where the shared view is rooted, so a chunk comes out
    /// the same whenever it is built, and its chart positions stay small on a planet of any size.
    pub fn view(&self, id: ChunkId) -> Terrain {
        let globe = self.terrain.globe();
        let face = Terrain::on(globe.clone(), globe.face_chart(id.face));
        face.home(leaf_coord(&face, id), CHUNK_SIZE).view
    }

    /// Returns the pose components of an entity whose local coordinates are those of `frame`:
    /// on the planet, in the anchor frame and, from the current anchor, in render space.
    pub fn sited(&self, frame: Frame) -> (Sited, Placed, Transform) {
        let sited = Sited::from(frame);
        let fallback = (
            Placed {
                pos: sited.pos,
                rot: sited.rot,
            },
            Transform::default(),
        );
        let link = self.frames.link();
        let (placed, transform) =
            link.map_or(fallback, |(anchor, link)| pose(&anchor, &link, &sited));
        (sited, placed, transform)
    }

    /// Spawns the terrain entity of a detail chunk around the first mesh of `shaped`, stored in
    /// `frame`, and returns it with the blend it starts, see [`super::blend`]. It stays hidden and
    /// shadowless until the draw cut and horizon passes show it.
    fn terrain(
        &mut self,
        commands: &mut Commands,
        frame: Frame,
        shaped: Shaped,
    ) -> (Entity, Option<Blend>) {
        let (mesh, aabb, blend) = opening(&mut self.meshes, shaped, true);
        let material = self.assets.material.clone();
        let bundle = (Mesh3d(mesh), MeshMaterial3d(material), self.sited(frame));
        let hidden = (
            Visibility::Hidden,
            DespawnOnEnter(Screen::Title),
            NotShadowCaster,
            NotShadowReceiver,
            Shadowless,
        );
        let layers = CollisionLayers::new(GROUND, LayerMask::ALL);
        crate::debug::bump(commands, |counters| counters.chunks += 1);
        let mut entity = commands.spawn((bundle, RigidBody::Static, layers, hidden));
        if let Some(aabb) = aabb {
            entity.insert((aabb, NoAutoAabb));
        }
        if let Some(blend) = &blend {
            entity.insert(blend.weights());
        }
        (entity.id(), blend)
    }

    /// Spawns the hidden entity of a coarse node, or of the far planet, around its mesh. It starts
    /// shadowless until the horizon pass sees whether it lies within shadow reach, see [`Shadowless`].
    /// A mesh that morphs starts in the shape of its parent, which is what it replaces on the screen.
    pub fn coarse(&mut self, commands: &mut Commands, data: NodeData) -> Node {
        let mesh = self.meshes.add(data.mesh);
        let material = MeshMaterial3d(self.assets.material.clone());
        let bundle = (Mesh3d(mesh), material, self.sited(data.frame));
        let hidden = (
            Visibility::Hidden,
            DespawnOnEnter(Screen::Title),
            NotShadowCaster,
            NotShadowReceiver,
            Shadowless,
        );
        let mut entity = commands.spawn((bundle, hidden));
        if let Some(aabb) = data.aabb {
            entity.insert((aabb, NoAutoAabb));
        }
        if data.morphs {
            entity.insert(as_parent());
        }
        Node {
            entity: entity.id(),
            visible: false,
            bounds: data.bounds,
            beyond: false,
            shadowless: true,
            morph: data.morphs.then_some(1.0),
            relief: data.relief,
        }
    }
}

/// Spawns the entities of one finished chunk and returns what is needed to attach its colliders later.
/// A chunk finer than its leaf node starts in the shape of that node, see [`super::blend`].
/// Everything in `data` already is in the frame of the chunk: nothing is moved or measured here.
pub fn spawn_chunk(commands: &mut Commands, spawner: &mut Spawner, data: ChunkData) -> Loaded {
    let center = data.frame.origin;
    let (entity, blend) = spawner.terrain(commands, data.frame, data.shaped);
    commands.entity(entity).insert(data.canopy);
    let material = spawner.assets.material.clone();
    let cover = Cover {
        props: data.props.map(|m| spawner.meshes.add(m)),
        grass: data.grass.map(|m| spawner.meshes.add(m)),
    };
    let [props, grass] = spawn_props(commands, entity, &material, cover);
    let stones = data.stone_bodies.is_some().then(|| {
        let mut child = Entity::PLACEHOLDER;
        commands.entity(entity).with_children(|c| {
            child = c.spawn((Transform::default(), Stone)).id();
        });
        child
    });
    Loaded {
        entity,
        props,
        stones,
        heights: data.heights,
        bodies: data.bodies,
        stone_bodies: data.stone_bodies,
        solid: false,
        shown: false,
        detail: Detail::new(data.lod, Turf::new(grass, data.turfed), blend),
        stand: data.stand,
        center,
        shadowless: true,
    }
}
