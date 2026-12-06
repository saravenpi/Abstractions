//! Tests of the light of the place on the hides: a hide starts on the texture of zeros, follows the
//! light texture of the ground material once there is one, and its shader lights it by the place.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::lit::{UNLIT, light, unlit};
use super::pelt::{hide, tufts};
use super::{HideMaterial, TuftMaterial};
use crate::life::body::fine::Cover;
use crate::world::PropAssets;

/// A hide made before any world reads zeros, which the shader takes as no place.
#[test]
fn a_new_hide_reads_no_place() {
    assert_eq!(hide(Cover::Scales).extension.place, UNLIT);
    assert_eq!(tufts().extension.place, UNLIT);
    let zeros = unlit();
    assert!(
        zeros
            .data
            .as_deref()
            .is_some_and(|data| data.iter().all(|byte| *byte == 0))
    );
    assert_eq!(zeros.data.as_deref().map(<[u8]>::len), Some(16));
}

/// Once the ground material has its light texture, every hide and every shell of fur reads it.
#[test]
fn the_hides_follow_the_light_of_the_ground() {
    let mut world = World::new();
    let mut images = Assets::<Image>::default();
    let place = images.add(unlit());
    let mut hides = Assets::<HideMaterial>::default();
    let mut furs = Assets::<TuftMaterial>::default();
    let scales = hides.add(hide(Cover::Scales));
    let fur = furs.add(tufts());
    world.insert_resource(PropAssets {
        material: Handle::default(),
        place: place.clone(),
        season: Handle::default(),
    });
    world.insert_resource(hides);
    world.insert_resource(furs);
    world.run_system_once(light).expect("the light runs");
    let hides = world.resource::<Assets<HideMaterial>>();
    let furs = world.resource::<Assets<TuftMaterial>>();
    assert_eq!(
        hides.get(&scales).map(|own| own.extension.place.clone()),
        Some(place.clone())
    );
    assert_eq!(
        furs.get(&fur).map(|own| own.extension.place.clone()),
        Some(place)
    );
}

/// The hide shader binds the light texture and lights every fragment by its place, as the ground.
#[test]
fn the_shader_lights_the_hide_by_its_place() {
    let shader = include_str!("hide.wesl");
    for line in [
        "@group(constants::MATERIAL_BIND_GROUP) @binding(101) var place_map: texture_2d<f32>;",
        "out.color = lit_by_place(place_map, &pbr_input, apply_pbr_lighting(pbr_input));",
        "import package::render::daylight::lit_by_place;",
    ] {
        assert!(shader.contains(line), "{line}");
    }
}
