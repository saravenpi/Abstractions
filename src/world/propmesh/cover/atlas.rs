//! The layout of the plant atlas, the one square picture every near plant is drawn from. Its upper half holds
//! the barks, each a band that runs the whole width: along the trunk across the picture, where it repeats, and
//! once round the trunk down the band. Its lower half holds the leaves, eight square tiles in two rows.

/// Texels along one side of the atlas at its finest level.
pub const SIDE: usize = 1024;

/// Share of the height of the atlas one band of bark takes.
const BAND: f32 = 0.125;

/// Share of the width and of the height of the atlas one leaf tile takes.
const TILE: f32 = 0.25;

/// Leaf tiles in one row.
pub const ACROSS: usize = 4;

/// Texels kept clear inside the edge of a leaf tile, so a smaller level never reads its neighbour.
const MARGIN: f32 = 2.0;

/// The barks, in the order of their bands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bark {
    /// Deep ridges that run up the trunk: oaks and old broadleaves.
    Furrowed,
    /// Flat plates between cracks: pines.
    Plated,
    /// Smooth skin with short marks round the trunk: birches, cherries and succulents.
    Smooth,
    /// Ledges round the trunk, one per fallen leaf, over fibres: palms and canes.
    Ringed,
}

impl Bark {
    /// Every bark, in the order of the bands.
    pub const ALL: [Self; 4] = [Self::Furrowed, Self::Plated, Self::Smooth, Self::Ringed];
}

/// The leaf tiles, in the order they lie in the atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaf {
    /// A twig with seven pointed leaves, each with a midrib.
    Spray,
    /// A twig with needles down both sides.
    Needles,
    /// A frond: a midrib with leaflets down both sides.
    Frond,
    /// One long strap that ends in a point.
    Blade,
    /// One petal, narrow at its foot.
    Petal,
    /// One broad leaf with a midrib and side veins.
    Broad,
    /// A twig with four lobed leaves.
    Lobed,
    /// A plain opaque square, for stones, fruit and the hearts of flowers.
    Plain,
}

impl Leaf {
    /// Every leaf tile, in atlas order.
    pub const ALL: [Self; 8] = [
        Self::Spray,
        Self::Needles,
        Self::Frond,
        Self::Blade,
        Self::Petal,
        Self::Broad,
        Self::Lobed,
        Self::Plain,
    ];

    /// Returns the width of a card of this tile against its length.
    pub fn aspect(self) -> f32 {
        match self {
            Self::Spray | Self::Needles => 0.8,
            Self::Frond => 0.45,
            Self::Blade => 0.14,
            Self::Petal => 0.7,
            Self::Broad => 0.6,
            Self::Lobed | Self::Plain => 0.9,
        }
    }
}

/// What one spot of the atlas shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    /// A bark, at a share of its repeat along the trunk and a share of the way round it.
    Bark(Bark, f32, f32),
    /// A leaf tile, at a share of its length and a share of its width.
    Leaf(Leaf, f32, f32),
}

/// Returns what the atlas shows at `u`, `v`, each from 0 to 1.
pub fn spot(u: f32, v: f32) -> Spot {
    if v < 0.5 {
        let band = ((v / BAND) as usize).min(Bark::ALL.len() - 1);
        return Spot::Bark(Bark::ALL[band], u, v / BAND - band as f32);
    }
    let column = ((u / TILE) as usize).min(ACROSS - 1);
    let row = (((v - 0.5) / TILE) as usize).min(1);
    let leaf = Leaf::ALL[row * ACROSS + column];
    Spot::Leaf(
        leaf,
        u / TILE - column as f32,
        (v - 0.5) / TILE - row as f32,
    )
}

/// Returns the `v` coordinate of `bark` at the share `turn` of the way round a trunk, from 0 to 1. The first
/// and the last column read the middles of the first and the last row of the band, which show the same bark.
pub fn bark_v(bark: Bark, turn: f32) -> f32 {
    let rows = SIDE as f32 * BAND;
    (bark as usize as f32 + (0.5 + turn.clamp(0.0, 1.0) * (rows - 1.0)) / rows) * BAND
}

/// Returns the corners of the tile of `leaf` in the atlas: `u` and `v` at its foot, then at its tip.
pub fn tile(leaf: Leaf) -> [f32; 4] {
    let (column, row) = (leaf as usize % ACROSS, leaf as usize / ACROSS);
    let (u, v) = (column as f32 * TILE, 0.5 + row as f32 * TILE);
    let edge = MARGIN / SIDE as f32;
    [u + edge, v + edge, u + TILE - edge, v + TILE - edge]
}

/// Returns the middle of the tile of `leaf` in the atlas.
pub fn centre(leaf: Leaf) -> [f32; 2] {
    let [u0, v0, u1, v1] = tile(leaf);
    [0.5 * (u0 + u1), 0.5 * (v0 + v1)]
}
