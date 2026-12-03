//! The mark of the lock-on: a white chevron over the strip of the animal locked on to, pointing
//! down at it. It is an icon, so it carries the HUD shadow, and it has no ring and no box. It shows
//! for a boss too, which carries no strip, at the same height over its head.

use bevy::prelude::*;

use super::place::hung;
use super::{BAR, STRIP};
use crate::ui::{Icon, Tone, icon_sized, theme};

/// Side of the chevron, in pixels.
const SIDE: f32 = theme::ICON_SMALL;

/// Marks the node of the mark of the lock-on.
#[derive(Component)]
pub(in crate::menus::hud) struct LockMark;

/// The node of the mark, apart from the strips and their bars.
pub(super) type Marker<'w, 's> =
    Query<'w, 's, &'static mut Node, (With<LockMark>, Without<super::Foe>, Without<super::FoeBar>)>;

/// Returns the mark, hidden, to hang from the centre of the screen beside the strips.
pub(super) fn mark() -> impl Bundle {
    let node = Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        width: px(SIDE),
        height: px(SIDE),
        ..default()
    };
    (
        (LockMark, node, Pickable::IGNORE),
        children![icon_sized(Icon::ExpandMore, Tone::Plain, SIDE)],
    )
}

/// Returns the left and the bottom of the mark from the centre of a `screen` for the head of the
/// animal locked on to at `head`: centred over where its strip hangs, [`theme::S1`] above it,
/// `clear` pixels off the crosshair as the strip is.
pub fn spot(head: Vec2, screen: Vec2, clear: f32) -> (f32, f32) {
    let (left, bottom) = hung(head, screen, clear);
    (left + BAR.0 - SIDE / 2.0, bottom + STRIP + theme::S1)
}

/// Places the mark of `marker` at `at`, or hides it with nothing locked on screen.
pub(super) fn put(marker: &mut Marker, at: Option<(f32, f32)>) {
    let display = [Display::None, Display::Flex][usize::from(at.is_some())];
    let (left, bottom) = at.unwrap_or_default();
    for mut node in marker.iter_mut() {
        if node.display != display || node.left != px(left) || node.bottom != px(bottom) {
            (node.display, node.left, node.bottom) = (display, px(left), px(bottom));
        }
    }
}
