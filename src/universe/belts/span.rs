//! Spans of numbers and the bins of a circle they cover: the arithmetic of a belt query.

use std::f64::consts::TAU;

/// A closed span of numbers, `lo` to `hi`. An angle span may pass `2 pi` or start below 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// Lowest value.
    pub lo: f64,
    /// Highest value.
    pub hi: f64,
}

impl Span {
    /// Returns the span moved by `by`.
    pub fn shift(self, by: f64) -> Self {
        Self {
            lo: self.lo + by,
            hi: self.hi + by,
        }
    }

    /// Returns the span grown by `by` at both ends.
    pub fn widen(self, by: f64) -> Self {
        Self {
            lo: self.lo - by,
            hi: self.hi + by,
        }
    }

    /// Returns every difference of a value of this span less a value of `other`.
    pub fn minus(self, other: Span) -> Self {
        Self {
            lo: self.lo - other.hi,
            hi: self.hi - other.lo,
        }
    }

    /// Returns the values both spans share, or nothing.
    pub fn meet(self, other: Span) -> Option<Self> {
        let met = Self {
            lo: self.lo.max(other.lo),
            hi: self.hi.min(other.hi),
        };
        (met.lo <= met.hi).then_some(met)
    }
}

/// Returns the values `x` from 0 to 1 for which some factor `s` of `scale`, which is not
/// negative, gives a product `s x` inside `target`, or nothing.
fn half(scale: Span, target: Span) -> Option<Span> {
    if target.hi < 0.0 || (scale.hi <= 0.0 && target.lo > 0.0) {
        return None;
    }
    let lo = if target.lo <= 0.0 {
        0.0
    } else {
        target.lo / scale.hi
    };
    let hi = if scale.lo <= 0.0 {
        1.0
    } else {
        (target.hi / scale.lo).min(1.0)
    };
    (lo <= hi).then_some(Span { lo, hi })
}

/// Returns the values `x` from -1 to 1 for which some factor `s` of `scale`, which is not
/// negative, gives a product `s x` inside `target`, or nothing.
///
/// Both halves are solved alone. When both hold values they meet at 0, so the answer is one span.
pub fn band(scale: Span, target: Span) -> Option<Span> {
    let flipped = Span {
        lo: -target.hi,
        hi: -target.lo,
    };
    let up = half(scale, target);
    let down = half(scale, flipped).map(|s| Span {
        lo: -s.hi,
        hi: -s.lo,
    });
    match (up, down) {
        (Some(up), Some(down)) => Some(Span {
            lo: down.lo,
            hi: up.hi,
        }),
        (one, other) => one.or(other),
    }
}

/// Returns the bins of a circle cut into `count` equal bins from angle 0 that the angle span
/// `span` touches. A span of a whole turn or more gives every bin once; a span just under it may
/// give one bin twice.
pub fn bins(span: Span, count: u32) -> impl Iterator<Item = u32> {
    let width = TAU / f64::from(count);
    let total = i64::from(count);
    let first = (span.lo / width).floor() as i64;
    let last = match span.hi - span.lo >= TAU {
        true => first + total - 1,
        false => (span.hi / width).floor() as i64,
    };
    (first..=last).map(move |bin| bin.rem_euclid(total) as u32)
}

/// Returns the angle span of bin `bin` of a circle cut into `count` equal bins from angle 0.
pub fn bin_span(bin: u32, count: u32) -> Span {
    let width = TAU / f64::from(count);
    Span {
        lo: f64::from(bin) * width,
        hi: f64::from(bin + 1) * width,
    }
}
