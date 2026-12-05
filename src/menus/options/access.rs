//! The accessibility tab of the settings: what helps a player see and bear motion, in one place.
//! Mono is with the other output rows on the audio tab, the field of view with the view rows of
//! the graphics tab.

use bevy::prelude::*;

use super::Tab;
use super::field::Field;
use super::pages::page;
use super::preview::picture;
use super::rows::{reset, stepper, toggle};
use crate::ui::{Icon, rows, section, sign};

/// The rows of the Seeing section.
fn seeing() -> impl Bundle {
    children![
        stepper("Interface size", Field::Interface),
        stepper("HUD size", Field::HudSize),
        stepper("Markers over the world", Field::WorldMarkers),
        stepper("Notifications", Field::Toasts),
        toggle("Quest tracker", Field::QuestTracker),
        stepper("Highlight what you aim at", Field::Outline),
        stepper("Hit indicators", Field::HitIndicators),
    ]
}

/// The rows of the Motion section: everything that moves the view or the picture, then the row
/// that resets the tab.
fn motion() -> impl Bundle {
    children![
        toggle("Reduce motion", Field::ReduceMotion),
        toggle("Head bob", Field::HeadBob),
        stepper("Speed effects", Field::SpeedFx),
        stepper("Hitstop", Field::Hitstop),
        stepper("Screen shake", Field::ScreenShake),
        stepper("Flashes", Field::Flashes),
        reset(Tab::Access),
    ]
}

/// Accessibility tab: the settings that help a player see and bear motion, in one place.
/// The crosshair section shows the crosshair over its two rows, as they set it. Each row is
/// here only: none is copied from another tab.
pub fn access(active: Tab) -> impl Bundle {
    let crosshair = children![
        picture(),
        stepper("Crosshair size", Field::CrosshairSize),
        stepper("Crosshair colour", Field::CrosshairColour),
    ];
    let content = children![
        section(Icon::Eye, "Seeing", (rows(), seeing())),
        section(sign::CROSSHAIR, "Crosshair", (rows(), crosshair)),
        section(Icon::Speed, "Motion", (rows(), motion())),
    ];
    page(Tab::Access, active, content)
}
