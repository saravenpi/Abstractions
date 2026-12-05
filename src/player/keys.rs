//! The input code of the body: the keyboard and the view of this machine as intents of the
//! local player. Only here, the camera and the interface may assume there is one player.

use bevy::prelude::*;

use super::eyes::STEER;
use super::intent::axis;
use super::lead::View;
use crate::settings::{Persistent, Settings};
use crate::sim::{Intent, IntentOf, PlayerId};
use crate::view::{Heading, Look, ViewPrefs};

/// What the hands of the local robot ask of its facing. A drawn tool squares the body to the view in
/// third person while it stands or strikes, so a blow goes where the crosshair points; walking with
/// it drawn and no strike under way, the body turns to where it goes.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Squared {
    /// True while a tool is in the hands.
    pub drawn: bool,
    /// True while that tool strikes, guards, throws or is slung, and all the while a gun is in the
    /// hands.
    pub striking: bool,
}

impl Squared {
    /// Returns true when the body faces the view: a strike under way or a gun in the hands, or a
    /// tool drawn and the body not `moving`.
    pub fn squares(self, moving: bool) -> bool {
        self.striking || self.drawn && !moving
    }
}

/// Returns the intents the held keys `keys`, the steer button and the `view` ask for under the
/// keymap of `settings`. The yaw keys are the ship's turn keys.
fn intents(
    (keys, steer): (&ButtonInput<KeyCode>, bool),
    settings: &Settings,
    view: View,
    turn: f32,
) -> [Option<Intent>; 8] {
    let map = &settings.controls.keys;
    let yaw = axis(keys, map.ship.turn_right, map.ship.turn_left);
    [
        Some(Intent::Move {
            forward: axis(keys, map.forward, map.back),
            strafe: axis(keys, map.right, map.left),
        }),
        Some(Intent::Look {
            yaw: view.yaw,
            pitch: view.pitch,
            turn,
            behind: view.third,
        }),
        keys.pressed(map.jump).then_some(Intent::Jump),
        keys.pressed(map.sprint).then_some(Intent::Boost),
        keys.pressed(map.crouch).then_some(Intent::Crouch),
        keys.just_pressed(map.wings).then_some(Intent::Wings),
        (yaw != 0.0).then_some(Intent::Yaw(yaw)),
        steer.then_some(Intent::Steer),
    ]
}

/// Sends what the keys and the view ask this frame as intents of the local player.
///
/// The look is the view the camera rig will show: the angles it holds, turned by what the mouse
/// asks. On the wings it aims the body only while the steer button is held. A drawn tool squares
/// the body to the view, see [`Squared`]. It runs on every
/// frame, so that a key held down since a menu or the ship does not count as pressed again when
/// the body takes over. Out of `control`, while a screen or a text entry has the keys, it reads no
/// key and no button, so the body stands still.
pub(super) fn send(
    In(control): In<bool>,
    (live, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (buttons, squared): (Res<ButtonInput<MouseButton>>, Option<Res<Squared>>),
    (heading, look, prefs): (Res<Heading>, Res<Look>, Res<ViewPrefs>),
    mut out: MessageWriter<IntentOf>,
) {
    let none = ButtonInput::<KeyCode>::default();
    let keys = if control { &*live } else { &none };
    let map = &settings.controls.keys;
    let moving = axis(keys, map.forward, map.back) != 0.0 || axis(keys, map.right, map.left) != 0.0;
    let mut view = View::ahead(&heading, &look, prefs.on_foot);
    view.third &= !squared.is_some_and(|squared| squared.squares(moving));
    let held = (keys, control && buttons.pressed(STEER));
    let asked = intents(held, &settings, view, look.yaw_delta);
    out.write_batch(asked.into_iter().flatten().map(|intent| IntentOf {
        player: PlayerId::LOCAL,
        intent,
    }));
}
