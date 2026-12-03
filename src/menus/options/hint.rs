//! The line under the settings: what the focused row does, on the graphics tab a note on the
//! render distance steps that need a strong GPU, and the first key conflict on the controls and
//! ship tabs.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use super::actions::SettingsAction;
use super::binds::{Bind, conflicts};
use super::describe::{COSTS, describe, described};
use super::field::Field;
use super::fixed::clashes;
use super::names::short;
use super::{SettingsTab, Tab};
use crate::menus::Menu;
use crate::settings::{KeyLabels, Keymap, Labels, Persistent, Settings, render_step};
use crate::ui::{Role, text, theme};
use crate::world::RENDER_STEPS;

/// Marks the text of the hint line.
#[derive(Component)]
pub struct HintLine;

/// The empty hint line, filled in by [`show_hint`].
pub fn line() -> impl Bundle {
    (
        HintLine,
        text("", Role::Small, theme::TEXT_2),
        Node {
            margin: UiRect::new(px(theme::INSET), px(0), px(theme::S3), px(0)),
            min_height: px(theme::LINE_SMALL),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// First step of the render distance, in [`RENDER_STEPS`], that asks for a strong GPU: Ultra.
const STRONG_GPU: usize = 3;

/// Returns the line of the graphics tab: a note when the render distance of `rings` chunks is
/// one of the steps that need a strong GPU, and nothing otherwise.
pub fn graphics_line(rings: u32) -> String {
    let step = render_step(rings);
    match step >= STRONG_GPU {
        true => format!("{} needs a strong GPU.", RENDER_STEPS[step].0),
        false => String::new(),
    }
}

/// Returns the sentence that names the first key conflict, or nothing when there is none: two
/// actions on one key, else an action on a key that no setting moves. The key is named as
/// `labels` prints it.
pub fn conflict_line(keys: &Keymap, labels: &KeyLabels) -> String {
    let (found, fixed) = (conflicts(keys), clashes(keys));
    let name = |bind: Bind| short(&labels.label(bind.key(keys)));
    let first = match (found.first(), fixed.first()) {
        (Some((one, two)), _) => format!(
            "{} is bound to both \"{}\" and \"{}\"",
            name(*one),
            one.label(),
            two.label()
        ),
        (None, Some((bind, does))) => format!(
            "{} is kept for \"{does}\" and bound to \"{}\"",
            name(*bind),
            bind.label()
        ),
        (None, None) => return String::new(),
    };
    let more = match found.len() + fixed.len() - 1 {
        0 => String::new(),
        n => format!(", and {n} more"),
    };
    format!("{first}{more}")
}

/// Returns the line of the graphics tab: the description of the focused row when it has one,
/// else the render distance note, else what costs the most.
fn graphics_hint(rings: u32, focused: Option<Field>) -> String {
    let note = graphics_line(rings);
    let said = focused.map_or("", describe);
    match (said.is_empty(), note.is_empty()) {
        (true, true) => COSTS.to_string(),
        (true, false) => note,
        (false, false) if focused == Some(Field::RenderDistance) => format!("{said} {note}"),
        (false, _) => said.to_string(),
    }
}

/// Returns the line of a tab with keys and its colour: the first key conflict in primary text,
/// or without one what the focused row does.
fn key_hint(conflict: String, said: String) -> (String, Color) {
    match conflict.is_empty() {
        true => (said, theme::TEXT_2),
        false => (conflict, theme::TEXT),
    }
}

/// Shows what the focused setting does on every tab. A key conflict comes first on the tabs
/// with keys, and the render distance note on the graphics tab.
fn show_hint(
    (tab, focus): (Res<SettingsTab>, Res<InputFocus>),
    (settings, labels): (Res<Persistent<Settings>>, Labels),
    actions: Query<&SettingsAction>,
    mut lines: Query<(&mut Text, &mut TextColor), With<HintLine>>,
) {
    let on = focus.get().and_then(|entity| actions.get(entity).ok());
    let field = match on {
        Some(SettingsAction::Adjust(field, _)) => Some(*field),
        _ => None,
    };
    let said = field.map_or("", described).to_string();
    let (shown, color) = match tab.0 {
        Tab::Graphics => (
            graphics_hint(settings.graphics.render_distance, field),
            theme::TEXT_2,
        ),
        Tab::Controls | Tab::Ship => {
            key_hint(conflict_line(&settings.controls.keys, &labels.get()), said)
        }
        _ => (said, theme::TEXT_2),
    };
    for (mut line, mut tint) in &mut lines {
        line.set_if_neq(Text(shown.clone()));
        tint.set_if_neq(TextColor(color));
    }
}

/// What the hint line depends on.
fn stale(
    (tab, focus): (Res<SettingsTab>, Res<InputFocus>),
    (settings, labels): (Res<Persistent<Settings>>, Labels),
    fresh: Query<(), Added<HintLine>>,
) -> bool {
    let keys = settings.is_changed() || labels.is_changed();
    tab.is_changed() || focus.is_changed() || keys || !fresh.is_empty()
}

/// Registers the hint system.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        show_hint.run_if(in_state(Menu::Settings)).run_if(stale),
    );
}
