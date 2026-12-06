//! What the pack and the hotbar show of the wear of a tool: what is left of its edge, which is dull
//! once it has taken the blows of its life and glances off everything until it is dressed at a
//! workbench. A blunt head has no edge to lose and shows no condition. All of it follows
//! [`WEAR_BITES`].

use bevy::prelude::*;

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

/// Returns the row of the condition of a tool whose edge is `worn` 0 to 1 in the tooltip of the
/// pack: the word, a meter and the percent of what is left, hidden while wear does nothing.
pub fn row(worn: f32) -> impl Bundle {
    let left = (1.0 - worn).clamp(0.0, 1.0);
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
            meter(theme::span(2), left),
            text(
                format!("{}%", fixed(left * 100.0, 0)),
                Role::Small,
                theme::TEXT
            ),
        ],
    )
}
