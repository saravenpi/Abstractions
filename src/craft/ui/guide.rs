//! The Recipes guide of the pack screen: every recipe the robot knows and the goals to learn next,
//! each with where it is made, read only. It shares the shelf and the panel of the Craft tab, but
//! its rows name the place, and the bottom of its panel says where to make the chosen recipe and
//! offers Track, never Make.

use bevy::prelude::*;

use super::bench::{Bench, Pane};
use super::catalog_panel::chosen;
use super::link::track_button;
use crate::craft::build::catalog::{Blueprint, Category};
use crate::craft::build::station::Station;
use crate::craft::pack::Pack;
use crate::ui::{Icon, Role, Tone, notice_row, text, theme};

/// What the screen says when a make is asked for on the guide.
pub const MAKES_NOTHING: &str = "The guide makes nothing. Make it on the Craft tab.";

/// The line under the category pills of the guide.
pub const GUIDE_LINE: &str = "Every recipe you know and where it is made.";

/// Returns true when the open tab shows the tools of the Craft tab: the Tools category, never on
/// the guide, which lists recipes only.
pub fn tools_shown(bench: &Bench) -> bool {
    bench.category == Category::Tools && bench.pane != Pane::Recipes
}

/// Returns where `bp` is made, as an icon and a short word: by hand, or at a workbench.
pub fn made_where(bp: &Blueprint) -> (Icon, &'static str) {
    match bp.by_hand() {
        true => (Icon::Pack, "By hand"),
        false => (Icon::Workshop, "Workbench"),
    }
}

/// Returns the standing of a row of the guide: the place `bp` is made before what `stands` says,
/// as "Workbench. Needs 2 copper".
pub fn placed(bp: &Blueprint, stands: (Icon, Tone, String)) -> (Icon, Tone, String) {
    let (icon, tone, words) = stands;
    let (_, place) = made_where(bp);
    (icon, tone, format!("{place}. {words}"))
}

/// Returns the sentence that says where to make `bp`, for a robot with `station` in reach.
pub fn where_words(bp: &Blueprint, station: Option<Station>) -> &'static str {
    match (bp.by_hand(), station) {
        (true, _) => "Made by hand, anywhere: open the Craft tab.",
        (false, Some(_)) => "Made at a workbench. One is in reach: open the Craft tab.",
        (false, None) => "Made at a workbench: the one in the home base, or one you place.",
    }
}

/// Spawns the bottom of the panel of the guide: what the last action did, where the chosen
/// recipe is made, and the button that tracks it on the HUD. There is no Make button.
pub fn deeds(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    (bench, station): (&Bench, Option<Station>),
) {
    if !bench.note.is_empty() {
        let words = text(&bench.note, Role::Small, theme::TEXT);
        parent.spawn(notice_row(Icon::Info, words));
    }
    let Some(bp) = chosen(pack, bench, station) else {
        return;
    };
    let (icon, _) = made_where(bp);
    let said = text(where_words(bp, station), Role::Small, Tone::Plain);
    parent.spawn(notice_row(icon, said));
    let row = Node {
        width: percent(100),
        align_items: AlignItems::Center,
        ..default()
    };
    parent.spawn((row, children![track_button(bp, pack)]));
}
