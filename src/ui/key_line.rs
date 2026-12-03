//! The words of a text that names keys, with the keys it names.

use std::borrow::Cow;

use bevy::prelude::*;

use super::keycap::{CLOSE, OPEN, mark};
use crate::settings::{KeyLabels, Keymap};

/// One key named by a [`KeyLine`].
#[derive(Clone, Copy)]
pub enum KeySlot {
    /// A key that no setting moves.
    Fixed(KeyCode),
    /// The key bound to an action, read from the bindings.
    Bound(fn(&Keymap) -> KeyCode),
    /// A control that is not a key of the keyboard, named in words: a mouse button or a gesture,
    /// such as "Right click" or "Wheel".
    Named(&'static str),
}

impl From<KeyCode> for KeySlot {
    fn from(key: KeyCode) -> Self {
        KeySlot::Fixed(key)
    }
}

/// Returns the slot of the key bound to an action, as in `bound(|keys| keys.map)`.
pub fn bound(of: fn(&Keymap) -> KeyCode) -> KeySlot {
    KeySlot::Bound(of)
}

/// The words of a text that names keys. Each `{}` of the template is the label of the next key,
/// as the layout of the player prints it. [`super::keys::write`] keeps the keycaps of its entity
/// up to date when a binding or a label changes.
#[derive(Component, Clone)]
pub struct KeyLine {
    /// The words, with a `{}` where each key is named.
    template: Cow<'static, str>,
    /// The keys named, in the order of the template.
    keys: Vec<KeySlot>,
}

impl KeyLine {
    /// Returns the line of `template` that names `keys`.
    pub fn new(
        template: impl Into<Cow<'static, str>>,
        keys: impl IntoIterator<Item = KeySlot>,
    ) -> Self {
        Self {
            template: template.into(),
            keys: keys.into_iter().collect(),
        }
    }

    /// Returns the words under the bindings `map` and the labels `labels`, each key marked so
    /// that it is drawn as a keycap: see [`mark`].
    pub fn marked(&self, map: &Keymap, labels: &KeyLabels) -> String {
        let mut parts = self.template.split("{}");
        let mut out = parts.next().unwrap_or_default().to_string();
        for (part, slot) in parts.zip(&self.keys) {
            let name = match *slot {
                KeySlot::Fixed(key) => labels.label(key),
                KeySlot::Bound(of) => labels.label(of(map)),
                KeySlot::Named(name) => name.to_string(),
            };
            out.push_str(&mark(&name));
            out.push_str(part);
        }
        out
    }

    /// Returns the words under the bindings `map` and the labels `labels`, each key a plain word.
    pub fn words(&self, map: &Keymap, labels: &KeyLabels) -> String {
        self.marked(map, labels).replace([OPEN, CLOSE], "")
    }
}

impl From<String> for KeyLine {
    fn from(words: String) -> Self {
        KeyLine::new(words, [])
    }
}

impl From<&'static str> for KeyLine {
    fn from(words: &'static str) -> Self {
        KeyLine::new(words, [])
    }
}

impl From<KeyCode> for KeyLine {
    fn from(key: KeyCode) -> Self {
        KeyLine::new("{}", [KeySlot::Fixed(key)])
    }
}
