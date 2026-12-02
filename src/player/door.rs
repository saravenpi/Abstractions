//! The door of the habitat of the home base, as the robot uses it: the interact key opens and
//! closes it from either side, and any robot that stands in the doorway keeps it from shutting on
//! it. Nothing opens it but the key.

use bevy::prelude::*;

use super::{Interact, Player, Verb};
use crate::audio::AudioCue;
use crate::avatar::Avatar;
use crate::home::{Base, Door};
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Frame};

/// The robots of the other players of a session: puppets with no parent.
type Others = (With<Avatar>, Without<ChildOf>, Without<Player>);

/// Returns true when the anchor is on the round ground of the planet of `base`, where its points
/// can be read.
fn at_home(anchor: &Anchor, base: &Base) -> bool {
    anchor.frame == Frame::Surface(base.body) && !anchor.flat
}

/// Marks the door held while the robot of this machine or of another player stands in the doorway,
/// which keeps it from shutting, and lets it go when the doorway is free. It never opens the door.
pub(super) fn hold(
    (anchor, base): (Res<Anchor>, Res<Base>),
    player: Query<&Transform, With<Player>>,
    others: Query<&Transform, Others>,
    mut door: ResMut<Door>,
) {
    let within = |body: &Transform| base.in_doorway(anchor.to_frame(body.translation));
    let held = at_home(&anchor, &base) && player.iter().chain(&others).any(within);
    if door.held != held {
        door.held = held;
    }
}

/// Offers to open or to close the door while the robot stands within reach of it, on either side,
/// and does it when the interact key is pressed. The latch clicks whenever the door is asked the
/// other way, by this player or by another.
pub(super) fn press(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (anchor, base): (Res<Anchor>, Res<Base>),
    player: Query<&Transform, With<Player>>,
    (mut interact, mut door): (ResMut<Interact>, ResMut<Door>),
    (cues, mut last): (Option<ResMut<Messages<AudioCue>>>, Local<bool>),
) {
    if *last != door.open {
        *last = door.open;
        if let Some(mut cues) = cues {
            cues.write(AudioCue::Switch);
        }
    }
    let near = |body: &Transform| base.at_door(anchor.to_frame(body.translation));
    if !at_home(&anchor, &base) || !player.single().is_ok_and(near) {
        return;
    }
    let thing = if door.open { "Close door" } else { "Open door" };
    interact.offer(Verb::Door, thing);
    if interact.pressed(Verb::Door, &keys, settings.controls.keys.ship.board) {
        door.open = !door.open;
    }
}
