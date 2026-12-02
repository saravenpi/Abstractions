//! The firearm chassis: what each kind is called, what it loads, and its handling numbers.
//!
//! Each kind has one job. The pistol is the light sidearm, the rifle the long single shot, the
//! shotgun the close spread, the burst carbine the steady mid-range stream, the charge beam a
//! held charge that punishes a miss, the launcher a slow shell that blasts an area, and the bow a
//! quiet draw that rewards patience. Distinct roles, as each of the weapons of Dead Cells feels
//! different
//! (https://www.gamedeveloper.com/design/designing-each-of-the-50-weapons-in-i-dead-cells-i-to-feel-distinctive).

use serde::{Deserialize, Serialize};

use super::spec::GunStats;
use crate::craft::matter::{ChargeKind, Mineral, Stuff, WoodKind};

/// Kind of craftable firearm. New kinds go at the end: saves and the wire keep the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GunKind {
    /// Starter one-handed single-shot mineral flintlock pistol.
    FlintlockPistol,
    /// Two-handed four-round bolt-action mineral rifle with crystal sights.
    MineralRifle,
    /// Two-handed double-barrelled shotgun throwing a spread of pellets.
    Shotgun,
    /// Two-handed carbine firing three rounds per pull.
    BurstCarbine,
    /// Two-handed crystal emitter charged by holding the trigger.
    ChargeBeam,
    /// Shoulder tube lobbing a brimstone shell that blasts where it stops.
    Launcher,
    /// Recurve bow drawn by holding the trigger, loosing sticks as arrows.
    Bow,
}

/// What a firearm is loaded with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ammo {
    /// Mineral bullets of any stone.
    Bullet,
    /// Crystals spent as power cells.
    Cell,
    /// Brimstone powder packed as shells.
    Shell,
    /// Sticks loosed as arrows, tipped with flint.
    Arrow,
}

/// The crystals a charge beam spends as cells, weakest first.
pub const CELLS: [Mineral; 5] = [
    Mineral::Quartz,
    Mineral::Amethyst,
    Mineral::Corundum,
    Mineral::Moissanite,
    Mineral::Lonsdaleite,
];

impl Ammo {
    /// Returns the minerals a round of this ammo can be: the mineral the gun keeps as loaded.
    pub fn minerals(self) -> &'static [Mineral] {
        match self {
            Ammo::Bullet => &Mineral::ALL,
            Ammo::Cell => &CELLS,
            Ammo::Shell => &[Mineral::Brimstone],
            Ammo::Arrow => &[Mineral::Flint],
        }
    }

    /// Returns the stuff in the pack a round of `mineral` is taken from.
    pub fn stuff(self, mineral: Mineral) -> Stuff {
        match self {
            Ammo::Bullet => Stuff::Bullet(mineral),
            Ammo::Cell => Stuff::Mineral(mineral),
            Ammo::Shell => Stuff::Charge(ChargeKind::BrimstonePowder),
            Ammo::Arrow => Stuff::Wood(WoodKind::Stick),
        }
    }
}

/// Every firearm kind, in wire order.
pub const KINDS: [GunKind; 7] = [
    GunKind::FlintlockPistol,
    GunKind::MineralRifle,
    GunKind::Shotgun,
    GunKind::BurstCarbine,
    GunKind::ChargeBeam,
    GunKind::Launcher,
    GunKind::Bow,
];

/// A plain trigger profile, the base the other kinds change.
const PLAIN: GunStats = GunStats {
    capacity: 1,
    two_handed: true,
    speed: 110.0,
    damage: 38.0,
    cadence: 0.45,
    reload: 1.3,
    base_mass: 1.35,
    pellets: 1,
    burst: 1,
    spread: 0.022,
    kick: 0.75,
    charge: 0.0,
    blast: 0.0,
    ammo: Ammo::Bullet,
};

