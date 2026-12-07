//! Voice chat in a session: what this player says, captured off the main thread and sent as voice
//! records, and what the others say, heard as the physics between the two allows.
//!
//! Which way a voice goes is the key the speaker holds. The talk key, or the open microphone,
//! speaks through the air: heard from where the speaker stands, falling with distance, louder in
//! thick air and fainter in thin, dull behind a hill, and not at all in a vacuum unless the two
//! touch or sit in the same ship. The radio key speaks on the radio of the suit, or of the ship
//! the speaker sits in: heard in both ears through a telephone band, as far as its link budget
//! carries it ([`link`]) along a line no body cuts, straight or through a ship or the base that
//! sees both ends ([`path`]). A voice on the radio is only on the radio: its speaker's helmet
//! keeps it in.
//!
//! The server relays a voice at once. This machine plays each packet at the universe time it was
//! sent plus the time sound or light takes to come, so a call from another planet arrives minutes
//! later as a voice message, shown on the HUD while it is on its way.

mod hear;
mod law;
mod link;
mod mouth;
mod path;
mod route;
mod sky;
mod speaker;
#[cfg(test)]
mod tests_law;
#[cfg(test)]
mod tests_link;
mod tune;

pub use tune::MESSAGE_LATE;

use bevy::prelude::*;

use super::link::{Link, Receive};
use crate::audio::Talk;
use crate::screens::in_control;
use crate::settings::{Persistent, Settings};
use crate::sim::PlayerId;
use crate::space::Clock;
use crate::ui::typing;

/// One other player heard talking, or whose voice message is on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Talker {
    /// Who.
    pub player: PlayerId,
    /// Whether on the radio.
    pub radio: bool,
    /// Seconds until their message arrives: 0 while they are heard.
    pub wait: f64,
    /// Seconds their voice took to come, the last time it was heard.
    pub late: f64,
    /// Whether part of their message was dropped for lack of room.
    pub lost: bool,
}

/// The other players heard talking now or whose message is on its way, soonest first.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Talking(pub Vec<Talker>);

/// Run condition: some other player was heard lately.
fn heard(speakers: Res<hear::Speakers>) -> bool {
    !speakers.0.is_empty()
}

/// Run condition: the audio mixer, settings, input and clock exist so voice chat can run.
fn ready(
    settings: Option<Res<Persistent<Settings>>>,
    talk: Option<Res<Talk>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    clock: Option<Res<Clock>>,
) -> bool {
    settings.is_some() && talk.is_some() && keys.is_some() && clock.is_some()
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
                mouth::steer
                    .run_if(linked)
                    .run_if(in_control)
                    .run_if(not(typing)),
                mouth::hush.run_if(linked).run_if(typing),
                mouth::hush.run_if(linked).run_if(not(in_control)),
                mouth::send.run_if(linked),
                hear::take.after(Receive).run_if(linked),
                route::route.run_if(heard),
                hear::hear.run_if(heard),
            )
                .chain()
                .run_if(ready),
        )
        .add_systems(
            Update,
            (mouth::close, hear::forget.run_if(heard)).run_if(not(linked)),
        );
}
