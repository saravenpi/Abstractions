//! One calling animal: its organ, its tract and the way to the ear, sample by sample.
//!
//! The source is brought to a steady root mean square before its envelope, so a voice whose
//! harmonics miss the formants is as loud as one whose harmonics hit them; the envelope, the trill
//! and the distance then set its level. The sub of a big body joins it at the same level after the
//! tract, which would strip it, and the buzz of a scream moves the level of both. The scream over a
//! roar rings its own resonance and joins the shaped body before the follower, so the three layers
//! of a big call share one level.
//!
//! The follower learns each note afresh and holds through the rests, so a note never starts loud
//! while it catches up ([`follow`]). A voice taken for another call fades out before it starts the
//! new one ([`hand`]).

mod follow;
mod hand;
mod organ;

use super::folds::Push;
use super::larynx::Larynx;
use super::notes::Note;
use super::plan::Plan;
use super::pulses::Pulses;
use super::shape::Source;
use super::tract::Tract;
use super::tune::{BODY_RMS, FOLLOW};
use crate::audio::dsp::osc::{Phasor, sine};
use crate::audio::dsp::rand::Noise;
use crate::audio::spatial::{Ear, Spot};
use crate::audio::voice::{Heft, Layers};
use follow::Follow;
use hand::Hand;

/// One voice of an animal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throat {
    /// The call it sounds.
    pub plan: Plan,
    /// Whether it sounds.
    live: bool,
    /// Seconds into the call.
    pub at: f32,
    /// Sample rate in hertz.
    rate: f32,
    /// The follower of the level of the shaped source.
    level: Follow,
    /// The vocal folds, the grit and the scream.
    larynx: Larynx,
    /// The file.
    pulses: Pulses,
    /// Phases of the syrinx, the vibrato and the trill.
    osc: [Phasor; 3],
    /// Phases of the sub, the buzz and the screech.
    layers: Layers,
    /// The tract and the way to the ear.
    tract: Tract,
    /// Breath and scrape.
    noise: Noise,
    /// The call it hands over to once it has faded out, if it was taken for one.
    hand: Option<Hand>,
    /// The two ears: where the call comes from.
    pub ear: Ear,
    /// Samples since the start, to retune now and then.
    tick: u32,
}

impl Throat {
    /// Builds a silent voice with its own noise, for a sample `rate`.
    pub fn new(seed: u32, rate: f32, plan: Plan) -> Self {
        Self {
            plan,
            live: false,
            at: 0.0,
            rate,
            level: Follow::new(FOLLOW, rate),
            larynx: Larynx::new(0.5, &Heft::NONE, rate),
            pulses: Pulses::default(),
            osc: [Phasor(0.0); 3],
            layers: Layers::default(),
            tract: Tract::default(),
            noise: Noise::new(seed),
            hand: None,
            ear: Ear::new(1.0),
            tick: 0,
        }
    }

    /// Returns true when the voice is free.
    pub fn idle(&self) -> bool {
        !self.live
    }

    /// Starts `plan`, heard as `spot` says and as late, its chaos seeded by `seed`, 0 to 1.
    pub fn start(&mut self, plan: Plan, spot: &Spot, seed: f32) {
        let open = plan.source == Source::Syrinx;
        self.tract
            .tune((plan.formants, open), plan.muffled, self.rate);
        self.pulses.reset(plan.hz, plan.teeth.1, self.rate);
        self.larynx = Larynx::new(seed, &plan.heft, self.rate);
        self.layers = Layers::default();
        self.ear.place(spot, self.rate);
        (self.plan, self.live, self.hand) = (plan, true, None);
        (self.at, self.level, self.tick) = (-spot.delay, Follow::new(FOLLOW, self.rate), 0);
    }

    /// Returns the pitch factor of the vibrato now.
    fn wobble(&mut self) -> f32 {
        let (depth, hz) = self.plan.vibrato;
        1.0 + depth * sine(self.osc[1].tick(hz / self.rate))
    }

    /// Returns the level of the trill now, 1 for a voice with none.
    fn trill(&mut self) -> f32 {
        match self.plan.trill > 0.0 {
            true => 0.5 + 0.5 * sine(self.osc[2].tick(self.plan.trill / self.rate)),
            false => 1.0,
        }
    }

    /// Returns one sample of the source for `note`, `u` into it, one of the scream over it, and one
    /// of the sub under it.
    fn excite(&mut self, note: &Note, u: f32) -> [f32; 3] {
        let hz = self.plan.hz * note.pitch(u) * self.wobble();
        let (x, high) = match (self.plan.source, note.voiced) {
            (Source::File, _) => (self.scrape(hz), 0.0),
            (Source::Syrinx, true) => (self.whistle(hz, note.rough(u)), 0.0),
            (Source::Larynx, true) => {
                let push = Push {
                    hz,
                    rough: note.rough(u),
                    breath: self.plan.breath,
                    second: self.plan.second,
                };
                self.larynx.tick(&push, &self.plan.heft, u, &mut self.noise)
            }
            _ => (self.noise.tick(), 0.0),
        };
        let deep = match note.voiced && self.plan.heft.sub > 0.0 {
            true => BODY_RMS * self.plan.heft.sub * self.layers.sub(hz, self.rate),
            false => 0.0,
        };
        [x, high, deep]
    }

    /// Renders one sample of the call.
    fn sound(&mut self) -> f32 {
        if !self.live {
            return 0.0;
        }
        let t = self.at;
        self.at += 1.0 / self.rate;
        self.tick = self.tick.wrapping_add(1);
        if t >= self.plan.seconds() {
            self.live = false;
            return 0.0;
        }
        let ([x, high, deep], envelope, onset) = match self.plan.at(t) {
            Some((note, u)) => (self.excite(&note, u), note.envelope(u), Some(note.at)),
            None => ([0.0; 3], 0.0, None),
        };
        let shaped = self.tract.shape(x) + high;
        if let Some(onset) = onset {
            self.level.hear(shaped, onset);
        }
        let level = self.level.gain(BODY_RMS);
        let rough = self.layers.buzz(self.plan.heft.buzz, self.rate);
        let voice = (shaped * level + deep) * envelope * self.trill() * rough * self.plan.gain;
        self.tract.carry(voice)
    }
}
