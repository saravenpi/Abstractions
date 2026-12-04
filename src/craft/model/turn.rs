//! How a profile is turned on the lathe: round, softened or in flat facets.

/// How a profile is turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    /// The number of sides round the axis.
    pub sides: u8,
    /// True for a round surface, false for flat facets round the axis.
    pub round: bool,
    /// True to blend the bands along the axis into one curve, false to keep each step crisp.
    pub soft: bool,
}

impl Turn {
    /// Returns a round turn of `sides` whose steps along the axis stay crisp: machined parts.
    pub const fn round(sides: u8) -> Self {
        Self {
            sides,
            round: true,
            soft: false,
        }
    }

    /// Returns a round turn of `sides` blended along the axis: knobs, drops, worn wood.
    pub const fn soft(sides: u8) -> Self {
        Self {
            sides,
            round: true,
            soft: true,
        }
    }

    /// Returns a turn of `sides` flat facets: crystals, octagon barrels, square bars.
    pub const fn facet(sides: u8) -> Self {
        Self {
            sides,
            round: false,
            soft: false,
        }
    }
}
