//! The toggle: a row that names a setting with a switch at its right end. Use it for something
//! that is on or off and takes effect at once. For one of several named values use a stepper or
//! a choice list.
//!
//! ```text
//! [ [i] Name ................................ (o  ) ]   off: faint track, dim knob at the left
//! [ [i] Name ................................ (  o) ]   on: white track, dark knob at the right
//! ```
//!
//! Enter, Space or a click flips it. The row sends [`Edited`] with [`Value::Flag`].

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::Activate;

use super::edit::{Edited, Value};
use crate::ui::icon::Icon;
use crate::ui::item::entry;
use crate::ui::role::Role;
use crate::ui::style::Tone;
use crate::ui::table::row_with;
use crate::ui::theme;

/// Width in pixels of the track of a switch.
pub const SWITCH: f32 = 40.0;

/// A toggle row and whether it is on.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Toggle(pub bool);

/// Marks the track of a switch.
#[derive(Component, Debug, Clone, Copy)]
pub struct SwitchTrack;

/// Marks the knob of a switch.
#[derive(Component, Debug, Clone, Copy)]
pub struct SwitchKnob;

/// Returns the fill of the track and of the knob of a switch that is `on`, and the end of the
/// track the knob sits at.
pub fn switch_look(on: bool) -> (Color, Color, JustifyContent) {
    match on {
        true => (theme::ACCENT, theme::INK, JustifyContent::FlexEnd),
        false => (theme::HAIRLINE, theme::TEXT_2, JustifyContent::FlexStart),
    }
}

/// The switch: a pill track with a round knob at the end that says whether it is `on`.
fn switch(on: bool) -> impl Bundle {
    let (track, knob, end) = switch_look(on);
    let node = Node {
        width: px(SWITCH),
        height: px(theme::S4),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: end,
        padding: UiRect::all(px(theme::S1)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let dot = Node {
        width: px(theme::S3),
        height: px(theme::S3),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    (
        SwitchTrack,
        node,
        BackgroundColor(track),
        children![(SwitchKnob, dot, BackgroundColor(knob))],
    )
}

/// A toggle row in the tab order of `group`: the icon and the name of a setting, then its
/// switch, `on` or off.
pub fn toggle<S: Into<Option<Icon>>>(
    group: i32,
    symbol: S,
    name: &str,
    on: bool,
) -> impl Bundle + use<S> {
    let named = entry(symbol, name, Role::Body, Tone::Muted);
    (Toggle(on), row_with(group, named, switch(on)))
}

/// Flips an activated toggle and tells its screen.
pub(in crate::ui) fn flip(
    event: On<Activate>,
    mut toggles: Query<&mut Toggle, Without<InteractionDisabled>>,
    mut commands: Commands,
) {
    if let Ok(mut toggle) = toggles.get_mut(event.entity) {
        toggle.0 = !toggle.0;
        commands.trigger(Edited::done(event.entity, Value::Flag(toggle.0)));
    }
}

/// The parts of a switch that show its state.
type Parts<'w, 's> = (
    Query<'w, 's, (&'static mut Node, &'static mut BackgroundColor), With<SwitchTrack>>,
    Query<'w, 's, &'static mut BackgroundColor, (With<SwitchKnob>, Without<SwitchTrack>)>,
);

/// Moves the knob and fills the track of every toggle whose state changed.
pub(in crate::ui) fn show(
    toggles: Query<(Entity, &Toggle), Changed<Toggle>>,
    kids: Query<&Children>,
    (mut tracks, mut knobs): Parts,
) {
    for (entity, toggle) in &toggles {
        let (track, knob, end) = switch_look(toggle.0);
        for child in kids.iter_descendants(entity) {
            if let Ok((mut node, mut fill)) = tracks.get_mut(child) {
                node.justify_content = end;
                fill.set_if_neq(BackgroundColor(track));
            }
            if let Ok(mut fill) = knobs.get_mut(child) {
                fill.set_if_neq(BackgroundColor(knob));
            }
        }
    }
}
