//! The works: finding the base and building its plan off the main thread, once per world.

use std::sync::Arc;

use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemParam;
use bevy::material::OpaqueRendererMethod;
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, futures_lite::future::poll_once};

use super::base::Base;
use super::block::Block;
use super::door::Hinge;
use super::fixture::Fixture;
use super::glow::{GLOWS, Glow, Mood};
use super::plan::{Plan, plan};
use super::soup::Soup;
use super::tune::PANE_GLOW;
use crate::render::Warm;
use crate::universe::Universe;
use crate::world::{Globe, Planet};

/// The parts of the base, ready to spawn as often as the player comes home.
pub struct Kit {
    /// Mesh of the shell of the habitat and of everything outside.
    pub lit: Handle<Mesh>,
    /// Mesh of the furniture of the rooms.
    pub inside: Handle<Mesh>,
    /// Mesh of the leaf of the door.
    pub leaf: Handle<Mesh>,
    /// Material of the lit meshes.
    pub paint: Handle<StandardMaterial>,
    /// Mesh and material of the panes of the windows.
    pub glass: (Handle<Mesh>, Handle<StandardMaterial>),
    /// Mesh and material of each glowing part, in the order of [`Glow::ALL`].
    pub glows: [(Handle<Mesh>, Handle<StandardMaterial>); GLOWS],
    /// Boxes nothing passes through.
    pub blocks: Vec<Block>,
    /// Where each light that is cast sits.
    pub lamps: Vec<(Glow, Vec3)>,
    /// Where the leaf of the door hangs.
    pub hinge: Hinge,
    /// Each fixture drawn in the furniture, its outline mesh and the box the aim lands on, in the
    /// frame of the habitat.
    pub fittings: [(Fixture, Handle<Mesh>, Aabb); 2],
    /// Pose of the habitat in the frame of the base.
    pub habitat: Transform,
}

/// What is being worked out for the base of this world.
#[derive(Resource, Default)]
pub struct Works {
    /// The search for the site, while it runs.
    survey: Option<Task<Base>>,
    /// The drawing of the plan, while it runs.
    drawing: Option<Task<Plan>>,
    /// The finished parts.
    pub kit: Option<Kit>,
}

/// The asset stores the parts go into.
#[derive(SystemParam)]
pub struct Stock<'w> {
    /// Mesh assets.
    meshes: ResMut<'w, Assets<Mesh>>,
    /// Material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

/// Returns the material of the lit mesh: lightly brushed metal coloured by the vertex colours.
fn metal() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.5,
        metallic: 0.25,
        reflectance: 0.5,
        opaque_render_method: OpaqueRendererMethod::Forward,
        ..default()
    }
}

/// Returns the material of the panes: clear glass, all but neutral, which the eye and the light of
/// the sun pass through, glowing with the warm light of the rooms by [`PANE_GLOW`], unexposed as the
/// lamps are, so it shows most at night.
pub(super) fn pane() -> StandardMaterial {
    let room = Glow::Room.color(Mood::default()).to_linear() * PANE_GLOW;
    StandardMaterial {
        base_color: Color::srgba(0.8, 0.82, 0.84, 0.14),
        emissive: room.with_alpha(0.0),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.08,
        reflectance: 0.2,
        ..default()
    }
}

/// Returns the unlit material of `glow`, which shows its base colour as it is and so can bloom.
fn unlit(glow: Glow) -> StandardMaterial {
    StandardMaterial {
        base_color: glow.color(Mood::default()),
        unlit: true,
        opaque_render_method: OpaqueRendererMethod::Forward,
        ..default()
    }
}

impl Stock<'_> {
    /// Stores the meshes and the materials of `plan` and returns the kit that names them.
    fn kit(&mut self, plan: Plan) -> Kit {
        let mut glows = plan.glows.into_iter().zip(Glow::ALL);
        Kit {
            lit: self.meshes.add(plan.lit),
            inside: self.meshes.add(plan.inside),
            leaf: self.meshes.add(plan.leaf),
            paint: self.materials.add(metal()),
            glass: (self.meshes.add(plan.glass), self.materials.add(pane())),
            glows: std::array::from_fn(|_| {
                let (mesh, glow) = glows.next().expect("one mesh per glow");
                (self.meshes.add(mesh), self.materials.add(unlit(glow)))
            }),
            blocks: plan.blocks,
            lamps: plan.lamps,
            hinge: plan.hinge,
            fittings: plan.fittings.map(|fitting| {
                let (lo, hi) = fitting.aim;
                let mesh = self.meshes.add(fitting.mesh);
                (fitting.kind, mesh, Aabb::from_min_max(lo, hi))
            }),
            habitat: Transform::from_matrix(Mat4::from(plan.habitat)),
        }
    }
}

/// Hands the three materials of the base and its vertex layout to the pipeline warm-up, so they
/// are ready whenever the base is spawned, before or after the warm-up ran.
pub fn warm(mut warm: ResMut<Warm>, mut stock: Stock) {
    let mut soup = Soup::default();
    soup.slab(Vec3::ZERO, Vec3::ONE, [1.0; 3]);
    let mesh = stock.meshes.add(soup.into_mesh());
    warm.add(mesh.clone(), stock.materials.add(metal()));
    warm.add(mesh.clone(), stock.materials.add(pane()));
    warm.add(mesh, stock.materials.add(unlit(Glow::ALL[0])));
}

/// Finds the base of the world in a task and inserts it once found, on the globe of the streamed planet
/// when it is the home one, so its drainage grid is built once for the session. Runs while the world has
/// no base: the world may also insert one itself when it begins.
pub fn locate(
    mut commands: Commands,
    universe: Res<Universe>,
    planet: Option<Res<Planet>>,
    mut works: ResMut<Works>,
) {
    if let Some(task) = works.survey.as_mut() {
        if let Some(base) = block_on(poll_once(task)) {
            commands.insert_resource(base);
            works.survey = None;
        }
        return;
    }
    let home = universe.home();
    let shared = planet.filter(|planet| planet.body == home);
    let globe = shared.map_or_else(
        || Arc::new(Globe::of(&universe.planet(home))),
        |planet| planet.globe.clone(),
    );
    let search = async move { Base::on(&globe, home) };
    works.survey = Some(AsyncComputeTaskPool::get().spawn(search));
}

/// Draws the plan of the base in a task while its planet is the streamed one, and stores the
/// finished parts. Does nothing once the kit exists.
pub fn prepare(
    base: Res<Base>,
    planet: Option<Res<Planet>>,
    mut works: ResMut<Works>,
    mut stock: Stock,
) {
    if works.kit.is_some() {
        return;
    }
    if let Some(task) = works.drawing.as_mut() {
        if let Some(plan) = block_on(poll_once(task)) {
            works.kit = Some(stock.kit(plan));
            works.drawing = None;
        }
        return;
    }
    if let Some(planet) = planet.filter(|planet| planet.body == base.body) {
        let (globe, base) = (planet.globe.clone(), *base);
        let drawing = async move { plan(&base.lot(&globe)) };
        works.drawing = Some(AsyncComputeTaskPool::get().spawn(drawing));
    }
}
