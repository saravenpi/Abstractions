//! Whether a guest has what it needs to play the world of the server: the dug ground and the other
//! players. The dug ground is in once the first pong after the welcome arrives: the game pings only
//! once joined, and the server answers a ping after the logs it sent with the welcome, on the same
//! ordered stream. The others are in once the first batch of their state arrives, or at once when
//! nobody else is there.

use std::sync::atomic::{AtomicBool, Ordering};

use abstractions_net::wire::ServerMsg;
use bevy::prelude::*;

use super::tune::GUEST_WAIT;
use crate::net::link::{FromServer, Inbox};

/// What a guest still waits for after the welcome. Only a game that joined a server holds it.
#[derive(Resource, Debug, Default)]
pub struct GuestReady {
    /// The dug ground of the server is received and written into the world.
    pub digs: bool,
    /// The state of the other players arrived, or nobody else is there.
    pub players: bool,
    /// Seconds of real time since startup when the welcome arrived.
    pub since: f32,
    /// Whether the wait that ran out was told in the log.
    told: AtomicBool,
}

impl GuestReady {
    /// Returns the wait of a guest welcomed at `since` seconds of real time, alone in the world or
    /// not.
    pub fn new(alone: bool, since: f32) -> Self {
        Self {
            players: alone,
            since,
            ..Self::default()
        }
    }

    /// Returns true when the guest has both, or when [`GUEST_WAIT`] seconds passed since the
    /// welcome at `now` seconds of real time: then it warns once of what it did not get.
    pub fn ready(&self, now: f32) -> bool {
        if self.digs && self.players {
            return true;
        }
        if now - self.since < GUEST_WAIT {
            return false;
        }
        if !self.told.swap(true, Ordering::Relaxed) {
            let digs = (!self.digs).then_some("dug ground");
            let players = (!self.players).then_some("other players");
            let missed: Vec<&str> = digs.into_iter().chain(players).collect();
            warn!(
                "joined without the {} after {GUEST_WAIT} s",
                missed.join(" and ")
            );
        }
        true
    }

    /// Returns what the guest still waits for, the dug ground first, or nothing once it has both.
    pub fn waiting_for(&self) -> Option<&'static str> {
        match (self.digs, self.players) {
            (false, _) => Some("dug ground"),
            (true, false) => Some("other players"),
            (true, true) => None,
        }
    }
}

/// Marks the dug ground in on the first pong after the welcome, and the other players on the first
/// batch of their state. It runs after every system of the frame that writes what the server sent.
pub fn watch(
    mut from: MessageReader<FromServer>,
    inbox: Option<Res<Inbox>>,
    mut ready: ResMut<GuestReady>,
) {
    let pong =
        |seen: bool, FromServer(msg): &FromServer| seen || matches!(msg, ServerMsg::Pong { .. });
    let ponged = from.read().fold(false, pong);
    let heard = inbox.is_some_and(|inbox| !inbox.0.is_empty());
    if ponged && !ready.digs {
        ready.digs = true;
    }
    if heard && !ready.players {
        ready.players = true;
    }
}
