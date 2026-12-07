//! One other player who speaks: their packets waiting until their voice has come, at the time they
//! were sent plus the time sound or light takes on the shared universe clock, the decoder of their
//! speech, and the line of the mixer it plays on while it does.

use std::collections::VecDeque;
use std::sync::Mutex;

use abstractions_net::wire::voice::{OPUS_MAX, VOICE_FRAME};
use opus::{Channels, Decoder};

use super::route::Ways;
use super::tune::{CONCEAL, MESSAGE_KEPT, SHOWN};
use crate::audio::talk::Line;
use crate::audio::talk::tune::SPEECH_RATE;

/// Most samples one packet decodes to: 120 milliseconds, the longest frame of Opus.
const PCM_MAX: usize = 5_760;

/// Most packets kept for one speaker.
const WAITING_MAX: usize = (MESSAGE_KEPT / VOICE_FRAME) as usize;

/// One packet on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Packet {
    /// Universe time it was sent at, in seconds.
    pub sent: f64,
    /// Its number.
    pub seq: u16,
    /// Whether it came on the radio.
    pub radio: bool,
    /// The Opus bytes, of which `len` count.
    pub bytes: [u8; OPUS_MAX],
    /// How many bytes count.
    pub len: usize,
}

/// One other player who speaks.
#[derive(Debug)]
pub struct Speaker {
    /// The line of the mixer they play on, while they do.
    pub line: Option<usize>,
    /// How their voice reaches this player, worked out each frame.
    pub ways: Ways,
    /// Whether their last packet heard came on the radio.
    pub radio: bool,
    /// Universe time their last packet was heard, or just out of [`SHOWN`] when none was yet.
    pub last: f64,
    /// Seconds their last packet heard took to come.
    pub late: f64,
    /// Whether packets of theirs were dropped for lack of room since their queue was last empty.
    pub lost: bool,
    /// The packets on their way, oldest first.
    waiting: VecDeque<Packet>,
    /// The number of the packet expected next.
    next: Option<u16>,
    /// The decoder of their speech, behind a lock only to be shared between threads.
    decoder: Mutex<Decoder>,
}

impl Speaker {
    /// Returns a speaker first heard of at universe time `now`, or nothing when the decoder does
    /// not open.
    pub fn new(now: f64) -> Option<Self> {
        let decoder = Decoder::new(SPEECH_RATE, Channels::Mono).ok()?;
        Some(Self {
            line: None,
            ways: Ways::default(),
            radio: false,
            last: now - SHOWN,
            late: 0.0,
            lost: false,
            waiting: VecDeque::new(),
            next: None,
            decoder: Mutex::new(decoder),
        })
    }

    /// Keeps the packet `opus` number `seq`, sent at universe time `sent`, no later than `now`,
    /// until its voice has come. The oldest is dropped when too many wait.
    pub fn keep(&mut self, (seq, opus): (u16, &[u8]), (radio, sent): (bool, f64), now: f64) {
        let mut packet = Packet {
            sent: sent.min(now),
            seq,
            radio,
            bytes: [0; OPUS_MAX],
            len: opus.len().min(OPUS_MAX),
        };
        packet.bytes[..packet.len].copy_from_slice(&opus[..packet.len]);
        if self.waiting.len() >= WAITING_MAX {
            self.waiting.pop_front();
            self.lost = true;
        }
        self.waiting.push_back(packet);
    }

    /// Returns the universe time the oldest waiting packet is heard at, or nothing when none
    /// waits or its way is cut.
    pub fn due(&self) -> Option<f64> {
        let packet = self.waiting.front()?;
        let (_, delay) = self.ways.of(packet.radio)?;
        Some(packet.sent + delay)
    }

    /// Drops the oldest packets of a radio whose way is cut: they never come.
    pub fn prune(&mut self) {
        while self.due().is_none() && self.waits() {
            self.waiting.pop_front();
        }
    }

    /// Returns whether packets still wait.
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Decodes into `line` every packet whose voice has come by universe time `now`, filling in a
    /// few lost ones and skipping one that comes after a newer one. A packet on a radio whose way
    /// is cut never comes.
    pub fn hear(&mut self, now: f64, line: &Line) {
        let mut pcm = [0.0_f32; PCM_MAX];
        while let Some(packet) = self.waiting.front().copied() {
            let Some((_, delay)) = self.ways.of(packet.radio) else {
                self.waiting.pop_front();
                continue;
            };
            if packet.sent + delay > now {
                break;
            }
            self.waiting.pop_front();
            let lost = self.next.map_or(0, |next| packet.seq.wrapping_sub(next));
            let Ok(decoder) = self.decoder.get_mut() else {
                return;
            };
            if lost < u16::MAX / 2 {
                decode(decoder, &packet, lost, (&mut pcm, line));
                self.next = Some(packet.seq.wrapping_add(1));
                (self.radio, self.last, self.late) = (packet.radio, now, delay);
            }
        }
        self.lost &= self.waits();
    }
}

/// Decodes `packet` with `decoder` into `line` through `pcm`, after guessing the `lost` packets
/// before it, the last from the error correction it carries, when few were lost.
fn decode(decoder: &mut Decoder, packet: &Packet, lost: u16, (pcm, line): (&mut [f32], &Line)) {
    let opus = &packet.bytes[..packet.len];
    if (1..=CONCEAL).contains(&lost) {
        for _ in 1..lost {
            play(decoder, &[], false, (&mut *pcm, line));
        }
        play(decoder, opus, true, (&mut *pcm, line));
    }
    play(decoder, opus, false, (pcm, line));
}

/// Decodes `opus` with `decoder` into `pcm`, from the error correction it carries for the packet
/// before when `fec`, or a guess at a lost packet when it is empty, and writes the speech into
/// `line`.
fn play(decoder: &mut Decoder, opus: &[u8], fec: bool, (pcm, line): (&mut [f32], &Line)) {
    let frame = (SPEECH_RATE as f64 * VOICE_FRAME) as usize;
    let room = if opus.is_empty() || fec {
        frame
    } else {
        pcm.len()
    };
    if let Ok(count) = decoder.decode_float(opus, &mut pcm[..room], fec) {
        line.ring.push(&pcm[..count]);
    }
}
