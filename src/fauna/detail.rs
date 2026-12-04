//! The near look of the animals: a drawn animal within its near distance of the robot trades the
//! plain meshes of its parts for their near skins, with the material of the covering of each part, and
//! takes the plain ones back when it goes. Far animals cost what they did.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;

use super::beast::Beast;
use super::cover::{Covers, HideMaterial, TuftMaterial};
use super::glow::lit;
use super::looks::Looks;
use super::mesh::{bare_mesh, fine_mesh};
use super::skin::Clad;
use super::tune::{FINE_NEAR, FINE_PER_LENGTH, FINE_SLACK, SCAN};
use crate::life::body::fine::{Cover, wear};
use crate::life::{Life, Species};
use crate::player::Player;
use crate::screens::playing;
use crate::space::Anchor;
use crate::world::Terrain;

/// Marks a drawn animal whose parts wear their near skins.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Refined;

/// The mesh and the material of one part, nothing for a part that is not drawn.
pub(super) type Dress = Option<(Handle<Mesh>, Handle<StandardMaterial>)>;

/// The stores the near looks are added to.
pub(super) type Stores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<Image>>,
);

/// The near looks of the species of one planet, made the first time an animal of a species comes near.
#[derive(Resource, Default)]
pub struct Finery {
    /// Seed of the planet the looks were made for.
    planet: u64,
    /// The materials of the coverings.
    covers: Covers,
    /// Near looks by species index, then part index, made once.
    species: Vec<Option<Vec<Dress>>>,
}

impl Finery {
    /// Returns the near look of each part of species `index` of `life` on the planet of seed
    /// `planet`, made the first time; looks of another planet are dropped first. A glowing part keeps
    /// its material of `plain`, the materials the parts are drawn with from afar, and grows no
    /// shells of fur, which that material could not cut into clumps.
    pub(super) fn dress(
        &mut self,
        (planet, life): (u64, &Life),
        index: u16,
        plain: &[Handle<StandardMaterial>],
        stores: &mut Stores,
    ) -> &[Dress] {
        if self.planet != planet || self.species.len() != life.species.len() {
            self.planet = planet;
            self.species = vec![None; life.species.len()];
        }
        let (Some(slot), Some(species)) = (
            self.species.get_mut(usize::from(index)),
            life.species.get(usize::from(index)),
        ) else {
            return &[];
        };
        let covers = &mut self.covers;
        slot.get_or_insert_with(|| {
            let glows = lit(species);
            (0..species.body.parts.len())
                .map(|part| {
                    let cover = wear(species, part)?;
                    let lamp = glowing(species, &glows, part) && cover != Cover::Eye;
                    let lamp = lamp && part < plain.len();
                    let mesh = if lamp { bare_mesh } else { fine_mesh };
                    let skin = match plain.get(part) {
                        Some(plain) if lamp => plain.clone(),
                        _ => covers.paint(cover, (&mut *stores.2, &mut *stores.1)),
                    };
                    Some((stores.0.add(mesh(species, part)?), skin))
                })
                .collect()
        })
    }
}

impl Finery {
    /// Returns the material of a hide in `cover`, made the first time in `hides`.
    pub(super) fn hide(
        &mut self,
        cover: Cover,
        hides: &mut Assets<HideMaterial>,
    ) -> Handle<HideMaterial> {
        self.covers.hide(cover, hides)
    }

    /// Returns the material of the shells of fur over a hide, made the first time in `tufts`.
    pub(super) fn tufts(&mut self, tufts: &mut Assets<TuftMaterial>) -> Handle<TuftMaterial> {
        self.covers.tufts(tufts)
    }
}

/// Returns true when part `part` of `species` glows, `glows` telling which of its parts would.
fn glowing(species: &Species, glows: &[bool], part: usize) -> bool {
    species.glow.is_some() && glows.get(part).copied().unwrap_or(false)
}

/// Returns whether an animal `length` metres long, `metres` from the robot, should change its look:
/// to its near skins when it comes within its near distance, back to its plain meshes when it goes
/// past that distance and the slack, and nothing while `fine` already says what it should wear.
pub fn turns(metres: f64, length: f32, fine: bool) -> Option<bool> {
    let near = f64::from(FINE_NEAR + FINE_PER_LENGTH * length);
    match fine {
        false if metres < near => Some(true),
        true if metres > near * f64::from(FINE_SLACK) => Some(false),
        _ => None,
    }
}

/// Gives each drawn part of `beast` its mesh and its material of `looks`, in the order of the parts.
pub(super) fn put(commands: &mut Commands, beast: &Beast, looks: impl Iterator<Item = Dress>) {
    for (part, look) in beast.parts.iter().zip(looks) {
        if let (Some(part), Some((mesh, skin))) = (part, look) {
            commands
                .entity(*part)
                .try_insert((Mesh3d(mesh), MeshMaterial3d(skin)));
        }
    }
}

/// Dresses every drawn animal that wears no hide for its distance from the robot: its near skins
/// within its near distance, its plain meshes past it. An animal in its hide is dressed by `skin`.
pub fn refine(
    mut commands: Commands,
    (terrain, anchor): (Res<Terrain>, Res<Anchor>),
    robot: Query<&Transform, With<Player>>,
    beasts: Query<(Entity, &Beast, Has<Refined>), Without<Clad>>,
    (mut looks, mut finery, mut stores): (ResMut<Looks>, ResMut<Finery>, Stores),
) {
    let globe = terrain.globe().clone();
    let (Some(life), Ok(robot)) = (globe.life(), robot.single()) else {
        return;
    };
    let (robot, planet) = (anchor.to_frame(robot.translation), globe.seed());
    for (entity, beast, fine) in &beasts {
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let metres = beast.spot.planet(beast.motion.root.at).distance(robot);
        let Some(near) = turns(metres, species.body.length, fine) else {
            continue;
        };
        let plain = looks.paints((life, beast.index), &mut stores.1);
        if near {
            let dress = finery.dress((planet, life), beast.index, &plain, &mut stores);
            put(&mut commands, beast, dress.iter().cloned());
            commands.entity(entity).try_insert(Refined);
        } else {
            let meshes = (&mut *stores.0, &mut *stores.1);
            let meshes = looks.parts((planet, life), beast.index, meshes).to_vec();
            let far = meshes.into_iter().zip(plain);
            put(
                &mut commands,
                beast,
                far.map(|(mesh, skin)| Some((mesh?, skin))),
            );
            commands.entity(entity).try_remove::<Refined>();
        }
    }
}

/// Registers the near looks: twice a second in play on a living planet with drawn animals, after the
/// walk moved them, where there are meshes and images to add to.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Finery>().add_systems(
        Update,
        refine
            .after(super::walk::walk)
            .run_if(on_timer(Duration::from_secs_f32(SCAN)))
            .run_if(playing)
            .run_if(super::gate::living)
            .run_if(any_with_component::<Beast>)
            .run_if(resource_exists::<Assets<Mesh>>)
            .run_if(resource_exists::<Assets<Image>>),
    );
}
