//! What the others say: the voice records of the frame kept per speaker until their voice has
//! come, decoded then into a free line of the mixer, and who is heard talking or has a message on
//! its way.

use std::collections::HashMap;

use abstractions_net::wire::{Kind, RADIO, decode_voice, records};
use bevy::prelude::*;

use super::speaker::Speaker;
use super::tune::{LINE_IDLE, MESSAGE_LATE, SHOWN, SPEAKERS_MAX};
use super::{Talker, Talking};
use crate::audio::Talk;
use crate::audio::talk::tune::LINES;
use crate::audio::talk::{Bus, Heard};
use crate::net::link::{Inbox, Link};
use crate::sim::PlayerId;
use crate::space::Clock;

/// Every other player who spoke lately or whose speech is on its way.
#[derive(Resource, Debug, Default)]
pub struct Speakers(pub HashMap<PlayerId, Speaker>);

impl Speakers {
    /// Returns the speaker `player`, first heard of at universe time `now` when new, or nothing
    /// when too many are kept.
    fn of(&mut self, player: PlayerId, now: f64) -> Option<&mut Speaker> {
        if !self.0.contains_key(&player) && self.0.len() < SPEAKERS_MAX {
            self.0.insert(player, Speaker::new(now)?);
        }
        self.0.get_mut(&player)
    }
}

/// One voice record: who speaks, the number and the Opus bytes of the packet, whether on the
/// radio, and the universe time it was sent at.
type Said<'a> = (PlayerId, (u16, &'a [u8]), (bool, f64));

/// Returns the voice records of `batch` from players other than `you`.
fn voices(batch: &[u8], you: Option<PlayerId>) -> impl Iterator<Item = Said<'_>> {
    records(batch).filter_map(move |record| {
        let head = record.head;
        let theirs = head.kind == Kind::Voice && Some(head.player) != you;
        let packet = decode_voice(record.body).filter(|_| theirs)?;
        Some((head.player, packet, (head.flags & RADIO != 0, head.time)))
    })
}

/// Keeps every voice record of the frame from another player until its voice has come.
pub fn take(inbox: Res<Inbox>, link: Res<Link>, mut speakers: ResMut<Speakers>, clock: Res<Clock>) {
    let now = clock.seconds;
    for (player, packet, sent) in inbox.0.iter().flat_map(|batch| voices(batch, link.you)) {
        if let Some(speaker) = speakers.of(player, now) {
            speaker.keep(packet, sent, now);
        }
    }
}

/// Returns how `speaker` shows at universe time `now`: talking, or with a message on its way, or
/// not at all.
fn shown(player: PlayerId, speaker: &Speaker, now: f64) -> Option<Talker> {
    let talking = now - speaker.last < SHOWN;
    let wait = speaker.due().map_or(0.0, |due| due - now);
    let coming = wait >= MESSAGE_LATE;
    (talking || coming).then_some(Talker {
        player,
        radio: speaker.radio,
        wait: if talking { 0.0 } else { wait },
        late: speaker.late,
        lost: speaker.lost,
    })
}

/// Gives `speaker` a line not `used` on `bus` once its voice has come by universe time `now`,
/// decodes it there with how it is heard, and frees the line once it has been silent a while.
fn play(speaker: &mut Speaker, used: &mut [bool; LINES], bus: &Bus, now: f64) {
    speaker.prune();
    if speaker.line.is_none() && speaker.due().is_some_and(|due| due <= now) {
        speaker.line = used.iter().position(|taken| !taken);
    }
    let Some(at) = speaker.line else {
        return;
    };
    used[at] = true;
    let line = &bus.lines[at];
    speaker.hear(now, line);
    let ways = speaker.ways.of(speaker.radio);
    line.publish(&ways.map_or(Heard::default(), |(heard, _)| heard));
    if now - speaker.last > LINE_IDLE && speaker.due().is_none_or(|due| due > now) {
        line.publish(&Heard::default());
        speaker.line = None;
    }
}

/// Gives a free line to every speaker whose voice has come, decodes it there with how it is heard,
/// frees the line of a speaker silent for a while, forgets one with nothing left, and lists who
/// talks.
pub fn hear(
    mut speakers: ResMut<Speakers>,
    (talk, clock): (Res<Talk>, Res<Clock>),
    mut talking: ResMut<Talking>,
) {
    let now = clock.seconds;
    let mut used = [false; LINES];
    speakers
        .0
        .values()
        .filter_map(|s| s.line)
        .for_each(|line| used[line] = true);
    for speaker in speakers.0.values_mut() {
        play(speaker, &mut used, talk.bus(), now);
    }
    speakers
        .0
        .retain(|_, speaker| speaker.waits() || now - speaker.last < LINE_IDLE);
    let mut list: Vec<Talker> = speakers
        .0
        .iter()
        .filter_map(|(id, s)| shown(*id, s, now))
        .collect();
    list.sort_unstable_by(|a, b| a.wait.total_cmp(&b.wait).then(a.player.0.cmp(&b.player.0)));
    talking.set_if_neq(Talking(list));
}

/// Forgets every speaker once the session is over and silences their lines: what is left in them
/// plays out at no gain.
pub fn forget(mut speakers: ResMut<Speakers>, mut talking: ResMut<Talking>, talk: Res<Talk>) {
    for line in speakers.0.values().filter_map(|speaker| speaker.line) {
        talk.bus().lines[line].publish(&Heard::default());
    }
    speakers.0.clear();
    talking.set_if_neq(Talking::default());
}
