//! Tests of the warm-up of the coverings: every covering is drawn on a skinned speck in its hide
//! material and on a rigid speck in its plain material, whole and fading, and the rigid speck must
//! select the pipeline a real part and a real trim select, so it must carry their vertex layout.

use bevy::camera::visibility::VisibilityRange;
use bevy::mesh::MeshVertexAttributeId;
use bevy::prelude::*;

use super::pelt::hide;
use super::warm::part_triangle;
use super::{HideMaterial, TuftMaterial, material};
use crate::fauna::mesh::{fine_mesh, hide_meshes};
use crate::fauna::rig::planet;
use crate::life::body::fine::Cover;
use crate::render::Warm;

/// What tells two plain materials apart in a pipeline key and on screen: the cut, a texture, and
/// the finish.
type Plain = (AlphaMode, bool, [f32; 4]);

/// Returns what tells the plain material `m` apart.
fn plain_key(m: &StandardMaterial) -> Plain {
    let finish = [
        m.perceptual_roughness,
        m.reflectance,
        m.clearcoat,
        m.diffuse_transmission,
    ];
    (m.alpha_mode, m.base_color_texture.is_some(), finish)
}

/// Returns what tells the hide material `m` apart: its plain part and its look.
fn hide_key(m: &HideMaterial) -> (Plain, Vec4) {
    (plain_key(&m.base), m.extension.look)
}

/// Returns an app with the warm-up of the coverings after its first frame, every
/// spawner of the warm-up spawned on an entity of its own.
fn warmed() -> App {
    let mut app = App::new();
    app.init_resource::<Warm>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<HideMaterial>>()
        .init_resource::<Assets<TuftMaterial>>();
    super::warm::plugin(&mut app);
    app.update();
    let warm = app
        .world_mut()
        .remove_resource::<Warm>()
        .expect("a warm-up");
    warm.spawn_each(app.world_mut());
    app
}

/// Returns what tells apart the hide material of each speck of `world`, checking that each speck
/// mesh carries joints.
fn hides(world: &mut World) -> Vec<(Plain, Vec4)> {
    let mut hides = world.query::<(&Mesh3d, &MeshMaterial3d<HideMaterial>)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let pelts = world.resource::<Assets<HideMaterial>>();
    hides
        .iter(world)
        .map(|(mesh, pelt)| {
            let mesh = meshes.get(&mesh.0).expect("the speck mesh");
            assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX));
            hide_key(pelts.get(&pelt.0).expect("the hide material"))
        })
        .collect()
}

/// Returns what tells apart the plain material of each speck of `world`, and whether it fades.
fn rigid(world: &mut World) -> Vec<(Plain, bool)> {
    let mut parts = world.query::<(&MeshMaterial3d<StandardMaterial>, Has<VisibilityRange>)>();
    let paints = world.resource::<Assets<StandardMaterial>>();
    parts
        .iter(world)
        .map(|(paint, fading)| (plain_key(paints.get(&paint.0).expect("a paint")), fading))
        .collect()
}

/// Every covering is drawn in its hide material on a mesh with joints, the shells of fur once,
/// and every covering in its plain material on a rigid speck, whole and halfway through a fade, as
/// the trims of a head: each is a pipeline a near animal selects.
#[test]
fn every_covering_is_warmed() {
    let mut app = warmed();
    let world = app.world_mut();
    let (drawn, rigid) = (hides(world), rigid(world));
    let mut images = Assets::<Image>::default();
    for cover in Cover::ALL {
        assert!(drawn.contains(&hide_key(&hide(cover))), "{cover:?}");
        let key = plain_key(&material(cover, &mut images));
        assert!(rigid.contains(&(key, false)), "{cover:?}");
        assert!(rigid.contains(&(key, true)), "{cover:?} fading");
    }
    let mut furs = world.query::<&MeshMaterial3d<TuftMaterial>>();
    assert_eq!(furs.iter(world).count(), 1);
}

/// Returns the vertex attributes of `mesh`, in the order the renderer lays them out.
fn layout(mesh: &Mesh) -> Vec<MeshVertexAttributeId> {
    mesh.attributes()
        .map(|(attribute, _)| attribute.id)
        .collect()
}

/// Every near part and every trim of the animals of the test planet has the vertex layout of the
/// rigid speck the warm-up draws the plain materials on.
#[test]
fn the_rigid_speck_has_the_layout_of_every_part_and_trim() {
    let (_, _, life) = planet(true);
    let life = life.expect("the test planet is alive");
    let speck = layout(&part_triangle());
    let mut seen = 0;
    for species in life.species.iter().filter(|s| !s.body.parts.is_empty()) {
        let parts = (0..species.body.parts.len()).filter_map(|part| fine_mesh(species, part));
        let cut = hide_meshes(species).unwrap_or_default();
        let trims = cut.trims.into_iter().map(|(_, mesh, _)| mesh);
        for mesh in parts.chain(trims) {
            assert_eq!(layout(&mesh), speck, "{}", species.name);
            seen += 1;
        }
    }
    assert!(seen > 0, "no part was drawn");
}
