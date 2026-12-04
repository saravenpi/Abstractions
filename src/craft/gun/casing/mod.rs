//! Spent casings: a rifle or a carbine throws the case of each round out of its port to the right,
//! spinning. It falls under gravity, bounces off the ground, slides to rest and lies a while. The
//! casings are a fixed pool of [`super::tune::CASINGS`] entities made once, so a long burst takes the
//! place of the oldest and nothing allocates per shot.

mod fly;
mod pool;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub use fly::{Casing, oldest, spent, step, thrown};
pub use pool::{Casings, eject, lying, roll, spawn};

use super::GunKind;

/// Returns how far behind the muzzle the ejection port of a gun of `kind` lies, in metres, for a
/// gun that throws a casing per round: the bolt rifle and the carbine. The others throw none.
pub fn port(kind: GunKind) -> Option<f32> {
    match kind {
        GunKind::MineralRifle => Some(0.5),
        GunKind::BurstCarbine => Some(0.4),
        _ => None,
    }
}
