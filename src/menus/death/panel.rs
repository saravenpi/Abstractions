//! What the death sequence draws: the dark veil that covers the world as the robot falls, the
//! panel that says what happened with the one button that respawns, and the black veil that
//! clears once the robot is up.
//!
//! ```text
//! +----------------------------------+
//! |  Robot destroyed                 |   32
//! |  Killed by a Vorrak              |   20
//! |  840 m from the base             |   16, secondary
//! |  Your gear waits where it fell   |   16, secondary, only when it carried gear
//! |  ( Respawn at base )             |   the primary pill, live from 2.5 s
//! +----------------------------------+
//! ```

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use super::fallen::Fallen;
use crate::screens::Screen;
use crate::ui::{Blurred, Role, Skin, button_large, text, theme};

/// Layer of the sequence: over the HUD and the menus of the world, under a dialog.
const LAYER: i32 = i32::MAX - 16;

/// Tab group of the respawn button.
const GROUP: i32 = 900;

/// A node of the sequence.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// The dark veil that covers the world as the robot falls.
    Veil,
    /// The page of the panel, on the blurred world.
    Page,
    /// The black veil that clears after the respawn.
    Black,
}

/// The respawn button.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Again;

/// A full-screen node of `layer` over everything of the world, filled with `fill`.
pub fn cover(layer: Layer, fill: Color) -> impl Bundle {
    (
        layer,
        DespawnOnExit(Screen::Gameplay),
        Node {
            position_type: PositionType::Absolute,
            width: vw(100),
            height: vh(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(fill),
        GlobalZIndex(LAYER),
    )
}

/// Returns the colour of the dark veil of `fallen`: the scrim, as far as it has come.
pub fn veil_fill(fallen: &Fallen) -> Color {
    theme::SCRIM.with_alpha(theme::SCRIM.alpha() * fallen.veil())
}

/// The card of the panel: a column six columns wide, padded and rounded as a panel.
fn card() -> Node {
    Node {
        width: px(theme::span(6)),
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        padding: UiRect::all(px(theme::S4)),
        border_radius: BorderRadius::all(px(theme::RADIUS_L)),
        ..default()
    }
}

/// The panel of `fallen`, on the blurred world: what happened, why, where, what was lost, and
/// the respawn button, which waits until the sequence is ready.
pub fn page(fallen: &Fallen) -> impl Bundle {
    let again = (
        Again,
        AutoFocus,
        InteractionDisabled,
        button_large(
            GROUP,
            fallen.button_icon(),
            fallen.button_line(),
            Skin::Primary,
        ),
    );
    let row = Node {
        margin: UiRect::top(px(theme::S4)),
        ..default()
    };
    let lines = children![
        text("Robot destroyed", Role::Heading, theme::TEXT),
        text(fallen.cause.words(), Role::Body, theme::TEXT),
        text(fallen.place_line(), Role::Small, theme::TEXT_2),
        text(fallen.loss_line(), Role::Small, theme::TEXT_2),
        (row, children![again]),
    ];
    let card = (card(), BackgroundColor(theme::GLASS), lines);
    (cover(Layer::Page, theme::SCRIM), Blurred, children![card])
}
