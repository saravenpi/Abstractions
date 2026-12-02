//! Firearm data specifications: the handling profile of a chassis and the gun kept in the pack.

use serde::{Deserialize, Serialize};

use super::kinds::{Ammo, GunKind};
use super::load::Load;
use crate::craft::matter::Mineral;

/// Ballistic and handling profile of one firearm kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunStats {
    /// Rounds held in chamber or magazine.
    pub capacity: u8,
    /// True when the firearm is gripped with both hands.
    pub two_handed: bool,
    /// Muzzle velocity in metres per second, at full draw or charge.
    pub speed: f32,
    /// Base damage per projectile before mineral modifiers, at full draw or charge.
    pub damage: f32,
    /// Seconds between trigger pulls, or between bursts.
    pub cadence: f32,
    /// Seconds to reload from the pack.
    pub reload: f32,
    /// Empty mass in kilograms before barrel density scaling.
    pub base_mass: f32,
    /// Projectiles one round throws: more than one is a spread of pellets.
    pub pellets: u8,
    /// Rounds one trigger pull fires, [`super::tune::BURST_GAP`] apart.
    pub burst: u8,
    /// Half-angle of the hip-fire cone, in radians.
    pub spread: f32,
    /// Recoil impulse given to the recoil spring, unitless (the rifle is 1).
    pub kick: f32,
    /// Seconds of holding the trigger to reach full draw or charge, or 0 for a plain trigger.
    pub charge: f32,
    /// Radius of the blast where the projectile stops, in metres, or 0 for none.
    pub blast: f32,
    /// What the gun is loaded with.
    pub ammo: Ammo,
}

/// One crafted firearm in the player's pack or on the ground.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gun {
    /// Pack-unique id matching crafted tool ids.
    pub id: u32,
    /// The chassis.
    pub kind: GunKind,
    /// Primary mineral forged into the barrel.
    pub barrel: Mineral,
    /// Rounds currently chambered/loaded (`0..=kind.stats().capacity`).
    pub loaded: u8,
    /// Mineral of the currently loaded rounds, if any.
    pub ammo: Option<Mineral>,
    /// Cumulative wear from 0 (new) to 1 (fouled/worn).
    pub wear: f32,
    /// Kind of the rounds loaded, when any are.
    #[serde(default)]
    pub load: Load,
    /// Kind of round the player picked: the next reload loads it.
    #[serde(default)]
    pub pick: Load,
}

impl Gun {
    /// Returns a freshly crafted unloaded firearm.
    pub fn new(id: u32, kind: GunKind, barrel: Mineral) -> Self {
        Self {
            id,
            kind,
            barrel,
            loaded: 0,
            ammo: None,
            wear: 0.0,
            load: Load::Plain,
            pick: Load::Plain,
        }
    }

    /// Returns total mass in kilograms scaled mildly by barrel density.
    pub fn mass(&self) -> f32 {
        let ratio = (self.barrel.material().density / 3000.0).clamp(0.7, 1.45);
        self.kind.stats().base_mass * (0.7 + 0.3 * ratio)
    }

    /// Returns a human-readable item name: the barrel mineral and the chassis, or the bow alone.
    pub fn name(&self) -> String {
        let m = match self.barrel {
            Mineral::Basalt => "basalt",
            Mineral::Flint => "flint",
            Mineral::Ironstone => "ironstone",
            Mineral::Siderite => "siderite",
            Mineral::Copper => "copper",
            Mineral::Cobaltite => "cobaltite",
            Mineral::Ilmenite => "ilmenite",
            Mineral::Pyrite => "pyrite",
            Mineral::Galena => "galena",
            Mineral::Chromite => "chromite",
            Mineral::Wolframite => "tungsten",
            Mineral::Corundum => "corundum",
            Mineral::Osmium => "osmium",
            Mineral::Moissanite => "carbide",
            Mineral::Lonsdaleite => "lonsdaleite",
            Mineral::Quartz => "quartz",
            Mineral::Amethyst => "amethyst",
            _ => "mineral",
        };
        match self.kind {
            GunKind::Bow => "bow".to_string(),
            kind => format!("{m} {}", kind.word()),
        }
    }
}
