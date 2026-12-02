//! The accessibility tab of the settings: what helps a player see, bear motion and hear, in
//! one place.

use bevy::prelude::*;

use super::Tab;
use super::field::Field;
use super::pages::page;
use super::preview::picture;
use super::rows::{stepper, toggle};
use crate::ui::{Icon, rows, section, sign};

/// The rows of the Seeing section. The row of the tracker belongs here, after the toasts, when
/// its setting lands.
fn seeing() -> impl Bundle {
    children![
        stepper("Interface size", Field::Interface),
        stepper("Markers over the world", Field::WorldMarkers),
        stepper("Toasts", Field::Toasts),
        stepper("Outline", Field::Outline),
        stepper("Hit indicators", Field::HitIndicators),
    ]
}

/// The rows of the Motion section: everything that moves the view or the picture.
fn motion() -> impl Bundle {
    children![
        toggle("Reduce motion", Field::ReduceMotion),
        toggle("Head bob", Field::HeadBob),
        stepper("Speed effects", Field::SpeedFx),
        stepper("Hitstop", Field::Hitstop),
        stepper("Field of view", Field::Fov),
        stepper("Screen shake", Field::ScreenShake),
        stepper("Flashes", Field::Flashes),
    ]
}

/// Accessibility tab: the settings that help a player see, bear motion and hear, in one place.
/// The crosshair section shows the crosshair over its two rows, as they set it. Each row is
/// here only: none is copied from another tab.
pub fn access(active: Tab) -> impl Bundle {
    let crosshair = children![
        picture(),
        stepper("Crosshair size", Field::CrosshairSize),
        stepper("Crosshair colour", Field::CrosshairColour),
    ];
    let hearing = children![toggle("Mono", Field::Mono)];
    let content = children![
        section(Icon::Eye, "Seeing", (rows(), seeing())),
        section(sign::CROSSHAIR, "Crosshair", (rows(), crosshair)),
        section(Icon::Speed, "Motion", (rows(), motion())),
        section(Icon::Volume, "Hearing", (rows(), hearing)),
    ];
    page(Tab::Access, active, content)
}
