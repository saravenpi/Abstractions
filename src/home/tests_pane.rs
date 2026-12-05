//! Tests of the panes of the windows: at night they show the warm light of the rooms, not the sky.

use bevy::color::Alpha;

use super::works::pane;

/// A pane glows warm, red over blue, and its glow shows through its alpha, which counts twice,
/// between a tenth and a fifth: warm from the path, and thin enough to show the room behind.
#[test]
fn a_pane_shows_the_warm_light_of_its_room() {
    let pane = pane();
    let (glow, alpha) = (pane.emissive, pane.base_color.alpha());
    assert!(glow.red > glow.blue * 1.4, "{glow:?}");
    let shown = glow.red * alpha * alpha;
    assert!(
        (0.1..0.2).contains(&shown),
        "{glow:?} through alpha {alpha}"
    );
    assert_eq!(glow.alpha, 0.0, "the glow of a pane is not exposed");
}
