//! Tests of the stone surface: the shader holds the tuning of `ground/tune.rs` and the size of the table of
//! minerals, the stages hand the stone attributes on at the locations the material feeds them at, and the
//! table the material binds holds every mineral's look.

use bevy::prelude::*;

use super::StonesUniform;
use super::tune::{
    BAND_CELL, BUMP, CRUST_CELL, DULL, FLECK, GRAIN_CELL, ORE_MEAN, STONE_FADE, VEIN_CELL,
    VEIN_WIDTH,
};
use crate::world::rocks::Mineral;

/// The library of the stone surface.
const STONE: &str = include_str!("stone.wesl");

/// The vertex stage of the ground and of the nodes.
const VERTEX: &str = include_str!("vertex.wesl");

/// The fragment stage of a mineral node.
const NODE: &str = include_str!("node.wesl");

/// The fragment stage of the ground, which draws the rocks of the land.
const GROUND: &str = include_str!("../ground.wesl");

/// Every tuning constant of the stone surface is the one `ground/tune.rs` gives.
#[test]
fn the_shader_holds_the_tuning() {
    let scalars = [
        ("GRAIN_CELL", GRAIN_CELL),
        ("BUMP", BUMP),
        ("VEIN_CELL", VEIN_CELL),
        ("VEIN_WIDTH", VEIN_WIDTH),
        ("FLECK_CELL", FLECK.0),
        ("FLECK_SHARE", FLECK.1),
        ("BAND_CELL", BAND_CELL),
        ("CRUST_CELL", CRUST_CELL),
        ("HOST_ROUGH", DULL.0),
        ("CRUST_ROUGH", DULL.1),
        ("ORE_MEAN", ORE_MEAN),
    ];
    for (name, value) in scalars {
        let line = format!("const {name}: f32 = {value:?};");
        assert!(STONE.contains(&line), "missing {line}");
    }
    let fade = format!(
        "const FADE: vec2<f32> = vec2<f32>({:?}, {:?});",
        STONE_FADE.0, STONE_FADE.1
    );
    assert!(STONE.contains(&fade), "missing {fade}");
}

/// The table of the shader has a row for every mineral, at the binding the materials keep it at.
#[test]
fn the_table_has_a_row_per_mineral() {
    let rows = format!("array<vec4<f32>, {}>", Mineral::ALL.len());
    assert_eq!(STONE.matches(&rows).count(), 3);
    assert!(STONE.contains("@binding(115) var<uniform> stones: Stones;"));
}

/// The vertex stage takes the place of the pattern and the mark at the locations the material feeds, and
/// both fragment stages lay the stone surface.
#[test]
fn the_stages_hand_the_stone_on() {
    assert!(VERTEX.contains("@if(GROUND_STONE) @location(13) stone_at: vec3<f32>,"));
    assert!(VERTEX.contains("@if(GROUND_STONE) @location(14) stone: vec4<f32>,"));
    for stage in [NODE, GROUND] {
        assert!(stage.contains("import package::world::ground::stone::{stone_at, stony};"));
        assert!(stage.contains(
            "let stone = stone_at(ground.stone, ground.stone_at, in.world_position.xyz);"
        ));
        assert!(stage.contains("pbr_input = stony(pbr_input, stone);"));
    }
}

/// Every row of the bound table is the look of its mineral: its colour and grain, its crust and its finish.
#[test]
fn the_bound_table_holds_every_look() {
    let table = StonesUniform::default();
    for (i, mineral) in Mineral::ALL.into_iter().enumerate() {
        let look = mineral.look();
        assert_eq!(
            table.tone[i].truncate(),
            Vec3::from_array(mineral.linear()),
            "{mineral:?}"
        );
        assert_eq!(table.tone[i].w, look.grain as u8 as f32, "{mineral:?}");
        assert_eq!(table.crust[i].w, look.weather, "{mineral:?}");
        let finish = Vec4::new(look.metallic, look.roughness, look.reflectance(), 0.0);
        assert_eq!(table.finish[i], finish, "{mineral:?}");
    }
}
