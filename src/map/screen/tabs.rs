//! The bar of tabs over the map: one tab for each level, from the surface out to the
//! galaxies, each with the name of the place it shows. The open tab is the selected one, so
//! the bar is also the path to where the map looks. Back stands at its end. A tab and Back
//! show no key: a click does what they say.

use bevy::input_focus::tab_navigation::TabIndex;

use bevy::prelude::*;

use super::frame::TabsBar;
use super::levels::{self, LEVELS, TITLES};
use super::offers::Act;
use crate::map::nav::{Nav, Place};
use crate::ui::{
    CONTROL, Icon, Role, Selected, Skin, Tone, button, frame, icon, label, spacer, theme,
};
use crate::universe::Universe;

/// Marks the tab of the level at this index, from the surface out.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabButton(pub usize);

/// The picture of each tab, from the surface out: the planet, the system as the offers name
/// it, the stars and the galaxies as the rows of the board computer draw them.
pub const ICONS: [Icon; LEVELS] = [Icon::Planet, Icon::Orbit, Icon::Star, Icon::Galaxy];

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

/// The tab of the level `index`, which says `words`: a button, selected while it is `open`.
fn tab(index: usize, words: String, open: bool) -> impl Bundle {
    let node = Node {
        height: px(CONTROL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let name = label(words, Role::Small, Tone::Plain);
    (
        TabButton(index),
        frame(),
        Selected(open),
        node,
        children![icon(ICONS[index], Tone::Plain), name],
    )
}

/// The words of a level that has no place, dimmed with its picture: it is not a button.
fn missing(index: usize, words: String) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        padding: UiRect::horizontal(px(theme::S3)),
        ..default()
    };
    let name = label(words, Role::Small, theme::TEXT_OFF);
    (node, children![icon(ICONS[index], theme::TEXT_OFF), name])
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
                None => bar.spawn(missing(index, said)),
            };
        }
        bar.spawn(spacer());
        let back = button(0, Icon::Back, "Back", Skin::Glass);
        bar.spawn((Act::Back, back)).remove::<TabIndex>();
    });
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
