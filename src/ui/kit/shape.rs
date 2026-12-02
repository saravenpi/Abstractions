//! The shapes of the kit: the one place that rounds a corner, always by a radius token, and the
//! heights of controls. Containers are rounded and buttons are pills. Nothing has a border: fill,
//! tone and space tell things apart.

use bevy::prelude::*;

use crate::ui::theme;

/// Height of a control: a button, a tab, a row of one line. The smallest hit target.
pub const CONTROL: f32 = theme::ROW_HEIGHT;

/// Height of a large control: the one main action of a screen.
pub const CONTROL_LARGE: f32 = theme::LINE_HEADING;

/// How much a corner is rounded. Each step is a radius token of the theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Radius {
    /// A small mark: [`theme::RADIUS_S`].
    Small,
    /// A row, a field, a tab, a tooltip: [`theme::RADIUS_M`].
    Medium,
    /// A container, such as a card or a dialog: [`theme::RADIUS_L`].
    Large,
    /// A button, a badge, a track: [`theme::RADIUS_PILL`].
    Pill,
}

impl Radius {
    /// Every step, smallest first.
    pub const ALL: [Radius; 4] = [Radius::Small, Radius::Medium, Radius::Large, Radius::Pill];

    /// Returns the radius in pixels.
    pub const fn pixels(self) -> f32 {
        match self {
            Radius::Small => theme::RADIUS_S,
            Radius::Medium => theme::RADIUS_M,
            Radius::Large => theme::RADIUS_L,
            Radius::Pill => theme::RADIUS_PILL,
        }
    }
}

/// Returns the four corners rounded by `radius`. Every rounded node of the game gets its corners
/// here, so a radius is always a token.
pub const fn round(radius: Radius) -> BorderRadius {
    let by = radius.pixels();
    BorderRadius::px(by, by, by, by)
}

/// Returns whether `corners` are square or one of the steps of [`Radius`].
pub fn on_scale(corners: BorderRadius) -> bool {
    corners == BorderRadius::ZERO || Radius::ALL.into_iter().any(|step| corners == round(step))
}
