//! User settings: loading, saving and applying them.
//!
//! Read settings with `Res<Persistent<Settings>>`. Change them with
//! `ResMut<Persistent<Settings>>` and call `persist()` to save.

mod aa;
mod apply;
mod audio;
mod combat;
mod crosshair;
mod flashes;
mod gameplay;
mod grass;
mod hints;
mod hud_size;
mod indicators;
mod layout;
mod lighting;
mod markers;
mod model;
mod moved;
mod outline;
mod prefs;
mod reflect;
mod servers;
mod shadows;
mod shake;
mod ship_keys;
mod steps;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cloud_shade;
#[cfg(test)]
mod tests_combat;
#[cfg(test)]
mod tests_crosshair;
#[cfg(test)]
mod tests_hints;
#[cfg(test)]
mod tests_indicators;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_lighting;
#[cfg(test)]
mod tests_markers;
#[cfg(test)]
mod tests_motion;
#[cfg(test)]
mod tests_moved;
#[cfg(test)]
mod tests_outline;
#[cfg(test)]
mod tests_prefs;
#[cfg(test)]
mod tests_reflect;
#[cfg(test)]
mod tests_removed;
#[cfg(test)]
mod tests_servers;
#[cfg(test)]
mod tests_ship_keys;
#[cfg(test)]
mod tests_view;
#[cfg(test)]
mod tests_voice;
mod toasts;
mod voice;

pub use aa::AntiAliasing;
pub use audio::{Audio, Chatter, Range};
pub use bevy_persistent::Persistent;
pub use combat::Combat;
pub use crosshair::{Crosshair, CrosshairColour};
pub use flashes::Flashes;
pub use gameplay::{Gameplay, InterfaceSize, SmallLife};
pub use grass::GrassDensity;
pub use hints::GuideHints;
pub use hud_size::{HUD_SIZES, HUD_USUAL, hud_factor, hud_moved};
pub use indicators::HitIndicators;
#[cfg(test)]
pub(crate) use layout::plugin as key_labels;
pub use layout::{KeyLabels, LABEL_CHARS, Labels, Layout};
pub use lighting::{Lighting, Quality};
pub use markers::WorldMarkers;
pub use model::{Controls, Graphics, Keymap, Settings, WorldPrefs};
pub use outline::Outline;
pub use reflect::Reflections;
pub use servers::{SavedServer, default_servers};
pub use shadows::{ShadowDetail, ShadowReach};
pub use shake::Shake;
pub use ship_keys::ShipKeys;
pub use steps::render_step;
pub use toasts::Toasts;
pub use voice::{PEER_MAX, Peer, Peers};

use bevy::prelude::*;
use bevy_persistent::StorageFormat;

/// Returns the game's directory inside the platform config directory.
pub fn config_dir() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("abstractions")
}

/// Loads settings from a file, falling back to defaults when missing or broken.
fn load_from(path: std::path::PathBuf) -> Persistent<Settings> {
    Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(path)
        .default(Settings::default())
        .revertible(true)
        .revert_to_default_on_deserialization_errors(true)
        .build()
        .expect("settings storage must be writable")
}

/// Loads the saved settings from the config directory.
///
/// Call it once and insert the result as a resource before the plugins that read it.
pub fn load() -> Persistent<Settings> {
    load_from(config_dir().join("settings.toml"))
}

/// Registers the systems that apply the settings and the labels of the keys. The settings
/// themselves come from [`load`].
pub(super) fn plugin(app: &mut App) {
    app.add_plugins((apply::plugin, prefs::plugin, layout::plugin));
}
