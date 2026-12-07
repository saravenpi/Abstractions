//! The kind of a placed prop between the game and the wire.

use abstractions_net::chest::PlaceableKind as NetKind;

use crate::craft::matter::PlaceableKind;

/// Converts a game [`PlaceableKind`] into its network wire equivalent.
pub fn to_net_kind(kind: PlaceableKind) -> NetKind {
    match kind {
        PlaceableKind::Chest => NetKind::Chest,
        PlaceableKind::Torch => NetKind::Torch,
        PlaceableKind::Workbench => NetKind::Workbench,
    }
}

/// Converts a network wire [`NetKind`] back into a game [`PlaceableKind`]. A ship hold is no item
/// and never goes into a pack: it reads as the chest it is built like.
pub fn from_net_kind(kind: NetKind) -> PlaceableKind {
    match kind {
        NetKind::Chest | NetKind::Hold => PlaceableKind::Chest,
        NetKind::Torch => PlaceableKind::Torch,
        NetKind::Workbench => PlaceableKind::Workbench,
    }
}
