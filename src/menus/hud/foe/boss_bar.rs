//! The nodes of the boss life bar, at the top centre under the compass: the name, a meter of
//! its health with the health just lost trailing behind, then "Phase 2" and the attack it winds
//! up, in words. No frame, no badge and no fill behind: plain HUD over the world.
//!
//! ```text
//!        the name, 20 px, any length
//! [##########-----------------]   TEXT fill, TEXT_2 trail, HAIRLINE track
//!            Phase 2
//!          Seismic Slam           the attack it winds up, in WARN
//! ```

#[cfg(test)]
mod tests;

use bevy::prelude::*;

use super::boss::{BossFill, BossFrame, BossPhase, BossTitle, BossTrail, BossWarn};
use crate::menus::hud::compass;
use crate::ui::{METER, text, theme};

/// Width of the meter and of the column the bar is centred in, in pixels: six columns of the
/// grid.
pub(super) const WIDTH: f32 = theme::span(6);

/// Distance from the top of the screen to the name, in pixels: under the compass and its line.
pub(super) const TOP: f32 = theme::EDGE + compass::HEIGHT + theme::S2;

/// Returns the boss life bar, hidden until a boss is near: a column centred on the screen that
/// is [`WIDTH`] wide whatever the name. A name longer than the meter runs past it on both sides.
pub(super) fn bar() -> impl Bundle {
    let column = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        top: px(TOP),
        left: percent(50),
        width: px(WIDTH),
        margin: UiRect::left(px(-WIDTH / 2.0)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(theme::S1),
        ..default()
    };
    let hidden = || Node {
        display: Display::None,
        ..default()
    };
    let phase = text("Phase 2", theme::FONT_SMALL, theme::TEXT);
    let warn = text("", theme::FONT_SMALL, theme::WARN);
    (
        (BossFrame, column, Pickable::IGNORE),
        children![
            name(),
            meter(),
            (BossPhase, hidden(), phase, TextLayout::no_wrap()),
            (BossWarn, hidden(), warn, TextLayout::no_wrap()),
        ],
    )
}

/// Returns the name of the boss, on one line at 20 pixels in `TEXT`. `boss::update` writes it.
fn name() -> impl Bundle {
    (
        BossTitle,
        text("", theme::FONT_BODY, theme::TEXT),
        TextLayout::no_wrap(),
    )
}

/// Returns the meter of the health of the boss: a hairline track, the health just lost trailing
/// in `TEXT_2`, and over it the health left in `TEXT`.
fn meter() -> impl Bundle {
    let track = Node {
        width: px(WIDTH),
        height: px(METER),
        flex_shrink: 0.0,
        ..default()
    };
    let layer = || Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (
        (track, BackgroundColor(theme::HAIRLINE)),
        children![
            (BossTrail, layer(), BackgroundColor(theme::TEXT_2)),
            (BossFill, layer(), BackgroundColor(theme::TEXT)),
        ],
    )
}
