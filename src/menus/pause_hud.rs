//! The parts of the pause page: its heading with the save notice, the line that names the
//! world or the session, the column of entries, the controls of where the player is, and its
//! footer.

use bevy::prelude::*;

use super::Nav;
use crate::net::Session;
use crate::saves::{ActiveWorld, SavedFlash};
use crate::ui::{
    Cancels, Role, back, hints, legend, page_foot, page_head, page_status, page_title, scroll_area,
    sections, text, theme,
};
use crate::world::WorldSeed;

/// Grid columns of the column of entries: room for the longest, "Save and quit the game", with
/// its icon and its chevron (344 pixels of the 368).
const ENTRIES: u32 = 5;

/// Grid columns of the column of controls. With the entries, the gutter and the screen edges it
/// takes 912 pixels, as the settings do, which the narrowest layout holds.
const CONTROLS: u32 = 6;

/// The keys of the page, shown in its footer after Resume.
const HINTS: [(&str, &str); 2] = [("Choose", "Up Down"), ("Open", "Enter")];

/// Marks the "Saved" notice.
#[derive(Component)]
pub struct SavedLabel;

/// Returns the corner text: the LAN address and key while hosting, the server while joined, and
/// otherwise the world name and seed, or the seed alone.
pub fn corner_text(
    session: &Session,
    active: Option<&ActiveWorld>,
    seed: Option<&WorldSeed>,
) -> String {
    match (session, active, seed) {
        (Session::Hosting { lan_address, key }, _, _) => {
            format!("Hosting on {lan_address} - key {key}")
        }
        (Session::Joined { address, name }, _, _) => format!("{name} - {address}"),
        (_, Some(active), _) => format!("{} - seed {}", active.0.save.name, active.0.save.seed),
        (_, None, Some(seed)) => format!("Seed {}", seed.0),
        (_, None, None) => String::new(),
    }
}

/// The heading zone: "Paused", and "Saved" at its right end, hidden until a save happens.
pub fn head() -> impl Bundle {
    let saved = (SavedLabel, page_status("Saved"), Visibility::Hidden);
    page_head(children![page_title("Paused"), saved])
}

/// The column of the entries, [`ENTRIES`] grid columns wide.
pub fn entries_column() -> impl Bundle {
    Node {
        width: px(theme::span(ENTRIES)),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

/// The line above the entries that says which world or which session this is. It wraps.
pub fn state_line(content: String) -> impl Bundle {
    let node = Node {
        padding: UiRect::horizontal(px(theme::INSET)),
        margin: UiRect::bottom(px(theme::S3)),
        ..default()
    };
    (text(content, Role::Small, theme::TEXT_2), node)
}

/// The column of the controls of where the player is: `keys`, a section, scrolling in the
/// height the window leaves.
pub fn controls_column(keys: impl Bundle) -> impl Bundle {
    let node = Node {
        width: px(theme::span(CONTROLS)),
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let all = children![(sections(), children![keys])];
    (node, children![scroll_area(all)])
}

/// The footer zone: Resume first, then the keys of the page.
pub fn foot() -> impl Bundle {
    page_foot(children![
        (back("Resume"), Nav::Resume, Cancels),
        legend(hints(&HINTS))
    ])
}

/// Shows the notice while the save flash lasts.
pub fn show_saved(flash: Res<SavedFlash>, mut labels: Query<&mut Visibility, With<SavedLabel>>) {
    let wanted = if flash.0 > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut labels {
        visibility.set_if_neq(wanted);
    }
}
