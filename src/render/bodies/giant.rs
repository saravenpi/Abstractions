//! A gas giant seen from afar: latitude bands in the two tones of its class and one storm spot,
//! all drawn from its seed. `bodies.wesl` draws the bands from these values.

use std::f32::consts::TAU;

use bevy::math::{DVec3, Vec3};

use super::class::shares;
use crate::universe::{PlanetClass, PlanetRecord};

/// Fewest bands from pole to pole, and how many more the seed can add.
const BANDS: (f32, f32) = (7.0, 6.0);

/// Smallest angular radius of the storm in radians, and how much larger the seed can make it.
const STORM_SIZE: (f32, f32) = (0.08, 0.1);

/// Farthest latitude in radians the storm sits at, north or south.
const STORM_LATITUDE: f32 = 0.45;

/// Salt that keeps the storm draws apart from the colour draws of the same seed.
const STORM_SALT: u64 = 0x2545_F491_4F6C_DD1D;

/// The bands and the storm of a gas giant. Colours are linear RGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Giant {
    /// Tone of the bright zones.
    pub first: Vec3,
    /// Tone of the dark belts.
    pub second: Vec3,
    /// Colour of the storm spot.
    pub storm: Vec3,
    /// Number of band waves from pole to pole.
    pub bands: f32,
    /// Phase in radians that shifts the bands toward a pole.
    pub phase: f32,
    /// Unit vector toward the centre of the storm, in planet-fixed axes.
    pub spot: DVec3,
    /// Cosine of the angular radius of the storm.
    pub size: f32,
}

/// Threshold temperature in kelvin below which a giant is a cold ice giant rather than a warm
/// ammonia/silicate cloud giant.
const ICE_KELVIN: f64 = 120.0;

/// Warm/temperate gas giant colour schemes `(zone, belt, storm)` with warm cloud contrast.
const WARM_TONES: [([f32; 3], [f32; 3], [f32; 3]); 3] = [
    ([0.86, 0.78, 0.64], [0.54, 0.34, 0.21], [0.78, 0.34, 0.20]),
    ([0.82, 0.72, 0.52], [0.46, 0.36, 0.24], [0.68, 0.44, 0.26]),
    ([0.78, 0.62, 0.44], [0.36, 0.23, 0.14], [0.84, 0.48, 0.28]),
];

/// Cold ice giant colour schemes `(zone, belt, storm)` in deep cobalt and pale cyan tones.
const COLD_TONES: [([f32; 3], [f32; 3], [f32; 3]); 2] = [
    ([0.36, 0.56, 0.86], [0.16, 0.28, 0.58], [0.55, 0.78, 0.96]),
    ([0.48, 0.70, 0.84], [0.22, 0.42, 0.64], [0.72, 0.88, 0.96]),
];

/// Selects the zone, belt and storm colours for `record` from `seed`.
fn tones(record: &PlanetRecord, seed: u64, shade: f32) -> (Vec3, Vec3, Vec3) {
    let bright = 0.9 + 0.2 * shade;
    if record.temperature < ICE_KELVIN {
        let pick = COLD_TONES[(seed as usize) % COLD_TONES.len()];
        return (
            Vec3::from_array(pick.0) * bright,
            Vec3::from_array(pick.1) * bright,
            Vec3::from_array(pick.2) * bright,
        );
    }
    let pick = WARM_TONES[(seed as usize) % WARM_TONES.len()];
    (
        Vec3::from_array(pick.0) * bright,
        Vec3::from_array(pick.1) * bright,
        Vec3::from_array(pick.2) * bright,
    )
}

impl Giant {
    /// Returns the bands and the storm of a planet, or nothing when it is not a gas giant.
    pub fn of(record: &PlanetRecord, seed: u64) -> Option<Self> {
        if record.class != PlanetClass::GasGiant {
            return None;
        }
        let (count, shade) = shares(seed);
        let (along, high) = shares(seed ^ STORM_SALT);
        let (first, second, storm) = tones(record, seed, shade);
        let latitude = f64::from(STORM_LATITUDE * (2.0 * high - 1.0));
        let longitude = f64::from(TAU * along);
        let spot = DVec3::new(
            latitude.cos() * longitude.cos(),
            latitude.sin(),
            latitude.cos() * longitude.sin(),
        );
        Some(Self {
            first,
            second,
            storm,
            bands: BANDS.0 + (BANDS.1 * count).floor(),
            phase: TAU * shade,
            spot,
            size: (STORM_SIZE.0 + STORM_SIZE.1 * along).cos(),
        })
    }
}
