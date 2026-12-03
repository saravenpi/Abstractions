//! Donor animals: each skeletal archetype is read as two real animals, which set the shares of its
//! muscle masses and the focal features it prefers (Monster Hunter builds its monsters the same way,
//! from real animals blended; see `handoff/PLAN-creature-realism.md`, rule 1).
//!
//! Shares, in order: shoulder and haunch masses over the half extent of the torso, the neck root over
//! the neck width, the belly at full sag, and the thigh muscle radius over the shin width. A thigh
//! share of 0.85 or more draws the thigh at least 1.6 times as thick as the shin; 0 marks thin
//! jointed legs that carry no muscle bulge.

use super::FeatureKind;
use super::FeatureKind::{Club, Crest, Horn, Mane, Plate, Spike};

/// What a pair of donor animals gives an archetype.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Donor {
    /// Focal features the donors are known by, the first preferred.
    pub focal: [FeatureKind; 2],
    /// Shoulder mass share.
    pub shoulder: f32,
    /// Haunch mass share.
    pub haunch: f32,
    /// Neck root mass over the neck width.
    pub neck: f32,
    /// Belly share at full sag.
    pub belly: f32,
    /// Thigh muscle radius over the shin width.
    pub thigh: f32,
}

impl Donor {
    /// Returns the donor of focal features `focal` and shares `[shoulder, haunch, neck, belly, thigh]`.
    const fn of(focal: [FeatureKind; 2], [shoulder, haunch, neck, belly, thigh]: [f32; 5]) -> Self {
        Self {
            focal,
            shoulder,
            haunch,
            neck,
            belly,
            thigh,
        }
    }
}

/// Big cat and wolf, for the quadruped: deep chest, a ruff or a mane.
const CAT_WOLF: Donor = Donor::of([Mane, Horn], [0.55, 0.6, 0.7, 0.3, 0.9]);

/// Bovid and camel, for the titan browser: a high shoulder, horns.
const BOVID_CAMEL: Donor = Donor::of([Horn, Crest], [0.65, 0.55, 0.8, 0.5, 0.85]);

/// Cheetah and greyhound, for the runner: lean, a tucked belly, heavy thighs.
const CHEETAH_GREYHOUND: Donor = Donor::of([Crest, Spike], [0.45, 0.6, 0.5, 0.1, 1.0]);

/// Bat and pterosaur, for the flyer: big flight muscles at the wing roots, a head crest.
const BAT_PTEROSAUR: Donor = Donor::of([Crest, Spike], [0.75, 0.4, 0.5, 0.1, 1.0]);

/// Ostrich and heron, for the flightless strider: big thighs, a crest.
const OSTRICH_HERON: Donor = Donor::of([Crest, Spike], [0.3, 0.7, 0.5, 0.2, 1.0]);

/// Rhino and bison, for the charger: a shoulder hump, a horn set.
const RHINO_BISON: Donor = Donor::of([Horn, Club], [0.85, 0.6, 0.9, 0.5, 0.9]);

/// Cassowary and a crocodile head, for the theropod: a casque, huge thighs.
const CASSOWARY_CROCODILE: Donor = Donor::of([Crest, Spike], [0.35, 0.75, 0.7, 0.3, 1.0]);

/// Crocodile and monitor lizard, for the hexapod stalker: horns, a spined tail.
const CROCODILE_MONITOR: Donor = Donor::of([Horn, Spike], [0.45, 0.5, 0.6, 0.4, 0.85]);

/// Elephant and ankylosaur, for the behemoth: massive girdles, a tail club.
const ELEPHANT_ANKYLOSAUR: Donor = Donor::of([Club, Plate], [0.7, 0.7, 0.8, 0.7, 0.9]);

/// Monitor lizard and salamander, for the sprawler: back plates, a spined tail.
const MONITOR_SALAMANDER: Donor = Donor::of([Plate, Spike], [0.4, 0.45, 0.5, 0.45, 0.85]);

/// Mustelid and otter, for the weasel: a ruff, a long body.
const MUSTELID_OTTER: Donor = Donor::of([Mane, Spike], [0.4, 0.45, 0.5, 0.25, 0.85]);

/// Gorilla and bear, for the brute: a huge shoulder, shoulder plates.
const GORILLA_BEAR: Donor = Donor::of([Plate, Horn], [0.9, 0.6, 0.9, 0.5, 0.9]);

/// Tortoise and armadillo, for the shelled build: a carapace, a tail club.
const TORTOISE_ARMADILLO: Donor = Donor::of([Plate, Club], [0.4, 0.4, 0.5, 0.4, 0.85]);

/// Cervid and antelope, for the deer: antlers or horns, a light belly.
const CERVID_ANTELOPE: Donor = Donor::of([Horn, Mane], [0.5, 0.55, 0.6, 0.2, 0.9]);

/// Spider and scorpion, for the eight-legged strider: barbs, no muscle bulge on jointed legs.
const SPIDER_SCORPION: Donor = Donor::of([Spike, Horn], [0.0, 0.0, 0.0, 0.3, 0.0]);

/// Centipede and millipede, for the crawler: spines on every segment.
const CENTIPEDE_MILLIPEDE: Donor = Donor::of([Spike, Horn], [0.0, 0.0, 0.0, 0.2, 0.0]);

/// Donors of the skeletal archetypes in archetype order, the flyer at 3.
const DONORS: [Donor; 15] = [
    CAT_WOLF,
    BOVID_CAMEL,
    CHEETAH_GREYHOUND,
    BAT_PTEROSAUR,
    RHINO_BISON,
    CASSOWARY_CROCODILE,
    CROCODILE_MONITOR,
    ELEPHANT_ANKYLOSAUR,
    MONITOR_SALAMANDER,
    MUSTELID_OTTER,
    GORILLA_BEAR,
    TORTOISE_ARMADILLO,
    CERVID_ANTELOPE,
    SPIDER_SCORPION,
    CENTIPEDE_MILLIPEDE,
];

/// Returns the donors of skeletal `archetype`, already wrapped by the archetype count. Archetype 3 is
/// the flyer when the species flies, `flies`, and the flightless strider when it does not.
pub fn donor(archetype: u8, flies: bool) -> Donor {
    match archetype {
        3 if !flies => OSTRICH_HERON,
        _ => DONORS[usize::from(archetype) % DONORS.len()],
    }
}
