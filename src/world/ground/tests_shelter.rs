//! Tests of the share of the sky a place of the ground sees, and of how the shader lights it.

use super::shelter::{crater_sky, open_sky};

/// Open ground and ground outside a crater see the whole sky.
#[test]
fn open_ground_sees_all_the_sky() {
    assert_eq!(open_sky(0.0, 5.0, 5.0), 1.0);
    assert_eq!(crater_sky(6.0, 5.0, 3.0), 1.0);
    assert_eq!(crater_sky(0.0, 0.0, 3.0), 1.0);
}

/// The floor of a pit as deep as the run to its rim sees half the sky, each horizon standing at 45 degrees,
/// and a deeper pit sees less.
#[test]
fn a_pit_floor_sees_less_of_the_sky_the_deeper_it_is() {
    assert!((open_sky(2.0, 2.0, 2.0) - 0.5).abs() < 1e-6);
    let shallow = crater_sky(0.0, 4.0, 1.0);
    let deep = crater_sky(0.0, 4.0, 4.0);
    let deeper = crater_sky(0.0, 4.0, 8.0);
    assert!(1.0 > shallow && shallow > deep && deep > deeper && deeper > 0.0);
    assert!((deep - 0.5).abs() < 1e-6);
}

/// Across a crater the share of the sky rises from the floor to the rim, where it is whole again.
#[test]
fn the_sky_opens_towards_the_rim() {
    let shares: Vec<f32> = (0..=10)
        .map(|step| crater_sky(step as f32 * 0.5, 5.0, 3.0))
        .collect();
    assert!(
        shares.windows(2).all(|pair| pair[0] <= pair[1] + 1e-6),
        "{shares:?}"
    );
    assert!((shares[10] - 1.0).abs() < 1e-6);
    assert!(shares[0] < 0.8);
}

/// The light the walls of a pit send is part of the ambient light `relit_under` adds before its one
/// clamp at zero, so a pit floor never draws black: the ground shader hands the share of the sky to
/// it and adds nothing after it. Buried cave rock skips it and keeps the scene lights alone.
#[test]
fn the_shelter_is_lit_before_the_clamp() {
    let daylight = include_str!("../../render/daylight.wesl");
    let ground = include_str!("../ground.wesl");
    for line in [
        "let walls = walled(in, place, here, at.x, up, open);",
        concat!(
            "let sky = (around * seen - place.eye_sky.rgb * in.diffuse_occlusion + walls) ",
            "* (sky_response(in) * place.shelter.x);"
        ),
        "return vec4<f32>(max(lit.rgb + (sun + sky) * view.exposure, vec3<f32>(0.0)), lit.a);",
    ] {
        assert!(daylight.contains(line), "{line}");
    }
    assert!(ground.contains("open = ground.shelter;"));
    assert!(ground.contains("out.color = apply_pbr_lighting(pbr_input);"));
    assert!(ground.contains("out.color = relit_here(place_map, pbr_input, out.color, open);"));
    assert!(!ground.contains("sheltered("));
}
