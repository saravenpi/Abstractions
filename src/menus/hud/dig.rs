//! The dig mode line, bottom centre above the prompt: how the held pick or hammer digs, how far
//! over or under the feet a level dig is locked, and the key that steps the mode. It shows where
//! the prompt shows, and only on foot with a pick or a hammer in hand: no other tool has a mode,
//! and the seat digs nothing.

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::context::{Context, Element, Where};
use super::fade::{Quiet, gate};
use crate::craft::Held;
use crate::craft::pack::mode::{DigMode, Digging};
use crate::craft::pack::tier::{Breaker, breaker};
use crate::craft::ui::hotbar::SIDE;
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::settings::{Labels, Persistent, Settings};
use crate::space::Anchor;
use crate::ui::units::fixed;
use crate::ui::{KeyWords, mark, theme};
use crate::world::Terrain;
use crate::world::vox::tune::CELL;

/// Pixels from the bottom of the screen to the line: above the hotbar and the prompt line.
const BOTTOM: f32 = theme::HUD_EDGE + SIDE + theme::S2 + theme::LINE_SMALL + theme::S2;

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

/// Returns the words of the line for a dig in `mode`: the mode, and for a level dig how far its
/// locked height lies over the feet, `level` in metres, to the half metre of the lattice, or how
/// to lock one. The feet are the measure a player has: the height above the sea says nothing on a
/// hill.
pub fn words(mode: DigMode, level: Option<f32>) -> String {
    let Some(over) = level.filter(|_| mode == DigMode::Level) else {
        return match mode {
            DigMode::Level => "Dig: level, strike to set the height".to_string(),
            _ => format!("Dig: {}", mode.name()),
        };
    };
    let steps = (over / CELL).round();
    let metres = fixed(steps.abs() * CELL, 1);
    match steps {
        s if s > 0.0 => format!("Dig: level, {metres} m above your feet"),
        s if s < 0.0 => format!("Dig: level, {metres} m below your feet"),
        _ => "Dig: level, at your feet".to_string(),
    }
}

/// The robot and the planet under it, which give the height of its feet.
type Feet<'w, 's> = (
    Query<'w, 's, &'static Transform, With<Player>>,
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Terrain>>,
);

/// Returns the height of the feet of the robot above sea level, in metres, or nothing while no
/// robot stands on a planet.
fn feet((robot, anchor, terrain): &Feet) -> Option<f32> {
    let at = anchor.as_ref()?.to_frame(robot.single().ok()?.translation);
    let over = at.length() - terrain.as_ref()?.globe().radius();
    Some(over as f32 - BODY_RADIUS - BODY_LENGTH * 0.5)
}

/// The dig mode, the held thing and where the player is, as the dig line reads them.
type Said<'w> = (
    Option<Res<'w, Digging>>,
    Option<Res<'w, Held>>,
    Option<Res<'w, Where>>,
);

/// Writes the mode and its key on the line, and quiets the line while no pick or hammer is held
/// or the player is not on foot.
pub(super) fn write(
    (digging, held, now): Said,
    (settings, labels): (Res<Persistent<Settings>>, Labels),
    line: Single<(&mut KeyWords, &mut Quiet), With<DigLine>>,
    robot: Feet,
) {
    let (mut said, mut quiet) = line.into_inner();
    let tooled = |held: &Res<Held>| matches!(breaker(held), Breaker::Pick | Breaker::Hammer);
    let afoot = now.is_none_or(|now| matches!(now.0, Context::OnFoot | Context::Swimming));
    let tool = digging.zip(held).filter(|(_, held)| afoot && tooled(held));
    quiet.set_if_neq(Quiet(tool.is_none()));
    let Some((digging, _)) = tool else {
        return;
    };
    let locked = digging.level.map(|cells| cells as f32 * CELL);
    let over = locked.map(|level| level - feet(&robot).unwrap_or(level));
    let key = mark(&labels.get().label(settings.controls.keys.dig_mode));
    let wanted = format!("{} {key}", words(digging.mode, over));
    said.set_if_neq(KeyWords::words(wanted, theme::TEXT));
}
