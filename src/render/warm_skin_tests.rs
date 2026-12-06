//! Tests of the skinned warm-up specks: each material registered for animal hides is drawn on a
//! mesh bent by a joint, whole and halfway through its fade, with both sets of camera passes.

use bevy::camera::visibility::VisibilityRange;
use bevy::ecs::system::RunSystemOnce;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;

use super::skin::triangle;
use super::{Speck, Warm, Warmed, begin, copy, count};
use crate::render::GameCamera;

/// Returns the skinned specks of `world`: whether each is halfway through its fade, and whether
/// its one joint is itself.
fn skinned(world: &mut World) -> Vec<(bool, bool)> {
    let mut specks = world.query::<(Entity, &SkinnedMesh, Option<&VisibilityRange>)>();
    specks
        .iter(world)
        .map(|(entity, skin, fade)| (fade.is_some(), skin.joints == [entity]))
        .collect()
}

/// Two materials registered for hides give four skinned specks, each its own joint, two of them
/// fading. They stay through the second set of camera passes and go once the warm-up is done.
#[test]
fn every_pass_set_draws_a_skinned_speck() {
    let mut world = World::new();
    world.init_resource::<Assets<SkinnedMeshInverseBindposes>>();
    world.spawn((GameCamera, Transform::default()));
    let mut warm = Warm::default();
    warm.skinned.push(Box::new(|_| {}));
    warm.skinned.push(Box::new(|_| {}));
    world.insert_resource(warm);
    world.run_system_once(begin).expect("the warm-up begins");
    let specks = skinned(&mut world);
    assert_eq!(specks.len(), 4, "{specks:?}");
    assert!(specks.iter().all(|&(_, own)| own), "{specks:?}");
    assert_eq!(specks.iter().filter(|&&(fading, _)| fading).count(), 2);
    assert_eq!(world.resource::<Warmed>().copies, 4);
    while !world.resource::<Warmed>().other {
        world.run_system_once(count).expect("the count runs");
    }
    assert_eq!(skinned(&mut world).len(), 4);
    while !world.resource::<Warmed>().done {
        world.run_system_once(count).expect("the count runs");
    }
    assert!(skinned(&mut world).is_empty());
}

/// The copies of the materials found in the world leave the skinned specks out: a copy of a mesh
/// bent by joints, without its joints, draws the skinned pipeline with the bind group of a plain
/// mesh, which wgpu refuses. That is how e3023192 crashed on Metal.
#[test]
fn the_copies_leave_skinned_meshes_out() {
    let mut world = World::new();
    world.init_resource::<Assets<SkinnedMeshInverseBindposes>>();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.spawn((GameCamera, Transform::default()));
    let mesh = world.resource_mut::<Assets<Mesh>>().add(triangle());
    let material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial::default());
    let mut warm = Warm::default();
    warm.skinned.push(Box::new(move |entity| {
        entity.insert((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
    }));
    world.insert_resource(warm);
    world.run_system_once(begin).expect("the warm-up begins");
    world
        .run_system_once(copy::<StandardMaterial>)
        .expect("the copies are made");
    let mut drawn = world.query::<(&Mesh3d, Has<SkinnedMesh>)>();
    let skinned: Vec<bool> = drawn.iter(&world).map(|(_, skinned)| skinned).collect();
    assert_eq!(
        skinned,
        [true, true],
        "a skinned mesh was copied without its joints"
    );
}

/// Returns true when `mesh` of `meshes` carries joint indices, which make Bevy draw it with the
/// skinned pipeline.
fn jointed(meshes: &Assets<Mesh>, mesh: &Mesh3d) -> bool {
    meshes
        .get(&mesh.0)
        .is_some_and(|m| m.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX))
}

/// Returns how many warm-up entities of `world` draw a plain mesh and how many a mesh with joints,
/// checking that each of the latter carries a skin whose joints exist.
fn under_root(world: &mut World) -> (usize, usize) {
    let mut root = world.query_filtered::<Entity, With<Speck>>();
    let root = root.single(world).expect("one warm-up root");
    let mut drawn = world.query::<(&Mesh3d, &ChildOf, Option<&SkinnedMesh>)>();
    let meshes = world.resource::<Assets<Mesh>>();
    let (mut plain, mut bent) = (0, 0);
    for (mesh, parent, skin) in drawn.iter(world) {
        if parent.parent() != root {
            continue;
        }
        if !jointed(meshes, mesh) {
            plain += 1;
            continue;
        }
        let skin = skin.expect("a warm-up mesh with joints has a skin");
        assert!(skin.joints.iter().all(|&j| world.get_entity(j).is_ok()));
        bent += 1;
    }
    (plain, bent)
}

/// A mesh with joints but no skin in the world, as a hide whose skinning is not on yet, is never
/// copied, and every warm-up entity whose mesh has joints carries a skin whose joints exist: Bevy
/// would draw it with the skinned pipeline and the bind group of a plain mesh, the wgpu validation
/// error that crashed e3023192 on Metal. A plain mesh is still copied, whole and fading.
#[test]
fn no_warm_up_entity_draws_joints_without_a_skin() {
    let mut world = World::new();
    world.init_resource::<Assets<SkinnedMeshInverseBindposes>>();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.spawn((GameCamera, Transform::default()));
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let (bent, plain) = (meshes.add(triangle()), meshes.add(Cuboid::default()));
    let material = world
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial::default());
    let hide = (Mesh3d(bent), MeshMaterial3d(material.clone()));
    world.spawn(hide.clone());
    world.spawn((Mesh3d(plain), MeshMaterial3d(material)));
    let mut warm = Warm::default();
    warm.skinned.push(Box::new(move |entity| {
        entity.insert(hide.clone());
    }));
    world.insert_resource(warm);
    world.run_system_once(begin).expect("the warm-up begins");
    world
        .run_system_once(copy::<StandardMaterial>)
        .expect("the copies are made");
    assert_eq!(under_root(&mut world), (2, 2));
}
