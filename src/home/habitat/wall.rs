//! Walls with openings: a straight run of wall is drawn as the piers between its openings, the
//! parapet under each and the lintel over it, with a pane in those that are windows.

use bevy::prelude::*;

use super::SIZE;
use crate::home::draft::Draft;
use crate::home::paint::{Paint, TRIM};
use crate::home::parts::PANE;

/// Width of the bars of the frame of a window and how far they stand out of the outer face of the wall,
/// and how far its sill stands out and how thick it is, in metres.
const FRAME: (f32, f32, f32, f32) = (0.06, 0.04, 0.08, 0.05);

/// A straight wall from the floor to the ceiling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    /// The low corner the wall starts at, on the floor.
    pub start: Vec3,
    /// Unit direction the wall runs in: `Vec3::X` or `Vec3::Z`.
    pub along: Vec3,
    /// Length of the wall in metres.
    pub length: f32,
    /// Thickness of the wall in metres, toward the high side of the other level axis.
    pub thick: f32,
}

/// An opening in a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    /// Where the opening starts and ends along the wall, in metres from its start.
    pub span: (f32, f32),
    /// Height of the sill and of the head of the opening above the floor, in metres.
    pub rise: (f32, f32),
    /// Whether a pane closes the opening: a window. A doorway has none.
    pub glass: bool,
}

impl Run {
    /// Returns the thickness of the wall as a vector across it.
    fn across(&self) -> Vec3 {
        Vec3::new(self.along.z, 0.0, self.along.x) * self.thick
    }

    /// Returns the two corners of the piece of the wall over `span` along it and `rise` above the floor.
    fn piece(&self, span: (f32, f32), rise: (f32, f32)) -> (Vec3, Vec3) {
        let lo = self.start + self.along * span.0 + Vec3::Y * rise.0;
        let hi = self.start + self.along * span.1 + Vec3::Y * rise.1 + self.across();
        (lo, hi)
    }

    /// Draws the piece of the wall over `span` and `rise` in `rgb`, when it has a size.
    fn solid(&self, draft: &mut Draft, span: (f32, f32), rise: (f32, f32), rgb: Paint) {
        if span.1 - span.0 > 1e-3 && rise.1 - rise.0 > 1e-3 {
            let (lo, hi) = self.piece(span, rise);
            draft.draw(|soup| soup.slab(lo, hi, rgb));
        }
    }

    /// Draws the pane of the window `gap`, in the middle of the thickness of the wall.
    fn pane(&self, draft: &mut Draft, gap: &Gap) {
        let inset = (self.thick - PANE) * 0.5 / self.thick;
        let thin = Run {
            start: self.start + self.across() * inset,
            thick: PANE,
            ..*self
        };
        let (lo, hi) = thin.piece(gap.span, gap.rise);
        draft.glaze(lo, hi);
    }

    /// Draws the frame of the window `gap` on the outer face of the wall, the one away from the middle of
    /// the habitat: four bars around the opening and a sill under it.
    fn frame(&self, draft: &mut Draft, gap: &Gap) {
        let unit = self.across() / self.thick;
        let outward = (self.start + self.across() * 0.5).dot(unit) > 0.0;
        let face = |proud: f32| Run {
            start: match outward {
                true => self.start + self.across(),
                false => self.start - unit * proud,
            },
            thick: proud,
            ..*self
        };
        let (w, (s, r)) = (FRAME.0, (gap.span, gap.rise));
        let bars = [
            ((s.0 - w, s.0), (r.0 - w, r.1 + w)),
            ((s.1, s.1 + w), (r.0 - w, r.1 + w)),
            ((s.0, s.1), (r.0 - w, r.0)),
            ((s.0, s.1), (r.1, r.1 + w)),
        ];
        let (skin, sill) = (face(FRAME.1), face(FRAME.2));
        draft.draw(|soup| {
            for (span, rise) in bars {
                let (lo, hi) = skin.piece(span, rise);
                soup.slab(lo, hi, TRIM);
            }
            let (lo, hi) = sill.piece((s.0 - w, s.1 + w), (r.0 - w - FRAME.3, r.0 - w));
            soup.slab(lo, hi, TRIM);
        });
    }

    /// Draws the wall in `rgb` around its `gaps`, which are given in order along it and do not overlap.
    pub fn build(&self, draft: &mut Draft, gaps: &[Gap], rgb: Paint) {
        let (mut from, top) = (0.0, SIZE.y);
        for gap in gaps {
            self.solid(draft, (from, gap.span.0), (0.0, top), rgb);
            self.solid(draft, gap.span, (0.0, gap.rise.0), rgb);
            self.solid(draft, gap.span, (gap.rise.1, top), rgb);
            if gap.glass {
                self.pane(draft, gap);
                self.frame(draft, gap);
            }
            from = gap.span.1;
        }
        self.solid(draft, (from, self.length), (0.0, top), rgb);
    }
}
