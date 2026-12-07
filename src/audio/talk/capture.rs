//! The capture of the voice on a thread of its own: it opens the microphone, reads what it
//! captured every few milliseconds, encodes what the player says and hands the packets to the
//! game. The game says what to send; dropping the capture stops it.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use bevy::log::debug;

use super::encode::{Gate, Packet, Resample, Speak, encode, encoder, sends};
use super::mic::open;
use super::ring::Ring;
use super::tune::{FRAME, PACKETS, POLL_MS, RING, SPEECH_RATE};

/// What the game and the capture thread share.
#[derive(Debug, Default)]
struct Control {
    /// What to send, as [`Speak`] in order.
    speak: AtomicU8,
    /// Set when the capture must end.
    stop: AtomicBool,
}

/// The capture thread, seen from the game.
#[derive(Debug)]
pub struct Capture {
    /// What the game and the thread share.
    control: Arc<Control>,
    /// The packets of speech the thread encoded, behind a lock so the game may share the capture.
    packets: Mutex<Receiver<Packet>>,
    /// The thread.
    thread: Option<JoinHandle<()>>,
}

impl Capture {
    /// Starts capturing from the microphone called `name`, or the system one when it is empty.
    pub fn start(name: String) -> Self {
        let control = Arc::new(Control::default());
        let (out, packets) = sync_channel(PACKETS);
        let shared = control.clone();
        let thread = thread::Builder::new()
            .name("abstractions-mic".to_string())
            .spawn(move || run(&name, &shared, &out));
        Self {
            control,
            packets: Mutex::new(packets),
            thread: thread.ok(),
        }
    }

    /// Says what to send from now on.
    pub fn speak(&self, speak: Speak) {
        self.control.speak.store(speak as u8, Ordering::Relaxed);
    }

    /// Returns the next packet of speech, or nothing yet. Never blocks.
    pub fn poll(&mut self) -> Option<Packet> {
        self.packets.get_mut().ok()?.try_recv().ok()
    }
}

impl Drop for Capture {
    /// Ends the capture and waits for its thread, which sleeps a few milliseconds at most.
    fn drop(&mut self) {
        self.control.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Returns what `control` says to send.
fn speak_of(control: &Control) -> Speak {
    match control.speak.load(Ordering::Relaxed) {
        1 => Speak::Air,
        2 => Speak::Radio,
        3 => Speak::Open,
        _ => Speak::Quiet,
    }
}

/// The capture thread: opens the microphone `name`, then until told to stop encodes what it
/// captured into packets for `out`. Without a microphone or an encoder it ends: nothing is sent.
fn run(name: &str, control: &Control, out: &SyncSender<Packet>) {
    let ring = Arc::new(Ring::new(RING));
    let (Some(mic), Some(mut coder)) = (open(name, ring.clone()), encoder()) else {
        debug!("no microphone: this player is not heard");
        return;
    };
    let mut resample = Resample::new(mic.rate, SPEECH_RATE);
    let (mut raw, mut speech, mut gate) = (Vec::new(), Vec::new(), Gate::default());
    while !control.stop.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(POLL_MS));
        raw.clear();
        raw.extend(std::iter::from_fn(|| ring.pop()));
        resample.run(&raw, &mut speech);
        let whole = speech.len() / FRAME * FRAME;
        for frame in speech[..whole].as_chunks::<FRAME>().0 {
            let packet = sends(speak_of(control), &mut gate, frame)
                .and_then(|radio| encode(&mut coder, frame, radio));
            if let Some(packet) = packet {
                let _ = out.try_send(packet);
            }
        }
        speech.drain(..whole);
    }
}
