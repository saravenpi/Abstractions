//! The layers that wait for their time, and how a due layer finds a voice: a free one, one being let
//! go for it, or the one the ears hear least when that one is quieter than itself.

use super::super::tune::{BANK, FOOT_VOICES, LATE, STEAL_FADE, WAITING};
use super::{Bank, LOOK};
use crate::audio::cues::voice::{Blip, Voice};
use crate::audio::spatial::Spot;

/// One layer waiting for its time to sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wait {
    /// The layer, with no delay of its own: the wait holds it.
    pub blip: Blip,
    /// How it reaches the ears.
    pub spot: Spot,
    /// Samples until it sounds; below zero once it is late.
    pub wait: f32,
    /// True for a layer of a footfall of a big animal.
    pub foot: bool,
}

impl Wait {
    /// Returns how loud the layer reaches the ears at its peak.
    pub fn loud(&self) -> f32 {
        self.blip.peak(self.blip.from) * (self.spot.air + self.spot.body)
    }
}

/// What a voice of the bank holds.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Held {
    /// Share of the level of the voice the ears hear: through the air and through the body.
    pub heard: f32,
    /// True for a layer of a footfall.
    pub foot: bool,
    /// True once the voice was taken for a louder layer and is letting go.
    pub taken: bool,
}

/// Where a due layer may sound.
enum Room {
    /// On this free voice, now.
    Free(usize),
    /// On a voice being let go, in a few milliseconds.
    Soon,
    /// Nowhere: every voice it may take is louder than itself.
    Full,
}

impl Bank {
    /// Puts `wait` among the layers that wait. With none free, it takes the place of the quietest
    /// of them if that one is quieter than itself; else it is dropped.
    pub(super) fn enqueue(&mut self, wait: Wait) {
        let loud = |i: &usize| self.waiting[*i].map_or(0.0, |w| w.loud());
        let slot = self.waiting.iter().position(Option::is_none).or_else(|| {
            let quietest = (0..WAITING).min_by(|a, b| loud(a).total_cmp(&loud(b)))?;
            (loud(&quietest) < wait.loud()).then_some(quietest)
        });
        if let Some(i) = slot {
            self.waiting[i] = Some(wait);
        }
    }

    /// Starts `wait` when it is due and finds a voice, and returns it while it must wait on. A late
    /// layer that found no voice in time, or one quieter than every voice it may take, is dropped.
    /// `spare` counts the voices being let go that no layer has claimed yet.
    pub(super) fn settle(&mut self, wait: Wait, spare: &mut usize) -> Option<Wait> {
        if wait.wait > 2.0 * LOOK {
            return Some(wait);
        }
        match self.room(&wait, spare) {
            Room::Free(i) => {
                self.begin(i, &wait);
                None
            }
            Room::Soon if wait.wait >= -LATE * self.rate => Some(wait),
            _ => None,
        }
    }

    /// Returns where the due layer `wait` may sound. A footfall over its share of voices may only
    /// take the voice of another footfall.
    fn room(&mut self, wait: &Wait, spare: &mut usize) -> Room {
        let capped = wait.foot && self.feet() >= FOOT_VOICES;
        let free = self.voices.iter().position(Voice::idle);
        if let Some(i) = free.filter(|_| !capped) {
            return Room::Free(i);
        }
        if *spare > 0 {
            *spare -= 1;
            return Room::Soon;
        }
        self.steal(wait, capped)
    }

    /// Lets go the voice the ears hear least, if it is quieter than `wait`, only a footfall when
    /// `capped`, and returns where `wait` may then sound.
    fn steal(&mut self, wait: &Wait, capped: bool) -> Room {
        let heard = |i: usize| self.voices[i].level() * self.held[i].heard;
        let quietest = (0..BANK)
            .filter(|i| !self.voices[*i].idle() && !self.held[*i].taken)
            .filter(|i| !capped || self.held[*i].foot)
            .min_by(|a, b| heard(*a).total_cmp(&heard(*b)));
        match quietest {
            Some(i) if heard(i) < wait.loud() => {
                self.voices[i].release(STEAL_FADE * self.rate);
                self.held[i].taken = true;
                match self.voices[i].idle() {
                    true => Room::Free(i),
                    false => Room::Soon,
                }
            }
            _ => Room::Full,
        }
    }

    /// Starts `wait` on voice `i`, late by what is left of its wait.
    fn begin(&mut self, i: usize, wait: &Wait) {
        let rate = self.rate;
        let blip = Blip {
            delay: wait.wait.max(0.0) / rate,
            ..wait.blip
        };
        let voice = &mut self.voices[i];
        voice.start(blip, 1.0, 1.0, rate);
        voice.ear.place(&wait.spot, rate);
        voice.ui = false;
        self.held[i] = Held {
            heard: wait.spot.air + wait.spot.body,
            foot: wait.foot,
            taken: false,
        };
    }

    /// Returns how many voices sound a footfall and are not being let go.
    fn feet(&self) -> usize {
        (0..BANK)
            .filter(|i| self.held[*i].foot && !self.held[*i].taken && !self.voices[*i].idle())
            .count()
    }
}
