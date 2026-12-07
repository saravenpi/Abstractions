//! The lattice of orbital cells of one size class of a swarm: bins of semi-major axis,
//! eccentricity, inclination, and of three angles at time 0.
//!
//! Every rock lies in exactly one cell, so a rock is found from its cell and never from a list.
//! The angle bins are the longitude of the periapsis, of the ascending node and the mean
//! longitude. A cell of low eccentricity has fewer periapsis bins, since the periapsis hardly
//! moves a rock on a near circle, and a cell of low inclination fewer node bins: each cell spreads
//! its rocks over about the same space.

use std::f64::consts::TAU;

use super::span::Span;
use super::tune::{OCCUPANCY, STEPS};

/// Most bins of one angle: they fit 10 bits of a rock's key.
const MOST_BINS: u32 = 1023;

/// Where a swarm's rocks lie: its span of semi-major axis in metres, and its largest
/// eccentricity and inclination in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outline {
    /// Smallest semi-major axis in metres.
    pub inner: f64,
    /// Largest semi-major axis in metres.
    pub outer: f64,
    /// Largest eccentricity and inclination in radians.
    pub most: (f64, f64),
}

/// The orbital cells of one size class of a swarm.
#[derive(Debug, Clone, PartialEq)]
pub struct Lattice {
    /// Smallest diameter of the class in metres.
    pub low: f64,
    /// Largest diameter of the class in metres.
    pub high: f64,
    /// Rocks of the class in the swarm, on average.
    pub rocks: f64,
    /// Step of the lattice in radians: the share of an orbit radius a cell spans.
    pub step: f64,
    /// Smallest semi-major axis in metres.
    pub inner: f64,
    /// Ratio of the semi-major axes of a ring's outer and inner edges.
    pub ratio: f64,
    /// Number of rings of semi-major axis.
    pub rings: u32,
    /// Number of eccentricity bins and the width of each.
    pub eccs: (u32, f64),
    /// Number of inclination bins and the width of each in radians.
    pub tilts: (u32, f64),
    /// Number of mean longitude bins.
    pub turns: u32,
}

impl Lattice {
    /// Returns the lattice of the class of diameters `class` in metres, with `rocks` rocks on
    /// average, over the swarm `outline`: the coarsest step that holds [`OCCUPANCY`] rocks or
    /// fewer per cell, and no finer than [`STEPS`] allows.
    pub fn new(outline: Outline, class: Span, rocks: f64) -> Self {
        let mut step = STEPS.1;
        loop {
            let lattice = Self::at(outline, class, rocks, step);
            if rocks / lattice.cells() <= OCCUPANCY || 0.9 * step < STEPS.0 {
                return lattice;
            }
            step *= 0.9;
        }
    }

    /// Returns the lattice of step `step` in radians.
    fn at(outline: Outline, class: Span, rocks: f64, step: f64) -> Self {
        let wide = (outline.outer / outline.inner).ln();
        let rings = (wide / step.ln_1p()).ceil().max(1.0) as u32;
        let count = |most: f64| (most / step).ceil().max(1.0);
        let (eccs, tilts) = (count(outline.most.0), count(outline.most.1));
        Self {
            low: class.lo,
            high: class.hi,
            rocks,
            step,
            inner: outline.inner,
            ratio: (wide / f64::from(rings)).exp(),
            rings,
            eccs: (eccs as u32, outline.most.0 / eccs),
            tilts: (tilts as u32, outline.most.1 / tilts),
            turns: (TAU / step).ceil() as u32,
        }
    }

    /// Returns the number of cells.
    fn cells(&self) -> f64 {
        let peri: u32 = (0..self.eccs.0).map(|e| self.perihelia(e)).sum();
        let node: u32 = (0..self.tilts.0).map(|i| self.nodes(i)).sum();
        f64::from(self.rings) * f64::from(peri) * f64::from(node) * f64::from(self.turns)
    }

    /// Returns the number of periapsis bins of eccentricity bin `ecc`: `4 pi e / step`, since the
    /// periapsis moves a rock of eccentricity `e` about twice `e` times the orbit radius.
    pub fn perihelia(&self, ecc: u32) -> u32 {
        let top = self.ecc(ecc).hi;
        ((2.0 * TAU * top / self.step).ceil() as u32).clamp(1, MOST_BINS)
    }

    /// Returns the number of node bins of inclination bin `tilt`: `2 pi i / step`.
    pub fn nodes(&self, tilt: u32) -> u32 {
        let top = self.tilt(tilt).hi;
        ((TAU * top / self.step).ceil() as u32).clamp(1, MOST_BINS)
    }

    /// Returns the span of semi-major axis in metres of ring `ring`.
    pub fn ring(&self, ring: u32) -> Span {
        let lo = self.inner * self.ratio.powi(ring as i32);
        Span {
            lo,
            hi: lo * self.ratio,
        }
    }

    /// Returns the span of eccentricity of bin `ecc`.
    pub fn ecc(&self, ecc: u32) -> Span {
        let width = self.eccs.1;
        Span {
            lo: f64::from(ecc) * width,
            hi: f64::from(ecc + 1) * width,
        }
    }

    /// Returns the span of inclination in radians of bin `tilt`.
    pub fn tilt(&self, tilt: u32) -> Span {
        let width = self.tilts.1;
        Span {
            lo: f64::from(tilt) * width,
            hi: f64::from(tilt + 1) * width,
        }
    }
}
