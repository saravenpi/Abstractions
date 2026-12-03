//! Tests of the one model of shake and flashes: Screen shake Off leaves no camera shake, the
//! hitstop's included, and Flashes Reduced lets nothing cover the whole picture.

use super::{Flashes, Gameplay, Shake};

/// With Screen shake off the hitstop moves the camera not at all, whatever its strength; on Low
/// and Full it moves it by its own strength.
#[test]
fn screen_shake_off_stops_every_camera_shake() {
    let play = |shake: Shake, hitstop: f32| Gameplay {
        shake,
        hitstop,
        ..Gameplay::default()
    };
    assert_eq!(play(Shake::Off, 1.0).hitstop_camera(), 0.0);
    assert_eq!(Shake::Off.on(), 0.0);
    assert_eq!(Shake::Off.factor(), 0.0);
    for shake in [Shake::Low, Shake::Full] {
        assert_eq!(shake.on(), 1.0);
        assert_eq!(play(shake, 0.6).hitstop_camera(), 0.6);
    }
    assert_eq!(play(Shake::Full, 3.0).hitstop_camera(), 1.0);
}

/// Reduced flashes let no flash and no dropout cover the picture; Full does.
#[test]
fn reduced_flashes_remove_the_dropouts() {
    assert!(!Flashes::Reduced.covers());
    assert!(Flashes::Full.covers());
}
