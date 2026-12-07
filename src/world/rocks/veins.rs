//! Underground mineral veins: planet-specific ores discovered by digging below the surface.
//!
//! Where each ore lies is one table, [`SEAMS`], and the hint the player reads is written from it, so
//! the hint and the dig never disagree. Which vein a dig strikes is weighted by [`RARITY`], and where
//! veins run at all is the planet-wide field of [`Vein`].

mod field;

use bevy::math::DVec3;

use super::Mineral;
use super::tune::{OUTCROP_ROOT, RARITY, SEAMS, VEIN_METRES};
use crate::universe::hash::cell;
use crate::universe::{PlanetClass, PlanetRecord};

pub use self::field::{Vein, vein_mineral};

/// Salt mixed with planet seed when sampling underground veins.
const VEIN_SALT: u64 = 0x7E1A_5EED_4D19_u64;

impl Mineral {
    /// Returns true when digging `depth` metres below ground on `record` can hit a vein of `self`: a
    /// seam of [`SEAMS`] under this class of world, or the root of a stone that crops out here.
    pub fn mined_on(self, record: &PlanetRecord, depth: f32) -> bool {
        if record.class == PlanetClass::GasGiant {
            return false;
        }
        let seam = self
            .seam()
            .is_some_and(|(start, on)| on.contains(&record.class) && depth >= start);
        let root = match self {
            Mineral::Basalt | Mineral::Flint | Mineral::Ice => 0.0,
            _ => OUTCROP_ROOT,
        };
        seam || (self.lies_on(record) && depth >= root)
    }

    /// Returns the seam of this ore, the depth in metres it starts at and the classes of world it
    /// lies under, or nothing for a stone found only where it crops out.
    pub fn seam(self) -> Option<(f32, &'static [PlanetClass])> {
        SEAMS
            .iter()
            .find(|(mineral, ..)| *mineral == self)
            .map(|&(_, start, on)| (start, on))
    }

    /// Returns how often a vein of this stone turns up where it can, the weight of [`RARITY`].
    pub fn rarity(self) -> f32 {
        RARITY
            .iter()
            .find(|(mineral, _)| *mineral == self)
            .map_or(0.0, |&(_, weight)| weight)
    }

    /// Returns where a surface stone crops out, in the words of [`Mineral::lies_on`], or which
    /// asteroids hold a mineral of space, or nothing for an ore found only underground.
    fn outcrop(self) -> Option<&'static str> {
        match self {
            Mineral::Basalt => Some("Break it on any solid world."),
            Mineral::Obsidian => Some("Break it on lava worlds and worlds with air."),
            Mineral::Flint => Some("Break it on worlds with liquid water."),
            Mineral::Ice => Some("Break it on worlds of frozen water."),
            Mineral::Quartz => Some("Break it on desert, ice, barren or cold worlds."),
            Mineral::Jade => {
                Some("Break it on island and ocean worlds with wide land or warm seas.")
            }
            Mineral::Ironstone => Some("Break it on desert, lava or barren worlds."),
            Mineral::Malachite => Some("Break it on desert worlds and dry island worlds."),
            Mineral::Brimstone => Some("Break it on lava worlds and hot worlds."),
            Mineral::Siderite => Some("Break it on barren, ice or thin-air worlds."),
            Mineral::Clay | Mineral::Kerogen => Some("Mine it from carbon-rich asteroids."),
            Mineral::Troilite => Some("Mine it from stony and metal asteroids."),
            _ => None,
        }
    }

    /// Returns where the player finds this mineral, written from where it crops out and from its
    /// seam, so the hint matches the rules that place it.
    pub fn where_found(self) -> String {
        let dig = self
            .seam()
            .map(|(start, on)| format!("Dig >= {start:.1}m on {}.", worlds(on)));
        match (self.outcrop(), dig) {
            (Some(outcrop), Some(dig)) => format!("{outcrop} {dig}"),
            (Some(outcrop), None) => outcrop.to_string(),
            (None, Some(dig)) => dig,
            (None, None) => String::new(),
        }
    }
}

/// Returns the word the hints use for a class of world.
pub fn class_word(class: PlanetClass) -> &'static str {
    match class {
        PlanetClass::Ocean => "ocean",
        PlanetClass::Island => "island",
        PlanetClass::Desert => "desert",
        PlanetClass::Ice => "ice",
        PlanetClass::Lava => "lava",
        PlanetClass::Barren => "barren",
        PlanetClass::GasGiant => "gas giant",
    }
}

/// Returns the worlds of the classes `on` in words: "any solid world" for all six, else the class
/// words joined, as "island, desert or lava worlds".
fn worlds(on: &[PlanetClass]) -> String {
    let solid = PlanetClass::ALL.len() - 1;
    if on.len() >= solid {
        return "any solid world".to_string();
    }
    let words: Vec<&str> = on.iter().map(|class| class_word(*class)).collect();
    match words.split_last() {
        Some((last, [])) => format!("{last} worlds"),
        Some((last, rest)) => format!("{} or {last} worlds", rest.join(", ")),
        None => String::new(),
    }
}

/// Returns the mineral a vein carries at planet position `pos_m`, `depth` metres down, on the planet
/// of `(record, seed)`: picked among the veins open at that depth by their [`RARITY`], one pick per
/// cell of [`VEIN_METRES`] whatever the depth, so a vein keeps its mineral down its band until a
/// deeper seam opens. Nothing on a gas giant. Whether a vein runs there at all is [`Vein`]'s.
pub fn mined_vein(record: &PlanetRecord, seed: u64, pos_m: DVec3, depth: f32) -> Option<Mineral> {
    let mut pool = Mineral::ALL
        .into_iter()
        .filter(|m| m.mined_on(record, depth));
    let total: f32 = pool.clone().map(Mineral::rarity).sum();
    let q = (pos_m / VEIN_METRES).floor();
    let coord = bevy::math::IVec3::new(
        (q.x as i64).rem_euclid(1_000_000) as i32,
        (q.y as i64).rem_euclid(1_000_000) as i32,
        (q.z as i64).rem_euclid(1_000_000) as i32,
    );
    let roll = (cell(seed ^ VEIN_SALT, coord) % (1 << 24)) as f32 / 16_777_216.0 * total;
    let mut reached = 0.0;
    pool.clone()
        .find(|m| {
            reached += m.rarity();
            roll < reached
        })
        .or_else(|| pool.next_back())
}
