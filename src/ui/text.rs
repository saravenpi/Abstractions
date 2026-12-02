//! Text: the one way to make it. A text has a role, which sets its size and its line height,
//! and a paint: a colour token of the theme, or a tone that follows the button around it.

use bevy::prelude::*;

use super::role::Role;
use super::style::Tone;

/// What colours a text: a colour token of the theme for a text that never changes, or a
/// [`Tone`] for a text that follows the look of the button around it.
pub trait Paint {
    /// Returns what the text entity carries for its colour.
    fn paint(self) -> impl Bundle;
}

impl Paint for Color {
    /// Returns the colour as the fixed colour of the text.
    fn paint(self) -> impl Bundle {
        TextColor(self)
    }
}

impl Paint for Tone {
    /// Returns the tone, which the painter of the buttons turns into a colour.
    fn paint(self) -> impl Bundle {
        self
    }
}

/// Text of `role`, coloured by `paint`: a colour token or a [`Tone`]. It wraps inside its box.
/// This is the one way to make text; [`label`] is the same text kept on one line.
pub fn text(content: impl Into<String>, role: Role, paint: impl Paint) -> impl Bundle {
    (Text::new(content), role.font(), role, paint.paint())
}

/// Text of `role` on one line: it never wraps. Use it in a button, a row and a line.
pub fn label(content: impl Into<String>, role: Role, paint: impl Paint) -> impl Bundle {
    (text(content, role, paint), TextLayout::no_wrap())
}
