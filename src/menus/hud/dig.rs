//! The dig mode line, bottom centre above the prompt: how the held pick or hammer digs, the height
//! a level dig is locked at, and the key that steps the mode. It shows where the prompt shows, and
//! only while a pick or a hammer is in hand: no other tool has a mode.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::context::Element;
use super::fade::{Quiet, gate};
use crate::craft::Held;
use crate::craft::pack::mode::{DigMode, Digging};
use crate::craft::pack::tier::{Breaker, breaker};
use crate::craft::ui::hotbar::SIDE;
use crate::settings::{Labels, Persistent, Settings};
use crate::ui::units::height;
use crate::ui::{KeyWords, mark, theme};
use crate::world::vox::tune::CELL;

/// Pixels from the bottom of the screen to the line: above the hotbar and the prompt line.
const BOTTOM: f32 = theme::EDGE + SIDE + theme::S2 + theme::LINE_SMALL + theme::S2;

/// Marks the dig mode line.
#[derive(Component)]
pub(super) struct DigLine;

/// Returns the hidden dig mode line, centred above the prompt line. `write` fills it.
pub(super) fn line() -> impl Bundle {
    let across = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        bottom: px(BOTTOM),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let said = KeyWords::words("", theme::TEXT);
    let row = (DigLine, gate(Element::Prompt), Quiet(true), said);
    (across, Pickable::IGNORE, children![row])
}

/// Returns the words of the line for a dig in `mode`: the mode, and for a level dig the height it
/// is locked at, in metres above sea level, or how to lock one.
pub fn words(mode: DigMode, level: Option<i32>) -> String {
    match (mode, level) {
        (DigMode::Level, Some(cells)) => {
            format!("Dig: level at {}", height(f64::from(cells as f32 * CELL)))
        }
        (DigMode::Level, None) => "Dig: level, the first blow locks the height".to_string(),
        _ => format!("Dig: {}", mode.name()),
    }
}

/// Writes the mode and its key on the line, and quiets the line while no pick or hammer is held.
pub(super) fn write(
    (digging, held): (Option<Res<Digging>>, Option<Res<Held>>),
    (settings, labels): (Res<Persistent<Settings>>, Labels),
    line: Single<(&mut KeyWords, &mut Quiet), With<DigLine>>,
) {
    let (mut said, mut quiet) = line.into_inner();
    let tooled = |held: &Res<Held>| matches!(breaker(held), Breaker::Pick | Breaker::Hammer);
    let tool = digging.zip(held).filter(|(_, held)| tooled(held));
    quiet.set_if_neq(Quiet(tool.is_none()));
    let Some((digging, _)) = tool else {
        return;
    };
    let key = mark(&labels.get().label(settings.controls.keys.dig_mode));
    let wanted = format!("{} {key}", words(digging.mode, digging.level));
    said.set_if_neq(KeyWords::words(wanted, theme::TEXT));
}
