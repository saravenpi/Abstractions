//! The regions of the streamed planet brought to life around the player: their bricks, the meshes and
//! colliders drawn for them, and the work still running off the main thread.

use std::collections::HashMap;
use std::sync::Arc;

use avian3d::prelude::*;
use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::futures_lite::future::poll_once;
use bevy::tasks::{Task, block_on};

use super::contour::contour;
use super::crystal::Crystal;
use super::embed::{Shape, Site, shape};
use super::key::{RegionKey, locate};
use super::live::Live;
use super::region::{Region, holds};
use super::store::Vox;
use super::tune::BRICK;
use super::view::View;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::chunks::Chunks;

/// The surfaces of bricks built off the main thread: none for a brick without one.
pub type Shapes = Vec<(IVec3, Option<Shape>)>;

/// Work on a region running off the main thread.
pub enum Job {
    /// A region brought to life with every brick of its footprint meshed.
    Warm(RegionKey, Task<(Live, Shapes)>),
    /// Bricks of a living region meshed again, from its log when it held this many ops.
    Mesh(RegionKey, usize, Task<Shapes>),
}

/// What a finished job gave.
pub enum Landed {
    /// A region brought to life.
    Warm(RegionKey, Box<Live>, Shapes),
    /// Bricks meshed again, from the log when it held this many ops.
    Mesh(RegionKey, usize, Shapes),
}

impl Job {
    /// Returns the region the job works on.
    pub fn key(&self) -> RegionKey {
        match self {
            Job::Warm(key, _) | Job::Mesh(key, _, _) => *key,
        }
    }

    /// Returns what the job gave once it is done, else the job again.
    pub fn poll(mut self) -> Result<Landed, Job> {
        let landed = match &mut self {
            Job::Warm(key, task) => block_on(poll_once(task))
                .map(|(live, shapes)| Landed::Warm(*key, Box::new(live), shapes)),
            Job::Mesh(key, applied, task) => {
                block_on(poll_once(task)).map(|shapes| Landed::Mesh(*key, *applied, shapes))
            }
        };
        landed.ok_or(self)
    }
}

/// The bricks of a region drawn in the world.
#[derive(Default)]
pub struct Shown {
    /// The chunk entity they hang from.
    pub host: Option<Entity>,
    /// Whether that chunk draws its finest mesh, the only one cut for them.
    pub near: bool,
    /// The mesh and the collider of each brick with a surface.
    pub drawn: HashMap<IVec3, (Handle<Mesh>, Collider)>,
    /// The entity of each brick drawn.
    pub entities: HashMap<IVec3, Entity>,
    /// How many ops the log held when each brick was last meshed.
    pub fresh: HashMap<IVec3, usize>,
    /// The crystals that stick out of each brick, quarried or not.
    pub crystals: HashMap<IVec3, Vec<Crystal>>,
    /// The entities of the crystals of each brick, children of its entity.
    pub sprouts: HashMap<IVec3, Vec<Entity>>,
}

impl Shown {
    /// Returns true when a mesh of brick `brick` made from a log of `applied` ops is not older than
    /// the one drawn, and notes it as the one drawn.
    pub fn newer(&mut self, brick: IVec3, applied: usize) -> bool {
        let last = self.fresh.entry(brick).or_default();
        let newer = applied >= *last;
        *last = applied.max(*last);
        newer
    }
}

/// The living regions of the streamed planet.
#[derive(Resource, Default)]
pub struct Lit {
    /// The planet.
    pub(super) body: Option<BodyId>,
    /// Its leaf level and sea level radius.
    pub(super) scale: (u8, f64),
    /// Its living regions.
    pub(super) regions: HashMap<RegionKey, Live>,
    /// What is drawn of them.
    pub(in crate::world) shown: HashMap<RegionKey, Shown>,
    /// The work running.
    pub(in crate::world) jobs: Vec<Job>,
}

/// Returns the surface of brick `brick` read through `view`, placed at `site`.
pub fn meshed(view: &View, site: &Site, brick: IVec3) -> Option<Shape> {
    shape(&contour(view, brick), site, view)
}

/// Brings region `key` of `body` on `globe` to life at `site` against footprints `feet` of it and the
/// regions around it, and meshes every brick of its footprint.
pub fn warmed(
    globe: &Arc<Globe>,
    body: BodyId,
    (region, feet): (&Region, [u64; 9]),
    site: Site,
) -> (Live, Shapes) {
    let live = Live::warm(globe, body, (region, feet), site);
    let drawn = live
        .bricks
        .keys()
        .filter(|brick| holds(live.foot, brick.xz()));
    let shapes = drawn.map(|brick| (*brick, meshed(&live.view(*brick), &live.site, *brick)));
    let shapes = shapes.collect();
    (live, shapes)
}

impl Lit {
    /// Forgets every region and starts over on planet `body` of leaf level and radius `scale`.
    pub(super) fn reset(&mut self, body: BodyId, scale: (u8, f64)) {
        *self = Self {
            body: Some(body),
            scale,
            ..default()
        };
    }

    /// Returns true when planet position `pos` lies in the air of a living region: a body there stands
    /// in a dug hole, under the height the planet gives, and is not lost.
    pub fn air(&self, pos: DVec3) -> bool {
        if self.regions.is_empty() {
            return false;
        }
        let (key, local) = locate(pos, self.scale);
        let p = local.round().as_ivec3();
        let column = p.xz().div_euclid(IVec2::splat(BRICK));
        let live = self.regions.get(&key);
        live.is_some_and(|live| holds(live.foot, column) && live.point(p).0 >= 0)
    }

    /// Returns how many regions live, how many are drawn, how many jobs run and how many brick
    /// entities stand: what a probe logs.
    pub fn census(&self) -> [usize; 4] {
        let bricks = self.shown.values().map(|shown| shown.entities.len()).sum();
        [
            self.regions.len(),
            self.shown.len(),
            self.jobs.len(),
            bricks,
        ]
    }

    /// Returns true while work runs off the main thread.
    pub(super) fn busy(&self) -> bool {
        !self.jobs.is_empty()
    }

    /// Returns true while no vox job runs and every dug region whose chunk is loaded has a host.
    pub fn ready_for(&self, vox: &Vox, body: BodyId, chunks: &Chunks, leaf: u8) -> bool {
        !self.busy()
            && vox
                .regions(body)
                .filter(|(key, _)| chunks.leaf(key.id(leaf)).is_some())
                .all(|(key, _)| {
                    self.shown
                        .get(key)
                        .is_some_and(|shown| shown.host.is_some())
                })
    }
}

/// Returns the surfaces of `views`, each placed at `site`.
pub fn mesh_all(views: &[(IVec3, View)], site: &Site) -> Shapes {
    views
        .iter()
        .map(|(brick, view)| (*brick, meshed(view, site, *brick)))
        .collect()
}
