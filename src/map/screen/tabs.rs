//! The bar of tabs over the map: one tab for each level, from the surface out to the
//! galaxies, each with its key and the name of the place it shows. The open tab is the
//! selected one, so the bar is also the path to where the map looks. Back stands at its end.

use bevy::prelude::*;

use super::frame::TabsBar;
use super::keys::{BACK_KEY, LEVEL_KEYS};
use super::levels::{self, LEVELS, TITLES};
use super::offers::Act;
use crate::map::nav::{Nav, Place};
use crate::ui::{
    CONTROL, Icon, KEY_GAP, Role, Selected, Skin, Tone, frame, key_button, key_cap, label, spacer,
    theme,
};
use crate::universe::Universe;

/// Marks the tab of the level at this index, from the surface out.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabButton(pub usize);

/// What a tab says while its level has no place: no world was opened under the level shown.
pub const NO_WORLD: &str = "open a world first";

/// Returns what the tab of the level `index` says: its level and the place it shows, or why
/// it shows none.
pub fn words(index: usize, place: Option<Place>, universe: &Universe) -> String {
    let name = place.map(|place| place.name(universe));
    let shown = name.as_deref().unwrap_or(NO_WORLD);
    match place {
        Some(Place::Universe) => TITLES[index].to_string(),
        _ => format!("{}: {shown}", TITLES[index]),
    }
}

/// The tab of the level `index`, which says `words`: a button with its key, selected while
/// it is `open`.
fn tab(index: usize, words: String, open: bool) -> impl Bundle {
    let node = Node {
        height: px(CONTROL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(KEY_GAP),
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let name = label(words, Role::Small, Tone::Plain);
    let parts = children![key_cap(LEVEL_KEYS[index]), name];
    (TabButton(index), frame(), Selected(open), node, parts)
}

/// The words of a level that has no place, dimmed: it is not a button.
fn missing(words: String) -> impl Bundle {
    let node = Node {
        padding: UiRect::horizontal(px(theme::S3)),
        ..default()
    };
    (node, children![label(words, Role::Small, theme::TEXT_OFF)])
}

/// What the bar showed last: the place of each tab and the level that is open.
type Shown = ([Option<Place>; LEVELS], usize);

/// Writes the tabs when the level shown or a place under it changed, or the screen was just
/// spawned.
pub(super) fn write(
    nav: Nav,
    universe: Option<Res<Universe>>,
    (bars, fresh): (Query<Entity, With<TabsBar>>, Query<(), Added<TabsBar>>),
    mut commands: Commands,
    mut last: Local<Option<Shown>>,
) {
    let now = (nav.tabs(), levels::index(nav.here()));
    let (Some(bar), Some(universe)) = (bars.iter().next(), universe) else {
        return;
    };
    if *last == Some(now) && fresh.is_empty() {
        return;
    }
    *last = Some(now);
    commands.entity(bar).despawn_children();
    commands.entity(bar).with_children(|bar| {
        for (index, place) in now.0.into_iter().enumerate() {
            let said = words(index, place, &universe);
            match place {
                Some(_) => bar.spawn(tab(index, said, index == now.1)),
                None => bar.spawn(missing(said)),
            };
        }
        bar.spawn(spacer());
        let back = key_button(Icon::Back, "Back", BACK_KEY, Skin::Glass);
        bar.spawn((Act::Back, back));
    });
}
