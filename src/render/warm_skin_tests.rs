//! Tests of the skinned warm-up specks: each material registered for animal hides is drawn on a
//! mesh bent by a joint, whole and halfway through its fade, with both sets of camera passes.

use bevy::camera::visibility::VisibilityRange;
use bevy::ecs::system::RunSystemOnce;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::prelude::*;

use super::{Warm, Warmed, begin, count};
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
