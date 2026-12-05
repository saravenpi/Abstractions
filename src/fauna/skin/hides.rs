//! The hides of the species of one planet: grown off the main thread the first time an animal of a
//! species asks, near and far apart, kept as meshes shared by every individual. Until its hide is
//! grown, an animal keeps the meshes of its parts.

use bevy::mesh::PrimitiveTopology;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use bevy::tasks::{
    AsyncComputeTaskPool, Task, TaskPool, block_on, futures_lite::future::poll_once,
};

use super::mesh::binds;
use super::whole::{Cut, cut};
use crate::fauna::glow::lit;
use crate::life::body::fine::Cover;
use crate::life::body::hide::{Grain, Hide, grow};
use crate::life::{Life, Species};

/// The trims of a grown hide: for each the index of its part, its rigid mesh and the covering of the
/// part.
pub type Trims = Vec<(usize, Handle<Mesh>, Cover)>;

/// A grown hide as it is drawn: one skinned mesh per covering, the shells of its fur, and the
/// parts it draws, one bit per part index.
#[derive(Debug, Clone, PartialEq)]
pub struct Worn {
    /// The skinned meshes, each with the covering its material is made for.
    pub pieces: Vec<(Handle<Mesh>, Cover)>,
    /// The shells of its fur, on a near hide with fur.
    pub tufts: Option<Handle<Mesh>>,
    /// The parts it draws.
    pub parts: u64,
    /// The trim of the heads and the jaws a near hide took the surface of: the index of the part,
    /// its rigid mesh and the covering of the part.
    pub trims: Trims,
}

impl Worn {
    /// Returns the hide `cut` as it is drawn, its meshes added to `meshes`.
    fn of(cut: Cut, meshes: &mut Assets<Mesh>) -> Self {
        let pieces = cut.pieces.into_iter();
        let trims = cut.trims.into_iter();
        Self {
            pieces: pieces
                .map(|(mesh, cover)| (meshes.add(mesh), cover))
                .collect(),
            tufts: cut.tufts.map(|mesh| meshes.add(mesh)),
            parts: cut.parts,
            trims: trims
                .map(|(part, mesh, cover)| (part, meshes.add(mesh), cover))
                .collect(),
        }
    }
}

/// Where the hide of one species at one grain stands.
#[derive(Default)]
enum Slot {
    /// No animal asked for it yet.
    #[default]
    Unasked,
    /// A task grows it.
    Growing(Task<Option<Hide>>),
    /// It is grown, or the species grows none.
    Grown(Option<Worn>),
}

/// The hides of one species and the bind poses its joints share.
#[derive(Default)]
struct Kept {
    /// The near hide.
    near: Slot,
    /// The far hide.
    far: Slot,
    /// The inverse bind poses of its parts.
    binds: Option<Handle<SkinnedMeshInverseBindposes>>,
}

/// The hides of the species of one planet.
#[derive(Resource, Default)]
pub struct Hides {
    /// Seed of the planet the hides were grown for.
    planet: u64,
    /// Hides by species index.
    species: Vec<Kept>,
    /// An empty mesh, which a skin names as its silhouette so the outline follows its parts.
    blank: Option<Handle<Mesh>>,
}

impl Hides {
    /// Returns the hide of species `index` of `life` on the planet of seed `planet`, near when `near`
    /// says so: once grown, after a task started the first time it is asked for; nothing while it
    /// grows or for a species that grows none. Hides of another planet are dropped first.
    pub fn worn(
        &mut self,
        (planet, life): (u64, &Life),
        (index, near): (u16, bool),
        meshes: &mut Assets<Mesh>,
    ) -> Option<Worn> {
        if self.planet != planet || self.species.len() != life.species.len() {
            self.planet = planet;
            self.species = (0..life.species.len()).map(|_| Kept::default()).collect();
        }
        let species = life.species.get(usize::from(index))?;
        let kept = self.species.get_mut(usize::from(index))?;
        let (slot, grain) = match near {
            true => (&mut kept.near, Grain::Near),
            false => (&mut kept.far, Grain::Far),
        };
        if matches!(slot, Slot::Unasked) {
            *slot = Slot::Growing(start(species, grain));
        }
        ripen(slot, (species, near), meshes)
    }

    /// Returns the inverse bind poses of the parts of species `index` of `body`, made the first time.
    /// Call [`Hides::worn`] first.
    pub fn binds(
        &mut self,
        (index, species): (u16, &Species),
        assets: &mut Assets<SkinnedMeshInverseBindposes>,
    ) -> Option<Handle<SkinnedMeshInverseBindposes>> {
        let kept = self.species.get_mut(usize::from(index))?;
        let made = kept
            .binds
            .get_or_insert_with(|| assets.add(binds(&species.body.parts)));
        Some(made.clone())
    }

    /// Returns the empty mesh a skin names as its silhouette, made the first time.
    pub fn blank(&mut self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        let empty = || Mesh::new(PrimitiveTopology::TriangleList, default());
        self.blank
            .get_or_insert_with(|| meshes.add(empty()))
            .clone()
    }
}

/// Returns the parts of `species` its hide leaves as rigid pieces for their glow: its glowing parts
/// when only some of its parts glow. A species that glows all over glows in its hide.
fn glowing(species: &Species) -> u64 {
    let glows = lit(species);
    let some = species.glow.is_some() && glows.iter().any(|g| !g);
    let kept = glows
        .iter()
        .enumerate()
        .take(64)
        .filter(|(_, g)| some && **g);
    kept.fold(0u64, |m, (i, _)| m | 1 << i)
}

/// Starts growing the hide of `species` at `grain` on the task pool.
fn start(species: &Species, grain: Grain) -> Task<Option<Hide>> {
    let (own, keep) = (species.clone(), glowing(species));
    let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
    pool.spawn(async move { grow(&own, grain, keep) })
}

/// Returns the hide of `slot` once grown, taking it from its task, cutting it by covering for
/// `species`, with the shells of its fur and the surface of its head and its jaw when `near` says
/// so, but for the parts kept rigid for their glow, and adding its meshes to `meshes` when the task
/// just finished; nothing while it grows.
fn ripen(
    slot: &mut Slot,
    (species, near): (&Species, bool),
    meshes: &mut Assets<Mesh>,
) -> Option<Worn> {
    if let Slot::Growing(task) = slot {
        let grown = block_on(poll_once(task))?;
        let keep = near.then(|| glowing(species));
        let worn = grown.map(|hide| Worn::of(cut(&hide, species, keep), meshes));
        let worn = worn.filter(|w| !w.pieces.is_empty());
        *slot = Slot::Grown(worn);
    }
    match slot {
        Slot::Grown(worn) => worn.clone(),
        _ => None,
    }
}
