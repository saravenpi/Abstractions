//! Picking one of several: a choice list, whose options stand under each other with a check on
//! the chosen one, and a row of tabs, whose options are pills side by side. Use a choice list
//! when each option needs its words read, such as a difficulty; use tabs to switch what the rest
//! of the screen shows. Both show every option at once, so the player sees what else there is.
//!
//! ```text
//! [ [i] Option one              ]         ( Tab one ) ( Tab two ) ( Tab three )
//! [ [i] Option two            v ]   chosen: tinted, with its check
//! ```
//!
//! Enter or a click chooses. The holder sends [`Edited`] with [`Value::Index`].

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::edit::{Edited, Value};
use super::shape::CONTROL;
use crate::ui::icon::{Icon, icon};
use crate::ui::item::{entry, frame};
use crate::ui::role::Role;
use crate::ui::style::{Selected, Tone};
use crate::ui::table::row_with;
use crate::ui::text::label;
use crate::ui::theme;

/// A choice list or a row of tabs, and the index of the chosen option.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice(pub usize);

/// One option of a choice list or one tab, and its index.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceOption(pub usize);

/// Marks the check of the option at this index, shown while it is the chosen one.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoiceMark(pub usize);

/// The icon and the words of one option.
pub type Face = (Option<Icon>, String);

/// Returns the visibility of something shown only when `shown`.
fn visible(shown: bool) -> Visibility {
    match shown {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    }
}

/// One option of a choice list: a row with its icon and its words, and a check at its right end.
fn option(group: i32, at: usize, (symbol, words): Face, chosen: bool) -> impl Bundle {
    let named = entry(symbol, &words, Role::Body, Tone::Plain);
    let check = (
        icon(Icon::Check, Tone::Plain),
        ChoiceMark(at),
        visible(chosen),
    );
    (
        ChoiceOption(at),
        Selected(chosen),
        row_with(group, named, check),
    )
}

/// A choice list in the tab order of `group`: `options` under each other, the one at `chosen`
/// marked.
pub fn choice(group: i32, chosen: usize, options: Vec<Face>) -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        ..default()
    };
    let rows = options
        .into_iter()
        .enumerate()
        .map(move |(at, face)| option(group, at, face, at == chosen));
    (Choice(chosen), node, Children::spawn(SpawnIter(rows)))
}

/// Marks a row of tabs, along which Left and Right move the focus.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct TabRow;

/// The icon, when there is one, and the words of a tab.
fn tab_face(symbol: Option<Icon>, words: String) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        ..default()
    };
    let parts = SpawnWith(move |parent: &mut ChildSpawner| {
        if let Some(symbol) = symbol {
            parent.spawn(icon(symbol, Tone::Plain));
        }
        parent.spawn(label(words, Role::Small, Tone::Plain));
    });
    (node, Children::spawn(parts))
}

/// One tab: a pill with its icon and its words, tinted while it is the open one.
fn tab(group: i32, at: usize, (symbol, words): Face, open: bool) -> impl Bundle {
    let node = Node {
        height: px(CONTROL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let words = tab_face(symbol, words);
    (
        ChoiceOption(at),
        Selected(open),
        frame(),
        TabIndex(group),
        node,
        children![words],
    )
}

/// A row of tabs in the tab order of `group`: `names` side by side, the one at `open` tinted.
/// Left and Right move the focus along it. It wraps on a narrow window.
pub fn tabs(group: i32, open: usize, names: Vec<Face>) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        flex_shrink: 0.0,
        column_gap: px(theme::S1),
        row_gap: px(theme::S1),
        ..default()
    };
    let pills = names
        .into_iter()
        .enumerate()
        .map(move |(at, face)| tab(group, at, face, at == open));
    (
        Choice(open),
        TabRow,
        node,
        Children::spawn(SpawnIter(pills)),
    )
}

/// Chooses an activated option and tells the screen of its holder.
pub(in crate::ui) fn pick(
    event: On<Activate>,
    options: Query<(&ChoiceOption, &ChildOf)>,
    mut holders: Query<&mut Choice>,
    mut commands: Commands,
) {
    let Ok((option, parent)) = options.get(event.entity) else {
        return;
    };
    let Ok(mut choice) = holders.get_mut(parent.parent()) else {
        return;
    };
    if choice.0 != option.0 {
        choice.0 = option.0;
        commands.trigger(Edited::done(parent.parent(), Value::Index(option.0)));
    }
}

/// Tints the chosen option of every holder whose choice changed, and shows its check alone.
pub(in crate::ui) fn show(
    holders: Query<(Entity, &Choice), Changed<Choice>>,
    kids: Query<&Children>,
    mut options: Query<(&ChoiceOption, &mut Selected)>,
    mut marks: Query<(&ChoiceMark, &mut Visibility)>,
) {
    for (entity, choice) in &holders {
        for child in kids.iter_descendants(entity) {
            if let Ok((option, mut selected)) = options.get_mut(child) {
                selected.set_if_neq(Selected(option.0 == choice.0));
            }
            if let Ok((mark, mut visibility)) = marks.get_mut(child) {
                visibility.set_if_neq(visible(mark.0 == choice.0));
            }
        }
    }
}
