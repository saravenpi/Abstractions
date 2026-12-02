//! The look of a toast: the surface of its chip, and the colour and size of its words by weight.
//! [`surface`] is the one place that says what a toast lies on.

use bevy::prelude::*;

use crate::ui::{Role, Weight, theme};

/// Pixels of the corner radius of a chip: the radius of cards, tooltips and toasts.
const RADIUS: f32 = theme::RADIUS_M;

/// Returns the surface of a chip: its fill and the radius of its corners in pixels. It is the one
/// place that says what a toast lies on, and it has no edge line.
pub fn surface() -> (Color, f32) {
    (theme::PANEL, RADIUS)
}

/// Which words of a chip a text holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The picture.
    Icon,
    /// What happened.
    Title,
    /// The line under the title.
    Detail,
}

/// Returns the colour of the `kind` words of a toast of `weight`: the warning colour for the icon
/// and title of one the player should act on, the secondary tone for a detail, on its chip.
pub fn colour(kind: Kind, weight: Weight) -> Color {
    match (kind, weight) {
        (Kind::Detail, _) => theme::TEXT_2,
        (_, Weight::Warn) => theme::WARN,
        _ => theme::TEXT,
    }
}

/// Returns the size in pixels of the `kind` words of a toast of `weight`: a rare one has a larger
/// icon and title.
pub fn size(kind: Kind, weight: Weight) -> f32 {
    match (kind, weight) {
        (Kind::Icon, Weight::Great) => theme::ICON,
        (Kind::Icon, _) => theme::ICON_SMALL,
        (Kind::Title, Weight::Great) => Role::Body.size(),
        _ => Role::Small.size(),
    }
}
