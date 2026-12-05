//! The hides of the drawn animals: one continuous skin per species, grown off the main thread from
//! `life::body::hide` and skinned to the part entities as Bevy joints, so it bends with whatever pose
//! the walk, the attacks or a fall give the parts. The parts keep their `Transform`, their `Part`
//! mark and a box of their plain shape, so every hit still finds them.
//!
//! A hide has no texture. Each of its points carries where it sits in the pattern of its covering
//! (`lay`), which the hide material draws as locks of fur, scales, folds or growth rings, and a
//! near hide with fur wears shells of it (`tufts`) that break its outline.

mod dress;
mod heads;
mod hides;
mod lay;
mod mesh;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_heads;
#[cfg(test)]
mod tests_lay;
#[cfg(test)]
mod tests_tufts;
mod tufts;
mod tune;
mod warp;
mod wear;
mod whole;

use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

pub use self::whole::{Cut, hide_binds, hide_meshes};
use super::beast::Beast;
use super::cover::{HideMaterial, TuftMaterial};
use super::detail::{Finery, Stores};
use super::looks::Looks;
use super::tune::SCAN;
use crate::life::Life;
use crate::screens::playing;
use crate::world::Terrain;

/// The planet seed and its life.
type Here<'a> = (u64, &'a Life);

/// An animal: its root, its state and what it wears now.
type Wearer<'a> = (Entity, &'a Beast, Option<&'a Clad>);

/// What dressing an animal reads and adds to.
#[derive(SystemParam)]
struct Kit<'w> {
    /// The far looks and the materials of the parts.
    looks: ResMut<'w, Looks>,
    /// The near looks of the parts.
    finery: ResMut<'w, Finery>,
    /// The hides.
    hides: ResMut<'w, hides::Hides>,
    /// The meshes, materials and images.
    stores: Stores<'w>,
    /// The materials of the hides.
    pelts: ResMut<'w, Assets<HideMaterial>>,
    /// The materials of the shells of fur.
    furs: ResMut<'w, Assets<TuftMaterial>>,
    /// The inverse bind poses.
    binds: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    /// The planet, with its life.
    terrain: Res<'w, Terrain>,
}

/// Marks a drawn animal that wears its hide, and what it wears.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Clad {
    /// The child entities that draw the hide, one per covering.
    pub skins: Vec<Entity>,
    /// True when it wears its near hide.
    pub near: bool,
    /// The part entities the hide was skinned to, in part order.
    pub joints: Vec<Option<Entity>>,
    /// The parts the hide draws, one bit per part index.
    pub parts: u64,
}

/// Registers the hides: twice a second, after the near looks, animals whose hide is grown wear it
/// for their distance; every frame an animal in its hide that lost a part the hide draws takes its
/// part meshes back. Both run in play on a living planet with drawn animals, where meshes, images
/// and bind poses can be added.
pub(super) fn plugin(app: &mut App) {
    let dress = wear::wear
        .after(super::detail::refine)
        .run_if(on_timer(Duration::from_secs_f32(SCAN)));
    let cut = wear::cut.run_if(any_with_component::<Clad>);
    app.init_resource::<hides::Hides>().add_systems(
        Update,
        (dress, cut)
            .run_if(playing)
            .run_if(super::gate::living)
            .run_if(any_with_component::<Beast>)
            .run_if(resource_exists::<Assets<Mesh>>)
            .run_if(resource_exists::<Assets<Image>>)
            .run_if(resource_exists::<Assets<HideMaterial>>)
            .run_if(resource_exists::<Assets<TuftMaterial>>)
            .run_if(resource_exists::<Assets<SkinnedMeshInverseBindposes>>),
    );
    crate::render::warm_material::<HideMaterial>(app);
    crate::render::warm_material::<TuftMaterial>(app);
}
