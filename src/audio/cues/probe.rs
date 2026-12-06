//! What the tests read of the pool of one-shot voices.

use super::Pool;
use crate::audio::throat::Throats;

impl Pool {
    /// Returns how many blip voices are free.
    pub fn free(&self) -> usize {
        self.voices.iter().filter(|voice| voice.idle()).count()
    }

    /// Returns true while any blip or animal is sounding or waiting to.
    pub fn busy(&self) -> bool {
        let blips = self.voices.iter().any(|voice| !voice.idle());
        blips || self.throats.busy() || self.strikes.busy()
    }

    /// Returns the voices of the animals.
    pub fn throats(&self) -> &Throats {
        &self.throats
    }
}
