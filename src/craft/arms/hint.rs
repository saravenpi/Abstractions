//! Effect hints: what each weapon asks of the combat effects, so a hit, a swing or a shot of one
//! family looks like it. The effects read these with the `crate::combat` messages; nothing here
//! draws.

use crate::combat::{Blow, Weight};

/// The trail a swing leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trail {
    /// No trail: a thrust or a gun.
    None,
    /// A thin bright line: a knife or a sword.
    Thin,
    /// A broad arc: a greatsword, a glaive, an axe.
    Broad,
    /// A heavy smear with dust: a hammer, a maul, a club.
    Heavy,
}

/// What leaves the muzzle when a gun fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Muzzle {
    /// Nothing: a hand weapon.
    None,
    /// A short flash and smoke: pistol, rifle, carbine.
    Flash,
    /// A wide flash and a cloud: the shotgun.
    Burst,
    /// A glow that builds while charging and a bright core: the charge beam.
    Glow,
    /// A thump and a smoke ring: the launcher.
    Thump,
    /// A string snap and no flash: the bow.
    Snap,
}

/// The effect hints of one weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hint {
    /// What kind of blow it lands.
    pub blow: Blow,
    /// How hard a light move or a plain shot lands.
    pub light: Weight,
    /// How hard a heavy move or a full charge lands.
    pub heavy: Weight,
    /// The trail of its swing.
    pub trail: Trail,
    /// What leaves its muzzle.
    pub muzzle: Muzzle,
    /// Whether it throws out a spent case or a shell when it fires.
    pub casing: bool,
}

/// Returns the hint of a hand weapon landing `blow`, `light` and `heavy`, leaving `trail`.
pub const fn hand(blow: Blow, [light, heavy]: [Weight; 2], trail: Trail) -> Hint {
    Hint {
        blow,
        light,
        heavy,
        trail,
        muzzle: Muzzle::None,
        casing: false,
    }
}

/// Returns the hint of a gun landing `blow`, `light` and `heavy`, with `muzzle` and a `casing`.
pub const fn gun(blow: Blow, [light, heavy]: [Weight; 2], muzzle: Muzzle, casing: bool) -> Hint {
    Hint {
        blow,
        light,
        heavy,
        trail: Trail::None,
        muzzle,
        casing,
    }
}
