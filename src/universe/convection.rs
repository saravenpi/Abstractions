//! What moves on the surface of a star: its convection cells, its turn and its spots, from its
//! temperature, size, mass and age.
//!
//! Granules on the Sun are about 1,000 km across and live about 8 minutes; supergranules are about
//! 30,000 km across and live a day or two (Nordlund, Stein and Asplund 2009,
//! https://link.springer.com/article/10.12942/lrsp-2009-2; Rieutord and Rincon 2010,
//! https://link.springer.com/article/10.12942/lrsp-2010-2). Their size follows the pressure scale
//! height of the surface, which goes as `T / g` (Trampedach and others 2013,
//! https://arxiv.org/abs/1303.1780), so a red dwarf has small cells and a hot star large ones. The
//! contrast of the cells grows with the temperature, from a few percent in red dwarfs to about 15
//! percent in the Sun and 20 in F stars (Magic and others 2013, https://arxiv.org/abs/1302.2621,
//! rounded), and is gone in stars hotter than about 8,000 K, whose surface layers do not convect.
//!
//! A cool star spins down as it ages, its period going as the square root of its age (Skumanich
//! 1972, https://ui.adsabs.harvard.edu/abs/1972ApJ...171..565S), and its spots cover more of it the
//! faster it spins. Stars over 6,250 K (the Kraft break) keep their birth spin and grow no spots.

use std::f64::consts::TAU;

use super::spec::StarSpec;
use super::units::{SUN_MASS, SUN_RADIUS, SUN_TEMPERATURE, YEAR};

/// Diameter of a granule of the Sun. Unit: metres.
const SUN_GRANULE: f64 = 1.0e6;

/// Life of a granule of the Sun. Unit: seconds.
const GRANULE_LIFE: f64 = 480.0;

/// Diameter of a supergranule against a granule of the same star. Unit: granules.
pub const SUPERGRANULE: f64 = 30.0;

/// Life of a supergranule of the Sun. Unit: seconds.
const SUPERGRANULE_LIFE: f64 = 1.5 * 86_400.0;

/// Life of a sunspot group: big spots last weeks. Unit: seconds.
pub const SPOT_LIFE: f64 = 14.0 * 86_400.0;

/// Equatorial turn of the Sun, sidereal. Unit: seconds.
const SUN_TURN: f64 = 25.4 * 86_400.0;

/// Age of the Sun. Unit: years.
const SUN_AGE: f64 = 4.57e9;

/// Temperature over which a star has no deep convective envelope: no spin-down and no spots.
/// Unit: kelvin.
const KRAFT: f64 = 6_250.0;

/// Equatorial speed of a star over [`KRAFT`], a typical one for A stars. Unit: metres per second.
const FAST: f64 = 1.5e5;

/// Shortest turn a cool star keeps, the fastest young ones. Unit: seconds.
const FASTEST: f64 = 0.5 * 86_400.0;

/// Share of the disc of the Sun its spots cover in a mean year of its cycle (Solanki 2003,
/// https://link.springer.com/article/10.1007/s00159-003-0018-4). Unit: a share of 1.
const SUN_SPOTS: f64 = 0.002;

/// Largest share of a star its spots cover, the most active young stars. Unit: a share of 1.
const MOST_SPOTS: f64 = 0.1;

/// Brightening of the facular network of the Sun seen at its limb, where faculae show best
/// (https://en.wikipedia.org/wiki/Facula): a rounded estimate. Unit: a share of the mean light.
const SUN_FACULAE: f64 = 0.05;

/// Most times the facular network of an active star outshines the Sun's. Unit: times.
const MOST_FACULAE: f64 = 4.0;

/// RMS contrast of the granulation by temperature, kelvin against a share of the mean light.
const CONTRAST: [(f64, f64); 6] = [
    (3_000.0, 0.03),
    (4_000.0, 0.06),
    (5_000.0, 0.1),
    (5_772.0, 0.15),
    (7_000.0, 0.2),
    (8_000.0, 0.0),
];

/// The convection, the turn and the spots of one star.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Convection {
    /// Diameter of a granule. Unit: metres.
    pub granule: f64,
    /// Life of a granule. Unit: seconds.
    pub granule_life: f64,
    /// Life of a supergranule. Unit: seconds.
    pub supergranule_life: f64,
    /// RMS contrast of the granulation, a share of the mean light.
    pub contrast: f64,
    /// Time the star takes to turn once at its equator. Unit: seconds.
    pub turn: f64,
    /// Share of the surface its spots cover.
    pub spots: f64,
    /// Brightening of its facular network at the limb, a share of the mean light: the Sun's
    /// grown with the spots, and nothing on a star without convection.
    pub faculae: f64,
}

impl Convection {
    /// Works out the convection of `star`.
    pub fn of(star: &StarSpec) -> Self {
        let pull = (star.mass / SUN_MASS) / (star.radius / SUN_RADIUS).powi(2);
        let height = (star.temperature / SUN_TEMPERATURE) / pull;
        let turn = turn(star);
        let cool = star.temperature < KRAFT;
        let spots = (SUN_SPOTS * (SUN_TURN / turn).powi(2)).min(MOST_SPOTS);
        let contrast = contrast(star.temperature);
        let network = (0.5 + 0.5 * spots / SUN_SPOTS).min(MOST_FACULAE);
        Self {
            granule: SUN_GRANULE * height,
            granule_life: GRANULE_LIFE * height,
            supergranule_life: SUPERGRANULE_LIFE * height,
            contrast,
            turn,
            spots: if cool { spots } else { 0.0 },
            faculae: if contrast > 0.0 {
                SUN_FACULAE * network
            } else {
                0.0
            },
        }
    }
}

/// Returns the time `star` takes to turn once at its equator: the Sun's turn scaled by the square
/// root of its age for a cool star, the turn at [`FAST`] for a hot one. Unit: seconds.
fn turn(star: &StarSpec) -> f64 {
    if star.temperature >= KRAFT {
        return TAU * star.radius / FAST;
    }
    let age = (star.age / YEAR).max(1.0e6);
    (SUN_TURN * (age / SUN_AGE).sqrt()).max(FASTEST)
}

/// Returns the RMS contrast of the granulation of a star at `kelvin`, read between the rows of
/// [`CONTRAST`]: a share of the mean light.
fn contrast(kelvin: f64) -> f64 {
    let first = CONTRAST[0];
    if kelvin <= first.0 {
        return first.1;
    }
    let Some(pair) = CONTRAST.windows(2).find(|pair| kelvin <= pair[1].0) else {
        return 0.0;
    };
    let (low, high) = (pair[0], pair[1]);
    low.1 + (high.1 - low.1) * (kelvin - low.0) / (high.0 - low.0)
}
