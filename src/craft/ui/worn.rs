//! What the pack and the hotbar show of the wear of a tool: what is left of its edge, which is dull
//! once it has taken the blows of its life and glances off everything until it is dressed at a
//! workbench. A blunt head has no edge to lose and shows no condition. All of it follows
//! [`WEAR_BITES`].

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

/// Returns the line under the mass of the tool `shown` and its colour: the condition of its edge,
/// the blows that edge lasts and its hotbar slot, or that the edge is dull and where to dress it.
/// For a blunt head it is the slot alone, and nothing for a tool in no slot or a row that is no
/// tool.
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
    let said = match cond > 0.0 {
        true => format!("Condition {}%, {life} blows", fixed(cond * 100.0, 0)),
        false => "Edge dull, dress it at a workbench".to_string(),
    };
    let words = match slot {
        Some(slot) => format!("{said}, {slot}"),
        None => said,
    };
    Some((words, color))
}

/// Returns the row of the condition of a tool whose edge is `worn` 0 to 1 in the tooltip of the
/// pack: the word and a meter of what is left, hidden while wear does nothing.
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
