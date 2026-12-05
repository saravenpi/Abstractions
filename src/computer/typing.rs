//! Where the letters typed on the map screen go: nowhere, into the search of the list, or into
//! the name of a pin. The map screen reads the keys; this is only the state they share.

use bevy::prelude::*;

/// Where the letters typed on the map screen go. While they go anywhere, the keys of the map
/// (the map key, the engage key, the pin key, the reset key) type instead.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub enum Typing {
    /// Nowhere: every key does what it does on the map.
    #[default]
    Off,
    /// Into the search.
    Search,
    /// Into the name of the pin at this index of the list.
    Name(usize, String),
}

impl Typing {
    /// Returns true while the letters go nowhere.
    pub fn is_off(&self) -> bool {
        *self == Typing::Off
    }
}
