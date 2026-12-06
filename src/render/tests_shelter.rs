//! Tests of the shelter of the camera: the sky lights it fully above the ground, not at all deep under
//! it, and the eye adapts in about a second and a half without overshooting.

use super::Shelter;

/// The open sky lights a camera above the ground and just under it fully, less the deeper it goes, and
/// not at all from 10 m down: no ambient light is left in a deep cave.
#[test]
fn the_sky_fades_with_depth() {
    for depth in [-50.0, 0.0, 1.0] {
        assert_eq!(Shelter::of(depth), 1.0, "{depth} m");
    }
    let shares: Vec<f32> = (0..30).map(|m| Shelter::of(m as f32)).collect();
    assert!(shares.windows(2).all(|w| w[1] <= w[0]), "{shares:?}");
    assert!(Shelter::of(5.0) > 0.0 && Shelter::of(5.0) < 1.0);
    assert_eq!(Shelter::of(10.0), 0.0);
    assert_eq!(Shelter::of(30.0), 0.0);
}

/// Going down a cave the light settles near its cave level within 1.5 s at 60 frames a second, climbing out
/// it comes back as fast, and no step overshoots the level it eases to.
#[test]
fn the_eye_adapts_in_a_second_and_a_half() {
    let mut shelter = Shelter::default();
    for _ in 0..90 {
        shelter.ease(20.0, 1.0 / 60.0);
        assert!(shelter.0 >= Shelter::of(20.0));
    }
    assert!(shelter.0 < Shelter::of(20.0) + 0.05, "{shelter:?}");
    for _ in 0..90 {
        shelter.ease(-2.0, 1.0 / 60.0);
        assert!(shelter.0 <= 1.0);
    }
    assert!(shelter.0 > 0.95, "{shelter:?}");
    shelter.ease(20.0, 100.0);
    assert!((shelter.0 - Shelter::of(20.0)).abs() < 1e-4);
}
