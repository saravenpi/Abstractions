//! The turn of the doll on the pack screen. It turns slowly on its own; a left drag on its
//! picture turns it by hand about its height alone, one turn for a drag across the picture. While
//! the button is held the slow turn waits; let go, the doll spins on at the speed of the drag and
//! eases back into its slow turn from where it stands. A press on a cell never grabs it, so the
//! armor slots beside it still take clicks and drops.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::doll::{DollView, Pivot};
use super::drag::Over;
use super::tune::{DOLL_EASE, DOLL_FLING, DOLL_GRAB, DOLL_TURN};
use crate::ui::{key_hint, theme};

/// How the doll stands and turns: its angle about its height, its speed, and whether a hand
/// holds it.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Spin {
    /// Angle about the height, in radians.
    pub yaw: f32,
    /// Speed of the turn, in radians per second.
    pub rate: f32,
    /// True while a drag holds it.
    pub held: bool,
}

impl Default for Spin {
    /// Returns a doll facing the camera, turning slowly.
    fn default() -> Self {
        Self {
            yaw: 0.0,
            rate: DOLL_TURN,
            held: false,
        }
    }
}

impl Spin {
    /// Turns the doll by a drag of `dx` pixels across a picture `width` pixels wide, made in `dt`
    /// seconds, and keeps the speed of the drag for when it is let go.
    pub fn drag(&mut self, dx: f32, width: f32, dt: f32) {
        let turn = dx / width.max(1.0) * TAU * DOLL_GRAB;
        self.yaw = (self.yaw + turn).rem_euclid(TAU);
        self.rate = (turn / dt.max(1e-3)).clamp(-DOLL_FLING, DOLL_FLING);
        self.held = true;
    }

    /// Turns the doll on its own for `dt` seconds, its speed easing into the slow turn.
    pub fn coast(&mut self, dt: f32) {
        let keep = (-dt / DOLL_EASE).exp();
        self.rate = DOLL_TURN + (self.rate - DOLL_TURN) * keep;
        self.yaw = (self.yaw + self.rate * dt).rem_euclid(TAU);
    }
}

/// Returns the hint under the picture of the robot: a drag on it turns it. It stands there, not
/// in the legend of the footer, which has no room left on the narrowest window.
pub(super) fn hint() -> impl Bundle {
    let node = Node {
        justify_content: JustifyContent::Center,
        margin: UiRect::top(px(theme::S2)),
        ..default()
    };
    (node, children![key_hint("Turn", "Drag")])
}

/// Turns the doll while the left button, pressed on its picture away from every cell, is held:
/// by how far the pointer moved across since the last frame.
pub(super) fn grab(
    (buttons, over, time): (Res<ButtonInput<MouseButton>>, Res<Over>, Res<Time>),
    window: Single<&Window, With<PrimaryWindow>>,
    views: Query<(&ComputedNode, &UiGlobalTransform), With<DollView>>,
    mut spins: Query<&mut Spin>,
    mut last: Local<Option<Vec2>>,
) {
    let cursor = window.physical_cursor_position();
    let on = |at: &Vec2| {
        views
            .iter()
            .any(|(node, place)| node.contains_point(*place, *at))
    };
    if buttons.just_pressed(MouseButton::Left) && over.0.is_none() {
        *last = cursor.filter(on);
    }
    if !buttons.pressed(MouseButton::Left) {
        *last = None;
    }
    let width = views.iter().next().map_or(1.0, |(node, _)| node.size.x);
    for mut spin in &mut spins {
        match (*last, cursor) {
            (Some(from), Some(to)) => spin.drag(to.x - from.x, width, time.delta_secs()),
            _ => spin.held = false,
        }
    }
    *last = last.and(cursor);
}

/// Turns every doll not held on its own, and stands it at its angle about its height alone.
pub(super) fn turn(time: Res<Time>, mut pivots: Query<(&mut Spin, &mut Transform), With<Pivot>>) {
    for (mut spin, mut pivot) in &mut pivots {
        if !spin.held {
            spin.coast(time.delta_secs());
        }
        pivot.rotation = Quat::from_rotation_y(spin.yaw);
    }
}
