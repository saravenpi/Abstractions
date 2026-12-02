//! The line: the one way to put things side by side. A line has a main role. It centres its
//! pieces on the middle of a line of that role, which is the middle of its capitals: icons, key
//! names, badges, controls and any other box. A text of another role put in it stands on the
//! baseline of the main one, because it takes the box of the main role when it is spawned
//! (`role::stand`). So the pieces of a line share one baseline whatever their sizes, and no
//! caller aligns text across a row.
//!
//! ```text
//! line(Role::Body)   [icon] Continue  Kolva ........ Enter
//!                     box    Body     Small  spacer  Small     one baseline, boxes centred
//! ```
//!
//! Only the pieces spawned as children of the line are seated. A box in a line is centred as a
//! whole: a box that holds one centred text of the main role is on the baseline too.

use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;
use bevy::prelude::*;

use super::role::{Role, stand};
use super::theme;

/// Marks a row as a line of a main role. It centres the pieces of its node across the row and
/// keeps the row one line of the role high at least, whatever the node said. A text spawned as
/// its child is seated on the baseline of the role. A row that needs its own node takes this
/// beside it; every other row is a [`line`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[component(on_add = centre)]
pub struct Line(pub Role);

/// Centres the pieces of a new [`Line`] across it and gives it the height of its role when
/// its node sets none.
fn centre(mut world: DeferredWorld, context: HookContext) {
    let Some(Line(main)) = world.get::<Line>(context.entity).copied() else {
        return;
    };
    let Some(mut node) = world.get_mut::<Node>(context.entity) else {
        return;
    };
    node.align_items = AlignItems::Center;
    if node.min_height == Val::Auto && node.height == Val::Auto {
        node.min_height = px(main.line());
    }
}

/// Seats a text on the baseline of the [`Line`] it was spawned in: it takes the box of the
/// role of the line. A text of that role, and a text outside a line, are left as they are.
pub(super) fn seat(mut world: DeferredWorld, context: HookContext) {
    let entity = context.entity;
    let Some(role) = world.get::<Role>(entity).copied() else {
        return;
    };
    let parent = world.get::<ChildOf>(entity).map(ChildOf::parent);
    let line = parent.and_then(|parent| world.get::<Line>(parent).copied());
    let (Some(Line(main)), Some(mut node)) = (line, world.get_mut::<Node>(entity)) else {
        return;
    };
    let (above, under) = stand(role, main);
    if above > 0.0 {
        node.padding.top = px(above);
        node.padding.bottom = px(under);
    } else if above < 0.0 {
        node.margin.top = px(above);
        node.margin.bottom = px(under);
    }
}

/// A line of `main` text: its pieces left to right, [`theme::S2`] apart, centred on the line
/// and on one baseline. It is one line of `main` high at least and as wide as its pieces. A
/// [`spacer`] among them pushes the next ones to the far end.
pub fn line(main: Role) -> impl Bundle {
    let node = Node {
        column_gap: px(theme::S2),
        ..default()
    };
    (Line(main), node)
}

/// An empty piece that takes the room left in a line, so what follows it sits at the far end.
pub fn spacer() -> impl Bundle {
    Node {
        flex_grow: 1.0,
        ..default()
    }
}