/// Handling of every kind, in [`KINDS`] order.
const STATS: [GunStats; 7] = [
    GunStats {
        two_handed: false,
        ..PLAIN
    },
    GunStats {
        capacity: 4,
        speed: 185.0,
        damage: 72.0,
        cadence: 0.55,
        reload: 1.9,
        base_mass: 3.1,
        kick: 1.0,
        ..PLAIN
    },
    GunStats {
        capacity: 2,
        speed: 95.0,
        damage: 11.0,
        cadence: 0.35,
        reload: 2.2,
        base_mass: 3.4,
        pellets: 8,
        spread: 0.075,
        kick: 1.4,
        ..PLAIN
    },
    GunStats {
        capacity: 12,
        speed: 150.0,
        damage: 24.0,
        cadence: 0.5,
        reload: 2.0,
        base_mass: 2.6,
        burst: 3,
        spread: 0.018,
        kick: 0.45,
        ..PLAIN
    },
    GunStats {
        capacity: 3,
        speed: 900.0,
        damage: 120.0,
        cadence: 0.8,
        reload: 2.4,
        base_mass: 3.0,
        spread: 0.004,
        kick: 0.6,
        charge: 1.2,
        ammo: Ammo::Cell,
        ..PLAIN
    },
    GunStats {
        speed: 38.0,
        damage: 60.0,
        cadence: 1.0,
        reload: 2.6,
        base_mass: 4.2,
        spread: 0.01,
        kick: 1.6,
        blast: 3.5,
        ammo: Ammo::Shell,
        ..PLAIN
    },
    GunStats {
        speed: 55.0,
        damage: 40.0,
        cadence: 0.3,
        reload: 0.6,
        base_mass: 0.9,
        spread: 0.006,
        kick: 0.15,
        charge: 0.9,
        ammo: Ammo::Arrow,
        ..PLAIN
    },
];

impl GunKind {
    /// Returns the weapon family of this gun, shared by the movesets of the animation and the
    /// gunshot sounds: 8 sidearm, 9 rifle (the burst carbine too), 10 shotgun, 11 charge beam,
    /// 12 launcher, 13 bow.
    pub const fn family(self) -> u8 {
        match self {
            GunKind::FlintlockPistol => 8,
            GunKind::MineralRifle | GunKind::BurstCarbine => 9,
            GunKind::Shotgun => 10,
            GunKind::ChargeBeam => 11,
            GunKind::Launcher => 12,
            GunKind::Bow => 13,
        }
    }

    /// Returns the ballistic and physical stats of `self`.
    pub fn stats(self) -> GunStats {
        STATS[self as usize]
    }

    /// Returns the plain word the kind is called by.
    pub fn word(self) -> &'static str {
        match self {
            GunKind::FlintlockPistol => "pistol",
            GunKind::MineralRifle => "rifle",
            GunKind::Shotgun => "shotgun",
            GunKind::BurstCarbine => "burst carbine",
            GunKind::ChargeBeam => "charge beam",
            GunKind::Launcher => "launcher",
            GunKind::Bow => "bow",
        }
    }

    /// Returns the share the field of view narrows by when aimed down the sights, 0 to 1.
    pub fn zoom(self) -> f32 {
        match self {
            GunKind::FlintlockPistol => 0.22,
            GunKind::MineralRifle => 0.38,
            GunKind::Shotgun => 0.15,
            GunKind::BurstCarbine => 0.3,
            GunKind::ChargeBeam => 0.45,
            GunKind::Launcher => 0.25,
            GunKind::Bow => 0.2,
        }
    }

    /// Returns the size of the gun as it lies on the ground, in metres across, up and along.
    pub fn lying(self) -> [f32; 3] {
        match self {
            GunKind::FlintlockPistol => [0.06, 0.14, 0.34],
            GunKind::MineralRifle => [0.07, 0.16, 0.92],
            GunKind::Shotgun => [0.08, 0.15, 0.9],
            GunKind::BurstCarbine => [0.06, 0.2, 0.74],
            GunKind::ChargeBeam => [0.09, 0.16, 0.96],
            GunKind::Launcher => [0.12, 0.2, 0.78],
            GunKind::Bow => [0.06, 0.1, 1.06],
        }
    }
}
