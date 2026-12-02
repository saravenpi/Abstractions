//! Tests of how much small life a place supports.

use super::{Clime, abundance, share};
use crate::effects::bugs::habit::Habit;

/// A warm, wet meadow in flower at noon in calm air, on a living world with air and a sea.
fn meadow() -> Clime {
    Clime {
        alive: true,
        flight: true,
        sea: true,
        temperature: 296.0,
        moisture: 0.7,
        plants: 0.8,
        flowers: 0.6,
        daylight: 1.0,
        rain: 0.0,
        wind: 1.0,
        height: 20.0,
        under: false,
    }
}

/// A dead world, a frozen one and one without air hold no small life at all.
#[test]
fn barren_frozen_and_airless_worlds_hold_none() {
    let dead = Clime {
        alive: false,
        ..meadow()
    };
    let frozen = Clime {
        temperature: 250.0,
        ..meadow()
    };
    for place in [dead, frozen] {
        assert_eq!(abundance(&place), 0.0);
        assert!(Habit::ALL.iter().all(|h| share(&place, *h) == 0.0));
    }
    let airless = Clime {
        flight: false,
        ..meadow()
    };
    assert!(
        Habit::ALL
            .iter()
            .filter(|h| h.flies())
            .all(|h| share(&airless, *h) == 0.0)
    );
}

/// Abundance grows with wetness, with warmth up to a warm day and with plants.
#[test]
fn abundance_grows_with_rain_warmth_and_plants() {
    let at = |f: &dyn Fn(f32) -> Clime| [0.0, 0.5, 1.0].map(|x| abundance(&f(x)));
    let wet = at(&|x| Clime {
        moisture: x,
        ..meadow()
    });
    let warm = at(&|x| Clime {
        temperature: 280.0 + 17.0 * x,
        ..meadow()
    });
    let green = at(&|x| Clime {
        plants: x,
        ..meadow()
    });
    for rising in [wet, warm, green] {
        assert!(rising[0] < rising[1] && rising[1] < rising[2], "{rising:?}");
    }
    assert!(abundance(&meadow()) > 0.5, "{}", abundance(&meadow()));
}

/// Flyers hide in hard rain and in a gale, glows come out at night only, and a cave holds glows only.
#[test]
fn the_hour_and_the_weather_decide_who_is_out() {
    let rain = Clime {
        rain: 0.5,
        ..meadow()
    };
    let gale = Clime {
        wind: 9.0,
        ..meadow()
    };
    for place in [rain, gale] {
        assert_eq!(share(&place, Habit::Cloud), 0.0);
        assert!(share(&place, Habit::Crawl) > 0.0);
    }
    let night = Clime {
        daylight: 0.0,
        ..meadow()
    };
    assert_eq!(share(&meadow(), Habit::Glow), 0.0);
    assert!(share(&night, Habit::Glow) > 0.0);
    assert_eq!(share(&night, Habit::Flutter), 0.0);
    let cave = Clime {
        under: true,
        ..night
    };
    assert!(share(&cave, Habit::Glow) > 0.0);
    assert_eq!(share(&cave, Habit::Crawl), 0.0);
}
