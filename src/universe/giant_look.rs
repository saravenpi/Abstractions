//! Appearance parameters of a gas giant: latitude bands, warm or cold cloud tones, and one
//! storm spot derived from its seed and record. Both the far body shader and the close-up deck
//! mesh read these values so the two views match across the hand-over.

use std::f32::consts::TAU;

use bevy::math::{DVec3, Vec3};

use super::record::{PlanetClass, PlanetRecord};

/// Fewest bands from pole to pole, and how many more the seed can add.
const BANDS: (f32, f32) = (7.0, 6.0);

/// Smallest angular radius of the storm in radians, and how much larger the seed can make it.
const STORM_SIZE: (f32, f32) = (0.08, 0.1);

/// Farthest latitude in radians the storm sits at, north or south.
const STORM_LATITUDE: f32 = 0.45;

/// Salt that keeps the storm draws apart from the colour draws of the same seed.
const STORM_SALT: u64 = 0x2545_F491_4F6C_DD1D;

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

/// Returns two shares from 0 to 1 drawn from the seed of a planet.
pub fn seed_shares(seed: u64) -> (f32, f32) {
    let mixed = (seed ^ (seed >> 29)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let unit = |bits: u64| (bits & 0xFFF) as f32 / 4096.0;
    (unit(mixed >> 52), unit(mixed >> 40))
}

/// Selects the zone, belt and storm colours for `record` from `seed`.
fn tones(record: &PlanetRecord, seed: u64, shade: f32) -> (Vec3, Vec3, Vec3) {
    let bright = 0.9 + 0.2 * shade;
    let table = match record.temperature < ICE_KELVIN {
        true => &COLD_TONES[..],
        false => &WARM_TONES[..],
    };
    let pick = table[(seed as usize) % table.len()];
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
        let (count, shade) = seed_shares(seed);
        let (along, high) = seed_shares(seed ^ STORM_SALT);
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
