//! Voice chat in a session: what this player says, captured off the main thread and sent as voice
//! records, and what the others say, heard as the physics between the two allows.
//!
//! Which way a voice goes is the key the speaker holds. The talk key, or the open microphone,
//! speaks through the air: heard from where the speaker stands, falling with distance, louder in
//! thick air and fainter in thin, dull behind a hill, and not at all in a vacuum unless the two
//! touch or sit in the same ship. The radio key speaks on the suit radio: heard in both ears
//! through a telephone band, anywhere around the same star the line between the two is clear of
//! planets, late by the time light takes, with static that grows with distance. A voice on the
//! radio is only on the radio: its speaker's helmet keeps it in.

mod hear;
mod law;
mod mouth;
mod route;
mod speaker;
#[cfg(test)]
mod tests_law;
mod tune;

use bevy::prelude::*;

use super::link::{Link, Receive};
use crate::screens::in_control;
use crate::sim::PlayerId;
use crate::ui::typing;

/// The other players heard talking now, by id, and whether on the radio.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct Talking(pub Vec<(PlayerId, bool)>);

/// Run condition: some other player was heard lately.
fn heard(speakers: Res<hear::Speakers>) -> bool {
    !speakers.0.is_empty()
}

/// Registers voice chat. Every system waits for [`Link`], so single player runs none, and the
/// microphone is opened only once the server welcomed this machine.
pub(super) fn plugin(app: &mut App) {
    let linked = resource_exists::<Link>;
    app.init_resource::<mouth::Mouth>()
        .init_resource::<hear::Speakers>()
        .init_resource::<Talking>()
        .add_systems(
            Update,
            (
                mouth::open.run_if(mouth::welcomed),
                mouth::steer.run_if(in_control).run_if(not(typing)),
                mouth::hush.run_if(typing),
                mouth::hush.run_if(not(in_control)),
                mouth::send.run_if(linked),
                hear::take.after(Receive).run_if(linked),
                route::route.run_if(heard),
                hear::hear.run_if(heard),
            )
                .chain(),
        )
        .add_systems(
            Update,
            (mouth::close, hear::forget.run_if(heard)).run_if(not(linked)),
        );
}
