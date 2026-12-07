//! The bodies of the giants: a drawn living animal at least [`MULTIPART_LEN`] long, or the largest
//! animal of its planet, carries near the robot one kinematic collider per part, the convex hull of
//! the drawn body that part carries (see [`super::hull`]). Each part is a [`Deck`]: the robot that
//! stands on its back is carried by it, see `super::carry`.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::hull::{hull, rigid, skinned};
use crate::fauna::beast::{Beast, Part};
use crate::fauna::cover::TuftMaterial;
use crate::fauna::skin::{Clad, hide_binds};
use crate::life::Species;
use crate::space::Deck;
use crate::world::ANIMALS;

/// Minimum body length in metres that uses one collider per part instead of one torso capsule.
pub const MULTIPART_LEN: f32 = 4.5;

/// Marks a living part that carries its own body: a kinematic collider shaped as it is drawn, when
/// it draws any, and the deck the robot rides on it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PartBulk;

/// The drawn parts of the animals: their own mesh, if they draw one, and whether they carry their
/// body yet.
type Parts<'w, 's> = Query<'w, 's, (Option<Ref<'static, Mesh3d>>, Has<PartBulk>), With<Part>>;

/// The skins that draw the hides, but the shells of their fur: the robot stands in fur, on the hide.
type Skins<'w, 's> =
    Query<'w, 's, &'static Mesh3d, (Without<Part>, Without<MeshMaterial3d<TuftMaterial>>)>;

/// What the bodies of the giants are made from: the meshes, the parts and the skins, and the points
/// of the drawn body of each part, kept from one giant to the next so they never allocate once warm.
#[derive(SystemParam)]
pub struct Hulls<'w, 's> {
    /// The meshes.
    meshes: Res<'w, Assets<Mesh>>,
    /// The drawn parts.
    parts: Parts<'w, 's>,
    /// The skins of the hides.
    skins: Skins<'w, 's>,
    /// The points of the drawn body of each part of the giant being fitted, in the frame of its part.
    points: Local<'s, Vec<Vec<Vec3>>>,
}

impl Hulls<'_, '_> {
    /// Returns whether the body of the giant drawn as `beast`, in the hide `clad`, must be made
    /// again: a part carries none yet, the hide it wears changed, or a part changed its mesh.
    fn due(&self, beast: &Beast, clad: Option<&Ref<Clad>>) -> bool {
        let fresh = |part: &Entity| {
            let found = self.parts.get(*part);
            found.is_ok_and(|(mesh, has)| !has || mesh.is_some_and(|mesh| mesh.is_changed()))
        };
        clad.is_some_and(|clad| clad.is_changed()) || beast.parts.iter().flatten().any(fresh)
    }

    /// Gathers the drawn body of each part of `beast` of `species` in the frame of that part: the
    /// points of the hide `clad` it carries most, and those of its own mesh.
    fn gather(&mut self, beast: &Beast, clad: Option<&Clad>, species: &Species) {
        let Self {
            meshes,
            parts,
            skins,
            points,
        } = self;
        points.resize_with(beast.parts.len(), Vec::new);
        points.iter_mut().for_each(Vec::clear);
        let binds = hide_binds(species);
        for skin in clad.map_or(&[][..], |clad| &clad.skins[..]) {
            if let Some(mesh) = skins.get(*skin).ok().and_then(|m| meshes.get(&m.0)) {
                skinned(&mut points[..], mesh, &binds);
            }
        }
        for (index, part) in beast.parts.iter().enumerate() {
            let own = part.and_then(|part| parts.get(part).ok()?.0);
            if let (Some(mesh), Some(kept)) =
                (own.and_then(|m| meshes.get(&m.0)), points.get_mut(index))
            {
                rigid(kept, mesh);
            }
        }
    }

    /// Gives each part of `beast` the body gathered for it, keeping the deck of a part that had one,
    /// and takes the collider off a part that draws nothing.
    fn fit(&self, commands: &mut Commands, beast: &Beast) {
        for (part, points) in beast.parts.iter().zip(self.points.iter()) {
            let Some((part, has)) = part.and_then(|p| Some((p, self.parts.get(p).ok()?.1))) else {
                continue;
            };
            let mut part = commands.entity(part);
            if !has {
                part.try_insert(body());
            }
            match hull(points) {
                Some(shape) => part.try_insert(shape),
                None => part.try_remove::<Collider>(),
            };
        }
    }

    /// Takes the bodies off the parts of `beast`.
    fn strip(&self, commands: &mut Commands, beast: &Beast) {
        for &part in beast.parts.iter().flatten() {
            if self.parts.get(part).is_ok_and(|(_, has)| has) {
                commands
                    .entity(part)
                    .try_remove::<(PartBulk, RigidBody, Collider, CollisionLayers, Deck)>();
            }
        }
    }
}

/// Returns the body of a part but its shape: kinematic, on the layer of the animals, a deck.
fn body() -> impl Bundle {
    (
        PartBulk,
        RigidBody::Kinematic,
        CollisionLayers::new(ANIMALS, LayerMask::ALL),
        Deck::default(),
    )
}

/// Gives the parts of the giant drawn as `beast` of `species`, in the hide `clad`, their bodies
/// when it is `near` the robot and they have none or what it draws changed, or takes them away.
pub(super) fn fit_parts(
    commands: &mut Commands,
    (beast, clad, species): (&Beast, Option<Ref<Clad>>, &Species),
    near: bool,
    hulls: &mut Hulls,
) {
    if !near {
        hulls.strip(commands, beast);
    } else if hulls.due(beast, clad.as_ref()) {
        hulls.gather(beast, clad.as_deref(), species);
        hulls.fit(commands, beast);
    }
}
