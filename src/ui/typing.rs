//! Where typed letters go: [`Typing`], nowhere, into the search of the list or the name of a pin
//! on the map screen, or into the chat over the game, and [`typing`], the run condition that is
//! true while any text entry has the keys, so no other key of the game fires while the player
//! types.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use super::kit::field::TextField;

/// Where the letters typed go. While they go anywhere, the keys of the map (the map key, the
/// engage key, the pin key, the reset key) and every key of play type instead.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub enum Typing {
    /// Nowhere: every key does what it does on the map.
    #[default]
    Off,
    /// Into the search.
    Search,
    /// Into the name of the pin at this index of the list.
    Name(usize, String),
    /// Into the chat, over the game.
    Chat,
}

impl Typing {
    /// Returns true while the letters go nowhere.
    pub fn is_off(&self) -> bool {
        *self == Typing::Off
    }

    /// Returns true while the letters go into the chat.
    pub fn is_chat(&self) -> bool {
        *self == Typing::Chat
    }
}

/// What [`typing`] reads: the focus, the text fields, and where the map sends its letters.
pub type Entry<'w, 's> = (
    Option<Res<'w, InputFocus>>,
    Query<'w, 's, (), With<TextField>>,
    Option<Res<'w, Typing>>,
);

/// Run condition: true while a text entry has the keys: a field of the interface has the focus, or
/// the map screen sends the letters into its search or a pin name, or the chat is open. Every key of the game that is
/// not typing yields to it: gate it with `not(typing)`.
pub fn typing((focus, fields, map): Entry) -> bool {
    let field =
        focus.is_some_and(|focus| focus.get().is_some_and(|entity| fields.contains(entity)));
    field || map.is_some_and(|map| !map.is_off())
}
