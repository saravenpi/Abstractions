//! Tests of when the climate line speaks: for six seconds on news, for as long as the weather
//! warns, and not otherwise.

use super::super::WORDS;
use super::{HOLD, Told, warns};
use crate::menus::hud::context::Context;

/// News lasts [`HOLD`] seconds: the line speaks when the weather word changes, when a reading
/// comes back after none and when the ship touches down, then goes quiet. Walking, and sitting
/// down in a landed ship, are not news.
#[test]
fn the_climate_line_speaks_for_six_seconds_on_news() {
    let mut told = Told::default();
    assert!(told.hear(Some("clear"), Context::OnFoot, 10.0));
    assert!(told.hear(Some("clear"), Context::OnFoot, 10.0 + HOLD - 0.5));
    assert!(!told.hear(Some("clear"), Context::OnFoot, 10.0 + HOLD));
    assert!(!told.hear(Some("clear"), Context::ShipLanded, 30.0));
    assert!(told.hear(Some("rain"), Context::OnFoot, 40.0));
    assert!(!told.hear(Some("rain"), Context::OnFoot, 40.0 + HOLD));
    assert!(!told.hear(Some("rain"), Context::ShipAir, 60.0));
    assert!(told.hear(Some("rain"), Context::ShipLanded, 61.0));
    assert!(!told.hear(Some("rain"), Context::ShipLanded, 61.0 + HOLD));
    assert!(!told.hear(None, Context::ShipAir, 80.0));
    assert!(told.hear(Some("rain"), Context::ShipAir, 90.0));
    assert_eq!(HOLD, 6.0);
}

/// A warning never fades: a storm and blowing dust keep the line for as long as they last, and
/// it goes quiet six seconds after the weather calms. No other word is a warning.
#[test]
fn the_climate_line_stays_while_the_weather_warns() {
    let mut told = Told::default();
    for word in ["storm", "dust"] {
        assert!(told.hear(Some(word), Context::OnFoot, 0.0));
        assert!(told.hear(Some(word), Context::OnFoot, 3600.0), "{word}");
    }
    assert!(told.hear(Some("wind"), Context::OnFoot, 3601.0));
    assert!(!told.hear(Some("wind"), Context::OnFoot, 3601.0 + HOLD));
    let loud: Vec<_> = WORDS.into_iter().filter(|word| warns(word)).collect();
    assert_eq!(loud, ["storm", "dust"]);
}
