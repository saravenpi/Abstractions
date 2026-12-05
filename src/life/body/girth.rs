//! The outline of a trunk at one place along it, read while a body is built: how wide the trunk is at
//! a height, where its back line and its belly line run. Hips are set on it and the shoulder and
//! haunch masses are laid against it, so both follow the lofted trunk the hide draws.
//!
//! The stations of a loft are joined by straight lines here. The hide joins them by curves that stay
//! between the same stations (`hide::loft`), so the two differ by a few hundredths of the half extent
//! at most; whatever reads this keeps that much room.

use super::{Loft, Part, ShapeKind, Station};

/// One cross section of a trunk, in shares of the half extents of its plain torso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Girth {
    /// Half width at its widest line over the half width of the torso.
    pub wide: f32,
    /// Height of the back line over the half height of the torso, from its middle.
    pub top: f32,
    /// Height of the belly line over the half height of the torso, from its middle.
    pub bottom: f32,
    /// Where it is widest, from 0 on the belly line to 1 on the back line.
    pub widest: f32,
}

impl Girth {
    /// Returns the round section of an ellipsoid or a box, `scale` of the half extents.
    fn round(scale: f32) -> Self {
        Self {
            wide: scale,
            top: scale,
            bottom: -scale,
            widest: 0.5,
        }
    }

    /// Returns the section of station `s`, shrunk about its widest line as its end cap is `past` of
    /// the way from the station to the end of the torso.
    fn capped(s: &Station, past: f32) -> Self {
        let scale = (1.0 - past.clamp(0.0, 1.0).powi(2)).sqrt();
        let line = s.bottom + (s.top - s.bottom) * s.girth;
        Self {
            wide: s.wide * scale,
            top: line + (s.top - line) * scale,
            bottom: line + (s.bottom - line) * scale,
            widest: s.girth,
        }
    }

    /// Returns the half width of the section at height `y` over the half height of the torso, over
    /// the half width of the torso: 0 over the back line and under the belly line.
    pub fn width(&self, y: f32) -> f32 {
        let line = self.bottom + (self.top - self.bottom) * self.widest;
        let tall = if y < line {
            line - self.bottom
        } else {
            self.top - line
        };
        let off = (y - line) / tall.max(1e-4);
        self.wide * (1.0 - off * off).max(0.0).sqrt()
    }
}

/// Returns the section of `loft` at `along`, from -1 at the head end of the torso to 1 at its tail
/// end, or nothing for a loft without stations.
fn lofted(loft: &Loft, along: f32) -> Option<Girth> {
    let (first, last) = (loft.stations.first()?, loft.stations.last()?);
    if along <= first.along {
        let cap = (1.0 + first.along).max(1e-4);
        return Some(Girth::capped(first, (first.along - along) / cap));
    }
    if along >= last.along {
        let cap = (1.0 - last.along).max(1e-4);
        return Some(Girth::capped(last, (along - last.along) / cap));
    }
    let pair = loft.stations.windows(2).find(|w| along <= w[1].along)?;
    let (a, b) = (pair[0], pair[1]);
    let t = (along - a.along) / (b.along - a.along).max(1e-4);
    let mix = |from: f32, to: f32| from + (to - from) * t;
    Some(Girth {
        wide: mix(a.wide, b.wide),
        top: mix(a.top, b.top),
        bottom: mix(a.bottom, b.bottom),
        widest: mix(a.girth, b.girth),
    })
}

/// Returns the section of the trunk drawn over `torso` at `along`, from -1 at its head end to 1 at its
/// tail end: of its `loft` when it has one, of its plain ball or box otherwise.
pub fn girth(torso: &Part, loft: Option<&Loft>, along: f32) -> Girth {
    match (loft.and_then(|l| lofted(l, along)), torso.shape) {
        (Some(section), _) => section,
        (None, ShapeKind::Block) => Girth::round(1.0),
        (None, _) => Girth::round((1.0 - along * along).max(0.0).sqrt()),
    }
}
