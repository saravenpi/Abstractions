//! Where one line stands: waiting for enough speech, playing, or closing after its speaker
//! stopped. The audio thread steps it once per sample.

use super::radio::squelch;
use super::tune::{HANG, HISS_CLOSE};

/// Where a line stands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Flow {
    /// Nothing plays: the line gathers speech before it starts.
    #[default]
    Idle,
    /// The speaker speaks: `age` seconds since the line opened, `starved` seconds since its last
    /// sample.
    Open {
        /// Seconds since the line opened.
        age: f32,
        /// Seconds since the last sample.
        starved: f32,
    },
    /// The speaker stopped `age` seconds ago and the squelch closes.
    Closing {
        /// Seconds since the speaker stopped.
        age: f32,
    },
}

impl Flow {
    /// Returns the flow one sample of `dt` seconds later with `waiting` samples in the line, of
    /// which `gather` must wait before it opens, and whether a sample is read now.
    pub fn next(self, waiting: usize, gather: usize, dt: f32) -> (Flow, bool) {
        let opened = Flow::Open {
            age: 0.0,
            starved: 0.0,
        };
        match self {
            Flow::Idle | Flow::Closing { .. } if waiting >= gather.max(1) => (opened, true),
            Flow::Idle => (Flow::Idle, false),
            Flow::Closing { age } if age + dt >= HISS_CLOSE.0 => (Flow::Idle, false),
            Flow::Closing { age } => (Flow::Closing { age: age + dt }, false),
            Flow::Open { age, .. } if waiting > 0 => (
                Flow::Open {
                    age: age + dt,
                    starved: 0.0,
                },
                true,
            ),
            Flow::Open { starved, .. } if starved + dt >= HANG => {
                (Flow::Closing { age: 0.0 }, false)
            }
            Flow::Open { age, starved } => (
                Flow::Open {
                    age: age + dt,
                    starved: starved + dt,
                },
                false,
            ),
        }
    }

    /// Returns the levels of the click and the hiss of the squelch now: as it opens, as it
    /// closes, and nothing while idle.
    pub fn squelch(self) -> (f32, f32) {
        match self {
            Flow::Idle => (0.0, 0.0),
            Flow::Open { age, .. } => squelch(age, false),
            Flow::Closing { age } => squelch(age, true),
        }
    }
}
