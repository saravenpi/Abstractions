//! Tests of the share of the sky a place of the ground sees.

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
