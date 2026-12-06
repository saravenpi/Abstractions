//! Walls with openings: a straight run of wall is drawn as the piers between its openings, the
//! parapet under each and the lintel over it, with a pane in those that are windows.

use bevy::prelude::*;

use super::SIZE;
use crate::home::draft::Draft;
use crate::home::paint::Paint;
use crate::home::parts::PANE;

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

    /// Draws the wall in `rgb` around its `gaps`, which are given in order along it and do not overlap.
    pub fn build(&self, draft: &mut Draft, gaps: &[Gap], rgb: Paint) {
        let (mut from, top) = (0.0, SIZE.y);
        for gap in gaps {
            self.solid(draft, (from, gap.span.0), (0.0, top), rgb);
            self.solid(draft, gap.span, (0.0, gap.rise.0), rgb);
            self.solid(draft, gap.span, (gap.rise.1, top), rgb);
            if gap.glass {
                self.pane(draft, gap);
            }
            from = gap.span.1;
        }
        self.solid(draft, (from, self.length), (0.0, top), rgb);
    }
}
