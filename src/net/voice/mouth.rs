//! What this player says: the capture of the microphone, started once the server welcomed this
//! machine and ended with the session, told what to send by the keys, and its packets sent as
//! voice records in one batch a frame.

use abstractions_net::wire::{self, Head, Kind, RADIO, Record, encode_voice, push_within};
use bevy::prelude::*;

use crate::audio::talk::{Capture, Packet, Speak};
use crate::net::link::Link;
use crate::settings::{Persistent, Settings};
use crate::sim::PlayerId;
use crate::space::{Clock, Location};

/// The microphone of this machine in a session, and the buffers its records are written in.
#[derive(Resource, Debug, Default)]
pub struct Mouth {
    /// The capture, while it runs.
    capture: Option<Capture>,
    /// The microphone it was opened on: empty for the one the system picks.
    opened: String,
    /// Number of the next packet.
    seq: u16,
    /// The datagram being written.
    batch: Vec<u8>,
    /// The body of the record being written.
    body: Vec<u8>,
}

/// Run condition: the server gave this machine its id.
pub fn welcomed(link: Option<Res<Link>>) -> bool {
    link.is_some_and(|link| link.you.is_some())
}

/// Starts the capture on the microphone of the settings, and starts it again when the setting
/// changes.
pub fn open(mut mouth: ResMut<Mouth>, settings: Res<Persistent<Settings>>) {
    let wanted = &settings.audio.microphone;
    if mouth.capture.is_some() && mouth.opened == *wanted {
        return;
    }
    mouth.capture = None;
    mouth.opened.clone_from(wanted);
    mouth.capture = Some(Capture::start(wanted.clone()));
}

/// Ends the capture once the session is over.
pub fn close(mut mouth: ResMut<Mouth>) {
    if mouth.capture.is_some() {
        mouth.capture = None;
    }
}

/// Returns what the keys held and the settings say to send: the radio key first, then the talk
/// key, then the open microphone.
pub fn speak(keys: &ButtonInput<KeyCode>, settings: &Settings) -> Speak {
    if keys.pressed(settings.controls.keys.radio) {
        Speak::Radio
    } else if keys.pressed(settings.controls.keys.talk) {
        Speak::Air
    } else if settings.audio.open_mic {
        Speak::Open
    } else {
        Speak::Quiet
    }
}

/// Tells the capture what the keys and the settings say to send.
pub fn steer(
    mouth: Res<Mouth>,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Persistent<Settings>>,
) {
    if let Some(capture) = &mouth.capture {
        capture.speak(speak(&keys, &settings));
    }
}

/// Tells the capture to send nothing, while the player types or a menu holds the controls.
pub fn hush(mouth: Res<Mouth>) {
    if let Some(capture) = &mouth.capture {
        capture.speak(Speak::Quiet);
    }
}

impl Mouth {
    /// Adds `packet` to the batch as a voice record of `player` at universe time `time`, from the
    /// body `location` the player is at: the server puts it in the frame of the robot of the
    /// player. A full batch is sent on `link` first, within `max` bytes.
    fn add(
        &mut self,
        packet: &Packet,
        (player, location, time): (PlayerId, &Location, f64),
        (link, max): (&mut Link, usize),
    ) {
        self.body.clear();
        encode_voice(self.seq, packet.opus(), &mut self.body);
        self.seq = self.seq.wrapping_add(1);
        let head = Head {
            player,
            kind: Kind::Voice,
            frame: wire::Frame::Surface(location.body),
            time,
            flags: if packet.radio { RADIO } else { 0 },
        };
        let record = Record {
            head,
            body: self.body.as_slice(),
        };
        if !push_within(&mut self.batch, &record, max) && !self.batch.is_empty() {
            link.send_records(&self.batch);
            self.batch.clear();
            push_within(&mut self.batch, &record, max);
        }
    }
}

/// Sends every packet the capture encoded since the last frame, in as few datagrams as fit.
pub fn send(
    mut mouth: ResMut<Mouth>,
    mut link: ResMut<Link>,
    (clock, location): (Res<Clock>, Option<Res<Location>>),
) {
    let (Some(player), Some(location), max) = (link.you, location, link.max_datagram()) else {
        return;
    };
    let Some(mut capture) = mouth.capture.take() else {
        return;
    };
    mouth.batch.clear();
    while let Some(packet) = capture.poll() {
        mouth.add(
            &packet,
            (player, &*location, clock.seconds),
            (&mut *link, max),
        );
    }
    mouth.capture = Some(capture);
    if !mouth.batch.is_empty() && max > 0 {
        link.send_records(&mouth.batch);
    }
}
