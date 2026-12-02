//! Reading a firearm kept as postcard bytes in a chest or on the ground, in the layout of today or
//! in the layout of 0.13.
//!
//! Postcard writes the fields of a struct in order with no count, so `#[serde(default)]` never
//! fills a field an older game did not write: the read fails instead. A gun written by 0.13 has
//! six fields, one written since has eight. [`read`] tries today's layout, then [`GunV13`].

use abstractions_net::wire::decode;
use serde::{Deserialize, Serialize};

use super::kinds::GunKind;
use super::load::Load;
use super::spec::Gun;
use crate::craft::matter::Mineral;

/// A firearm as 0.13 wrote it: the fields of [`Gun`] before it carried a load and a pick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GunV13 {
    /// Pack-unique id matching crafted tool ids.
    pub id: u32,
    /// The chassis.
    pub kind: GunKind,
    /// Primary mineral forged into the barrel.
    pub barrel: Mineral,
    /// Rounds currently chambered or loaded.
    pub loaded: u8,
    /// Mineral of the currently loaded rounds, if any.
    pub ammo: Option<Mineral>,
    /// Cumulative wear from 0 (new) to 1 (fouled or worn).
    pub wear: f32,
}

impl From<GunV13> for Gun {
    /// Returns the gun of today for a 0.13 gun: whatever it holds is a plain round.
    fn from(old: GunV13) -> Self {
        Self {
            id: old.id,
            kind: old.kind,
            barrel: old.barrel,
            loaded: old.loaded,
            ammo: old.ammo,
            wear: old.wear,
            load: Load::Plain,
            pick: Load::Plain,
        }
    }
}

/// Returns the gun held in the length-prefixed postcard `bytes` of at most `cap` bytes, written by
/// this version or by 0.13, or nothing when they hold neither.
pub fn read(bytes: &[u8], cap: usize) -> Option<Gun> {
    decode::<Gun>(bytes, cap)
        .ok()
        .flatten()
        .map(|(gun, _)| gun)
        .or_else(|| {
            decode::<GunV13>(bytes, cap)
                .ok()
                .flatten()
                .map(|(old, _)| old.into())
        })
}
