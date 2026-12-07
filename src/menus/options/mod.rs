//! Settings menu with graphics, controls, ship, audio, general and accessibility tabs, and a
//! controls reference.

mod access;
mod actions;
mod binds;
mod describe;
mod field;
mod fight;
mod fixed;
mod format;
mod hint;
mod icons;
mod lights;
mod names;
mod pages;
mod preview;
mod rebind;
mod reference;
mod reset;
#[cfg(test)]
mod rig;
mod rows;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_binds;
#[cfg(test)]
mod tests_crosshair;
#[cfg(test)]
mod tests_describe;
#[cfg(test)]
mod tests_fixed;
#[cfg(test)]
mod tests_hud_size;
#[cfg(test)]
mod tests_lights;
#[cfg(test)]
mod tests_reset;
#[cfg(test)]
mod tests_size;
#[cfg(test)]
mod tests_voice;
#[cfg(test)]
mod tests_width;
mod view;
mod voice;

use bevy::prelude::*;

#[cfg(test)]
pub(super) use actions::SettingsAction;
#[cfg(test)]
pub(super) use field::{Bind, Field};
#[cfg(test)]
pub(super) use preview::{GROUNDS, HEIGHT};
pub(super) use rebind::capturing;
pub(super) use reference::controls_here;

use crate::ui::Icon;

/// A section of the settings menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Graphics,
    Controls,
    Ship,
    Audio,
    General,
    Access,
    Help,
}

impl Tab {
    /// Every tab, in display order.
    pub const ALL: [Tab; 7] = [
        Tab::Graphics,
        Tab::Controls,
        Tab::Ship,
        Tab::Audio,
        Tab::General,
        Tab::Access,
        Tab::Help,
    ];

    /// Returns the icon and the name shown on the tab. The icon pack has no spacecraft, so the
    /// ship tab wears the paper plane that also marks the ship on the compass. The accessibility
    /// tab is named "Access": the whole word does not fit the three grid columns of the tabs.
    pub fn face(self) -> (Option<Icon>, &'static str) {
        match self {
            Tab::Graphics => (Some(Icon::Monitor), "Graphics"),
            Tab::Controls => (Some(Icon::Keyboard), "Controls"),
            Tab::Ship => (Some(Icon::ShipParked), "Ship"),
            Tab::Audio => (Some(Icon::Volume), "Audio"),
            Tab::General => (Some(Icon::Settings), "General"),
            Tab::Access => (Some(Icon::Eye), "Access"),
            Tab::Help => (Some(Icon::Info), "Reference"),
        }
    }
}

/// The section currently shown. It is kept between visits.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SettingsTab(pub Tab);

/// Registers the settings menu systems.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<SettingsTab>().add_plugins((
        view::plugin,
        actions::plugin,
        rebind::plugin,
        hint::plugin,
        voice::plugin,
    ));
}
