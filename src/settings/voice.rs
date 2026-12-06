//! How loud the voice of each other player is: a volume and a mute per name, kept between
//! sessions. A player not listed is heard at full volume.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Most volume of a voice: twice as loud.
pub const PEER_MAX: f32 = 2.0;

/// How loud one other player is.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(default)]
pub struct Peer {
    /// Gain of the voice, from 0 to [`PEER_MAX`].
    pub volume: f32,
    /// Whether the voice is not played at all.
    pub muted: bool,
}

impl Default for Peer {
    /// Full volume, heard.
    fn default() -> Self {
        Self {
            volume: 1.0,
            muted: false,
        }
    }
}

impl Peer {
    /// Returns the gain the voice is played at: nothing while muted.
    pub fn gain(&self) -> f32 {
        match self.muted {
            true => 0.0,
            false => self.volume.clamp(0.0, PEER_MAX),
        }
    }
}

/// The volume and mute of every player the player set one for, by name.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(transparent)]
pub struct Peers(pub BTreeMap<String, Peer>);

impl Peers {
    /// Returns how loud the player called `name` is.
    pub fn of(&self, name: &str) -> Peer {
        self.0.get(name).copied().unwrap_or_default()
    }

    /// Sets the volume of `name` to `percent` of its level, within 0 and [`PEER_MAX`].
    pub fn set(&mut self, name: &str, percent: i32) {
        let peer = self.0.entry(name.to_string()).or_default();
        peer.volume = (percent as f32 / 100.0).clamp(0.0, PEER_MAX);
    }

    /// Mutes `name`, or lets it be heard again.
    pub fn mute(&mut self, name: &str, muted: bool) {
        self.0.entry(name.to_string()).or_default().muted = muted;
    }
}
