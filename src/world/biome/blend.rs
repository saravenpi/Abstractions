//! Blends: the tracts that share a place near a soft border, the share each holds, and the look they paint
//! together. A border between two tracts is a gradient of shares and colours, never a line.

use super::look::Look;
use super::tract::{COUNT, Tract};

/// The three tracts of largest share at a place, and the look of every tract there mixed by its weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blend {
    /// The three tracts of largest share, the largest first.
    pub tracts: [Tract; 3],
    /// The share of each of those among the three, from 0 to 1, summing to 1.
    pub shares: [f32; 3],
    /// The colours of all the tracts of the place mixed by their weights: they change as smoothly as the
    /// weights do, also where one tract overtakes another among the three.
    pub look: Look,
}

impl Blend {
    /// Returns a blend of `tract` alone.
    pub fn single(tract: Tract) -> Self {
        Self {
            tracts: [tract; 3],
            shares: [1.0, 0.0, 0.0],
            look: *tract.look(),
        }
    }

    /// Returns the blend of the tracts weighing `weights`, indexed as [`Tract::ALL`]: the three heaviest with
    /// their shares among them, and the look of all mixed by weight. A place with no weight anywhere is
    /// `fallback` alone.
    pub fn of(weights: &[f32; COUNT], fallback: Tract) -> Self {
        let total: f32 = weights.iter().sum();
        if total <= 0.0 {
            return Self::single(fallback);
        }
        let mut top = [(fallback, 0.0f32); 3];
        for (tract, &weight) in Tract::ALL.iter().zip(weights) {
            if let Some(rank) = top.iter().position(|&(_, w)| weight > w) {
                top.copy_within(rank..2, rank + 1);
                top[rank] = (*tract, weight);
            }
        }
        let held: f32 = top.iter().map(|(_, w)| w).sum();
        Self {
            tracts: top.map(|(t, _)| t),
            shares: top.map(|(_, w)| w / held),
            look: mixed(weights, total),
        }
    }

    /// Returns the tract with the largest share.
    pub fn main(&self) -> Tract {
        self.tracts[0]
    }

    /// Returns the share of `tract` among the three of the blend, 0 when it is not one of them.
    pub fn share(&self, tract: Tract) -> f32 {
        let held = self.tracts.iter().zip(self.shares);
        held.filter(|(t, _)| **t == tract).map(|(_, s)| s).sum()
    }

    /// Returns the colour `pick` reads of the mixed look of the place.
    pub fn mix(&self, pick: impl Fn(&Look) -> [f32; 3]) -> [f32; 3] {
        pick(&self.look)
    }
}

/// Returns the looks of every tract mixed by `weights`, which sum to `total`.
fn mixed(weights: &[f32; COUNT], total: f32) -> Look {
    let mut out = [[0.0f32; 3]; 4];
    for (tract, &weight) in Tract::ALL.iter().zip(weights).filter(|(_, w)| **w > 0.0) {
        let l = tract.look();
        for (sum, part) in out.iter_mut().zip([l.ground, l.sand, l.rock, l.tone]) {
            for (s, c) in sum.iter_mut().zip(part) {
                *s += c * weight / total;
            }
        }
    }
    Look {
        ground: out[0],
        sand: out[1],
        rock: out[2],
        tone: out[3],
    }
}
