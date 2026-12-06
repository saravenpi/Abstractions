//! What the others say: the voice records of the frame kept per speaker on a free line, then
//! decoded into that line once their voice has come, and who is heard talking.

use std::collections::HashMap;

use abstractions_net::wire::{Kind, RADIO, decode_voice, records};
use bevy::prelude::*;

use super::Talking;
use super::speaker::Speaker;
use super::tune::{LINE_IDLE, SHOWN};
use crate::audio::Talk;
use crate::audio::talk::Heard;
use crate::audio::talk::tune::LINES;
use crate::net::link::{Inbox, Link};
use crate::sim::PlayerId;

/// Every other player who spoke lately, each on a line of the mixer.
#[derive(Resource, Debug, Default)]
pub struct Speakers(pub HashMap<PlayerId, Speaker>);

impl Speakers {
    /// Returns a line no speaker holds, if any is left.
    fn free(&self) -> Option<usize> {
        (0..LINES).find(|line| self.0.values().all(|speaker| speaker.line != *line))
    }

    /// Returns the speaker `player`, given a free line at local time `now` when new, or nothing
    /// when no line is left.
    fn of(&mut self, player: PlayerId, now: f64) -> Option<&mut Speaker> {
        if !self.0.contains_key(&player) {
            let speaker = self.free().and_then(|line| Speaker::new(line, now))?;
            self.0.insert(player, speaker);
        }
        self.0.get_mut(&player)
    }
}

/// Returns the voice records of `batch` from players other than `you`: who speaks, the number and
/// the Opus bytes of the packet, and whether it came on the radio.
fn voices(
    batch: &[u8],
    you: Option<PlayerId>,
) -> impl Iterator<Item = (PlayerId, (u16, &[u8]), bool)> {
    records(batch).filter_map(move |record| {
        let head = record.head;
        let theirs = head.kind == Kind::Voice && Some(head.player) != you;
        let packet = decode_voice(record.body).filter(|_| theirs)?;
        Some((head.player, packet, head.flags & RADIO != 0))
    })
}

/// Keeps every voice record of the frame from another player, giving a new speaker a free line.
/// A speaker with no line left is not heard.
pub fn take(
    inbox: Res<Inbox>,
    link: Res<Link>,
    mut speakers: ResMut<Speakers>,
    time: Res<Time<Real>>,
) {
    let now = time.elapsed_secs_f64();
    for (player, packet, radio) in inbox.0.iter().flat_map(|batch| voices(batch, link.you)) {
        if let Some(speaker) = speakers.of(player, now) {
            speaker.keep(packet, radio, now);
        }
    }
}

/// Decodes the voices that have come into their lines, frees the line of a speaker silent for a
/// while, and lists who is heard talking.
pub fn hear(
    mut speakers: ResMut<Speakers>,
    talk: Res<Talk>,
    time: Res<Time<Real>>,
    mut talking: ResMut<Talking>,
) {
    let now = time.elapsed_secs_f64();
    for speaker in speakers.0.values_mut() {
        speaker.hear(now, &talk.bus().lines[speaker.line]);
    }
    speakers
        .0
        .retain(|_, speaker| speaker.waits() || now - speaker.last < LINE_IDLE);
    let heard = speakers
        .0
        .iter()
        .filter(|(_, speaker)| now - speaker.last < SHOWN);
    let mut list: Vec<(PlayerId, bool)> = heard.map(|(id, speaker)| (*id, speaker.radio)).collect();
    list.sort_unstable_by_key(|(id, _)| id.0);
    talking.set_if_neq(Talking(list));
}

/// Forgets every speaker once the session is over and silences their lines: what is left in them
/// plays out at no gain.
pub fn forget(mut speakers: ResMut<Speakers>, mut talking: ResMut<Talking>, talk: Res<Talk>) {
    for speaker in speakers.0.values() {
        talk.bus().lines[speaker.line].publish(&Heard::default());
    }
    speakers.0.clear();
    talking.set_if_neq(Talking::default());
}
