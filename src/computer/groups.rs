//! The groups of rows of the card of a planet: first, under no heading, what decides whether to
//! go there, then its size and water, its day and year, and the rarer facts in a last group.

use super::detail::Row;
use super::feel::{day_feel, gravity_feel, heat, tail, versus};
use super::giant::{NO_GROUND, company, is_giant, surface, wet};
use super::words::{flux, temperature, tilt, year, zone};
use crate::saves::play_time;
use crate::ui::Icon;
use crate::ui::units::{distance, gravity_si};
use crate::universe::{PlanetSpec, STANDARD_GRAVITY};

/// Returns one measure of a planet.
pub fn stat(icon: Icon, label: &'static str, value: String, note: String) -> Row {
    Row::Stat {
        icon,
        label,
        value,
        note,
    }
}

/// Returns one fact with no comparison: an icon, a label and a value.
pub fn fact(icon: Icon, label: &'static str, value: String) -> Row {
    stat(icon, label, value, String::new())
}

/// Returns the row of the pull of `planet` in metres per second squared, and after it what
/// that pull means on foot. A gas giant whose record is `known` says it has no ground, and
/// the home planet, which every other pull is felt against, says nothing more.
pub fn pull(planet: &PlanetSpec, (home, known): (&PlanetSpec, bool)) -> Row {
    let ratio = planet.gravity / STANDARD_GRAVITY;
    let note = match (known && is_giant(planet), planet == home) {
        (true, _) => NO_GROUND.to_string(),
        (false, true) => String::new(),
        (false, false) => tail(gravity_feel(ratio)),
    };
    stat(Icon::Gravity, "Gravity", gravity_si(planet.gravity), note)
}

/// Returns the first rows of the card of `planet`, under no heading: what decides whether to
/// go there. Its pull, its air and its temperature, each on one row with what it means for
/// the player after its value.
pub fn decisive(planet: &PlanetSpec, home: &PlanetSpec) -> Vec<Row> {
    let kelvin = planet.record.temperature;
    let heat = stat(
        Icon::Temperature,
        "Temperature",
        temperature(kelvin),
        heat(kelvin).to_string(),
    );
    vec![pull(planet, (home, true)), surface(planet), heat]
}

/// The heading of the group of the size and the water of a planet.
pub const WORLD: &str = "World";

/// Returns the group of the size of `planet`, against `home` unless it is home itself. A
/// planet whose record is `known` adds its water, for one with ground. One whose record is
/// not adds its pull, the only other thing the computer has of it.
pub fn size(planet: &PlanetSpec, home: &PlanetSpec, known: bool) -> Vec<Row> {
    let against = match planet == home {
        true => String::new(),
        false => versus(planet.radius, home.radius),
    };
    let radius = stat(Icon::Radius, "Radius", distance(planet.radius), against);
    let head = [Row::Heading(Icon::Planet, WORLD), radius].into_iter();
    match known {
        true => head.chain(wet(planet)).collect(),
        false => head.chain([pull(planet, (home, false))]).collect(),
    }
}

/// Returns the group of the day and the year of `planet`, against `home` unless it is home
/// itself. The year of a moon is its turn around its planet, which has no comparison with
/// home.
pub fn time(planet: &PlanetSpec, home: &PlanetSpec) -> Vec<Row> {
    let other = planet != home;
    let against = |value: f64, base: f64| match other {
        true => versus(value, base),
        false => String::new(),
    };
    let (turn, orbit) = match planet.id.is_moon() {
        true => ("Orbit", String::new()),
        false => ("Year", against(planet.orbit_seconds, home.orbit_seconds)),
    };
    let day = planet.day_seconds.abs();
    let ratio = day / home.day_seconds.abs();
    let mean = (ratio.is_finite() && other).then(|| Row::Meaning(day_feel(ratio).to_string()));
    let rows = [
        Row::Heading(Icon::Clock, "Day and year"),
        stat(
            Icon::Day,
            "Day",
            play_time(day),
            against(day, home.day_seconds.abs()),
        ),
        stat(Icon::Year, turn, year(planet.orbit_seconds), orbit),
    ];
    rows.into_iter().chain(mean).collect()
}

/// The heading of the last group of a planet, its rarer facts.
pub const SKY: &str = "Sky";

/// Returns the last group, the rarer facts: the light, the zone, the tilt, the moons and the
/// rings.
pub fn rarer(planet: &PlanetSpec) -> Vec<Row> {
    let record = &planet.record;
    let facts = [
        Row::Heading(Icon::Light, SKY),
        fact(Icon::Light, "Light", flux(record.flux)),
        fact(Icon::Zone, "Zone", zone(record.zone).to_string()),
        fact(Icon::Tilt, "Tilt", tilt(record.tilt)),
    ];
    facts.into_iter().chain(company(planet)).collect()
}
