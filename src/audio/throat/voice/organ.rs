//! The sources of a voice with no folds: the file of a stridulator and the syrinx of a bird.

use super::super::tune::RETUNE;
use super::Throat;
use crate::audio::dsp::osc::sine;

/// Level of the second harmonic of a syrinx against its note.
const SYRINX_SECOND: f32 = 0.12;

impl Throat {
    /// Returns one sample of the file at `hz`, its teeth and its ring following the pitch.
    pub(super) fn scrape(&mut self, hz: f32) -> f32 {
        if self.tick.is_multiple_of(RETUNE) {
            self.pulses.tune(hz, self.plan.teeth.1, self.rate);
        }
        let teeth = self.plan.teeth.0 * hz / self.plan.hz.max(1.0);
        self.pulses.tick(teeth, self.rate, &mut self.noise)
    }

    /// Returns one sample of the syrinx at `hz`, its screech bent as hard as the note is `rough`.
    pub(super) fn whistle(&mut self, hz: f32, rough: f32) -> f32 {
        let turn = self.osc[0].tick(hz / self.rate);
        let index = self.plan.heft.screech * rough;
        let bend = self.layers.bend(hz, index, self.rate);
        sine((turn + bend).rem_euclid(1.0)) + SYRINX_SECOND * sine((2.0 * turn).fract())
    }
}
