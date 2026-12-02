//! The next kind of round a gun can load: after the one picked, the first kind it fires that the
//! pack holds, the plain round always. The load key picks it, and the hotbar offers it.

use super::load::{LOADS, Load, fits};
use super::spec::Gun;
use crate::craft::Pack;
use crate::craft::matter::Stuff;

/// Returns the next kind of round after the one picked for `gun` that it fires and that `pack`
/// holds, the plain round always, or nothing when there is no other.
pub fn next_load(pack: &Pack, gun: &Gun) -> Option<Load> {
    let (kind, pick) = (gun.kind, gun.pick);
    let ammo = kind.stats().ammo;
    let held = |load: &Load| {
        fits(kind, *load) && (*load == Load::Plain || pack.count_of(&Stuff::Round(ammo, *load)) > 0)
    };
    (1..LOADS.len())
        .map(|step| LOADS[(pick as usize + step) % LOADS.len()])
        .find(held)
}
