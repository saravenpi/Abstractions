//! What the pack and the hotbar show of the wear of a tool. Blows are counted on its joints, but
//! while [`WEAR_BITES`] is false no tool weakens or breaks, so a "Condition 0%" in red or a wear
//! bar would warn of nothing: they stay hidden, and the count is kept for the day wear bites.

use bevy::prelude::*;

use super::detail::Detail;
use crate::craft::build::WEAR_BITES;
use crate::ui::units::fixed;
use crate::ui::{Role, meter, text, theme};

/// Returns how a node that shows wear is laid out: as any node once wear bites, not at all before.
pub fn display() -> Display {
    match WEAR_BITES {
        true => Display::Flex,
        false => Display::None,
    }
}

/// Returns the line under the mass of the tool `shown` and its colour: its condition, the blows
/// its weakest joint lasts and its hotbar slot. While wear does nothing it is the slot alone, and
/// nothing for a tool in no slot or for a row that is no tool.
pub fn line(shown: &Detail) -> Option<(String, Color)> {
    let slot = shown.slot.map(|slot| format!("#{slot}"));
    let Some(cond) = shown.condition.filter(|_| WEAR_BITES) else {
        return slot.map(|slot| (slot, theme::TEXT_2));
    };
    let color = match cond {
        c if c < 0.25 => theme::DANGER,
        c if c < 0.50 => theme::WARN,
        _ => theme::TEXT_2,
    };
    let life = fixed(shown.life.unwrap_or(0.0), 0);
    let said = format!("Condition {}%, {life} blows", fixed(cond * 100.0, 0));
    let words = match slot {
        Some(slot) => format!("{said}, {slot}"),
        None => said,
    };
    Some((words, color))
}

/// Returns the row of the condition of a tool `worn` 0 to 1 in the tooltip of the pack: the word
/// and a meter of what is left, hidden while wear does nothing.
pub fn row(worn: f32) -> impl Bundle {
    (
        Node {
            display: display(),
            margin: UiRect::bottom(px(theme::S2)),
            column_gap: px(theme::S2),
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            text("Condition", Role::Small, theme::TEXT_2),
            meter(theme::span(2), (1.0 - worn).clamp(0.0, 1.0))
        ],
    )
}
