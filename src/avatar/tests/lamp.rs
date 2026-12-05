//! The own lamp casts shadows in the open only when the lighting setting allows it, and under rock
//! whenever the sun casts shadows.

use crate::avatar::lamp::casts;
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
    assert!(!casts(&graphics, 1.0), "in the open without the setting");
    assert!(casts(&graphics, 0.04), "deep in a cave");
    graphics.lighting.local_shadows = true;
    assert!(casts(&graphics, 1.0), "in the open with the setting");
    graphics.shadows = false;
    graphics.lighting.local_shadows = false;
    assert!(!casts(&graphics, 0.04), "every shadow off");
}
