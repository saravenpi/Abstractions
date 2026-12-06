//! The own lamp casts shadows in the open only when the lighting setting allows it, and under rock
//! whenever the sun casts shadows, with a margin between going under rock and coming out.

use crate::avatar::lamp::{casts, under_rock};
use crate::avatar::tune::{OUT_OF_ROCK, UNDER_ROCK};
use crate::settings::Graphics;

/// Under rock the lamp casts shadows with the sun's shadows on, in the open only with the local
/// shadows setting, and never with every shadow off.
#[test]
fn the_lamp_casts_shadows_under_rock() {
    let mut graphics = Graphics {
        shadows: true,
        ..Graphics::default()
    };
    graphics.lighting.local_shadows = false;
    for was in [false, true] {
        assert!(
            !casts(&graphics, 1.0, was),
            "in the open without the setting"
        );
        assert!(casts(&graphics, 0.04, was), "deep in a cave");
    }
    graphics.lighting.local_shadows = true;
    assert!(casts(&graphics, 1.0, false), "in the open with the setting");
    graphics.shadows = false;
    graphics.lighting.local_shadows = false;
    assert!(!casts(&graphics, 0.04, true), "every shadow off");
}

/// A camera that walks to and fro at a cave mouth, its shelter swinging around [`UNDER_ROCK`],
/// switches the lamp's shadows once, and once more only when it climbs out past [`OUT_OF_ROCK`].
#[test]
fn the_lamp_switches_once_at_a_cave_mouth() {
    let mut under = false;
    let mut switches = 0;
    for step in 0..400 {
        let swing = 0.15 * (step as f32 * 0.3).sin();
        let shelter = UNDER_ROCK + swing;
        let now = under_rock(shelter, under);
        switches += usize::from(now != under);
        under = now;
    }
    assert_eq!(switches, 1);
    assert!(under, "the mouth counts as under rock once inside");
    assert!(
        !under_rock(OUT_OF_ROCK + 0.01, true),
        "out in the open again"
    );
}
