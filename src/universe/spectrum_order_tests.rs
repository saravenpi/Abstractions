//! Tests of the order of the colours of stars: going up in temperature the light turns from red
//! to blue, one step after the other.

use super::chroma;

/// Going up in temperature the light turns from red to blue: its blue over its red, in linear
/// light, rises at every step from 2,000 K to 40,000 K. A 2,000 K star is red and a 40,000 K
/// star is bluer than it is red.
#[test]
fn the_colour_turns_from_red_to_blue_white() {
    let ratios: Vec<f32> = (1..=20)
        .map(|step| {
            let colour = chroma(2_000.0 * f64::from(step));
            colour.z / colour.x
        })
        .collect();
    assert!(
        ratios.windows(2).all(|pair| pair[1] >= pair[0]),
        "{ratios:?}"
    );
    assert!(ratios[0] < 0.1 && ratios[19] > 1.0, "{ratios:?}");
}
