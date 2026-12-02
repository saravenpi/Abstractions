//! The slider: a row that names a setting and sets its share on a track. Use it for an amount
//! the player sets by eye or by ear, such as a volume or a sensitivity. For a few named steps
//! use a stepper.
//!
//! ```text
//! [ [i] Name ........................ ====o-----  40% ]
//! ```
//!
//! Left and Right move it by one step while the row has the focus; the pointer drags the knob or
//! clicks the track. The row sends [`Edited`] with [`Value::Share`], finished or not.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::stepper::Readout;
use crate::ui::icon::Icon;
use crate::ui::item::entry;
use crate::ui::role::Role;
use crate::ui::style::Tone;
use crate::ui::table::row_with;
use crate::ui::text::label;
use crate::ui::theme;
use crate::ui::units::fixed;

/// Width in pixels of the track of a slider.
pub const TRACK: f32 = theme::span(2);

/// Width in pixels of the value printed after the track: four glyphs of body text, the size of
/// the name of the row, so the two share a baseline.
pub const PRINT: f32 = theme::COLUMN;

/// A slider row: its share and the size of one step.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Slider {
    /// The share now, 0 to 1.
    pub value: f32,
    /// How much one key press changes it.
    pub step: f32,
}

impl Slider {
    /// Returns a slider on `value` that the keys move by a tenth.
    pub fn at(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            step: 0.1,
        }
    }

    /// Returns the share `steps` steps away, on a whole step, stopping at both ends.
    pub fn moved(&self, steps: i32) -> f32 {
        let at = (self.value / self.step).round() + steps as f32;
        (at * self.step).clamp(0.0, 1.0)
    }

    /// Returns the share the pointer asks for at `across`, from -0.5 at the left end of the
    /// track to 0.5 at its right end, on a whole step.
    pub fn pointed(&self, across: f32) -> f32 {
        let share = (across + 0.5).clamp(0.0, 1.0);
        ((share / self.step).round() * self.step).clamp(0.0, 1.0)
    }

    /// Returns what the row prints for the value: a whole percentage.
    pub fn shown(&self) -> String {
        format!("{}%", fixed(self.value * 100.0, 0))
    }
}

/// Marks the track of a slider, which knows where the pointer is over it.
#[derive(Component, Debug, Clone, Copy)]
pub struct SliderTrack;

/// Marks the filled part of the track.
#[derive(Component, Debug, Clone, Copy)]
pub struct SliderFill;

/// Marks the knob.
#[derive(Component, Debug, Clone, Copy)]
pub struct SliderKnob;

/// A bar of the track, `S2` high in the middle of it, in `fill`.
fn bar(width: Val, fill: Color) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(theme::S1),
        width,
        height: px(theme::S2),
        ..default()
    };
    (node, BackgroundColor(fill))
}

/// The round knob, `share` of the way along its lane.
fn knob(share: f32) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: percent(share * 100.0),
        width: px(theme::S3),
        height: px(theme::S3),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    (SliderKnob, node, BackgroundColor(theme::TEXT))
}

/// The track: a rail, its filled part and a round knob. The knob moves in a lane one knob
/// narrower than the track, so it never leaves it.
fn track(share: f32) -> impl Bundle {
    let node = Node {
        width: px(TRACK),
        height: px(theme::S3),
        flex_shrink: 0.0,
        ..default()
    };
    let lane = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(theme::S3),
        top: px(0),
        height: px(theme::S3),
        ..default()
    };
    let rail = bar(percent(100), theme::HAIRLINE);
    let filled = (SliderFill, bar(percent(share * 100.0), theme::TEXT));
    let pointed = RelativeCursorPosition::default();
    (
        SliderTrack,
        node,
        pointed,
        children![rail, filled, (lane, children![knob(share)])],
    )
}

/// A slider row in the tab order of `group`: the icon and the name of a setting, its track and
/// its value in percent.
pub fn slider(
    group: i32,
    symbol: impl Into<Option<Icon>>,
    name: &str,
    slider: Slider,
) -> impl Bundle {
    let named = entry(symbol, name, Role::Body, Tone::Muted);
    let print = Node {
        width: px(PRINT),
        flex_shrink: 0.0,
        justify_content: JustifyContent::FlexEnd,
        ..default()
    };
    let value = (label(slider.shown(), Role::Body, Tone::Plain), Readout);
    let zone = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        flex_shrink: 0.0,
        ..default()
    };
    let right = (
        zone,
        children![track(slider.value), (print, children![value])],
    );
    (slider, row_with(group, named, right))
}
