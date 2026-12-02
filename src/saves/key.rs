//! The name of the files a player keeps on this machine for a world that lives on a server: what is
//! theirs alone there, such as their journey and their field guide.

use super::model::WorldSave;

/// Returns the name that tells the server world `save` from every other on this machine: its seed,
/// its home and a number made from its name, so two servers that run the same seed do not share a
/// file. The number is the FNV-1a hash of the name, which is the same on every machine and version.
pub fn server_key(save: &WorldSave) -> String {
    let mix = |hash: u64, byte: &u8| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    let name = save.name.as_bytes().iter().fold(0xcbf2_9ce4_8422_2325, mix);
    format!("{}-{}-{name:016x}", save.seed, save.home)
}
