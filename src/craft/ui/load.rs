//! The load row of the pack: what the robot carries against what its frame lifts here, in words
//! and on a meter that turns to the warning tone near the limit. Past the limit the words say
//! "Too heavy", as a refused pick-up does.

use bevy::prelude::*;

use super::tune::LOAD_WARN;
use crate::craft::pack::Burden;
use crate::ui::units::fixed;
use crate::ui::{Role, meter_tinted, text, theme};

/// Width in pixels of the meter of the load row.
pub const LOAD_METER: f32 = theme::span(2);

/// Returns the load of `burden` in words, "Carried 38.5 of 40.0 kg", or "Too heavy: 41.0 of 40.0
/// kg" past the limit, and whether it is near enough the limit to warn.
pub fn carried(burden: &Burden) -> (String, bool) {
    let (load, most) = (fixed(burden.load, 1), fixed(burden.capacity, 1));
    let share = burden.load / burden.capacity.max(f32::EPSILON);
    let words = match burden.load > burden.capacity {
        true => format!("Too heavy: {load} of {most} kg"),
        false => format!("Carried {load} of {most} kg"),
    };
    (words, share >= LOAD_WARN)
}

/// Spawns the load row under `parent`: the words of [`carried`], then the meter filled to the
/// share carried, both in `WARN` near the limit.
pub(super) fn load_bar(parent: &mut ChildSpawnerCommands, burden: &Burden) {
    let (words, warn) = carried(burden);
    let tone = [theme::TEXT, theme::WARN][usize::from(warn)];
    let share = (burden.load / burden.capacity.max(f32::EPSILON)).clamp(0.0, 1.0);
    parent.spawn((text(words, Role::Small, tone), TextLayout::no_wrap()));
    parent.spawn(meter_tinted(LOAD_METER, share, tone));
}
