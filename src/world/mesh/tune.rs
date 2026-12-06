//! Tuning constants of the terrain meshes.

/// Widest cell in metres whose triangles are toned apart, each by a stable factor from 0.97 to 1.03. The
/// factors average 1, so a toned level and an untoned one show the same mean colour. Coarser cells are
/// wider than the grain the tone stands for, and carry the colour alone.
pub const TONE_REACH: f32 = 4.0;

/// Finest cell of the terrain in metres: the grid of a near chunk. No cell is read at a scale under it.
pub const FINE: f32 = 2.0;

/// Widest scale in metres at which the slope of the ground is read: cells this wide or wider are classed by
/// the slope of the land over this distance, as `Globe::glance` reads it, so the far mesh, the ball and the
/// map agree. Narrower cells are classed by the slope of their own facet, read from the heights the mesh
/// already holds, which costs no height sample.
pub const COARSE: f32 = 125.0;

/// Most pixels of height error a coarse node may show: the cell count of a node is chosen so the
/// ground it misses between its vertices stays under this on the screen. Unit: pixels.
pub const PIXEL_ERROR: f32 = 1.0;

/// Rows of the image the pixel error is counted on. Unit: pixels.
pub const ROWS: f32 = 720.0;

/// The vertical field of view of the game camera, its default of 75 degrees. Unit: radians.
pub const FIELD: f32 = 1.309;

/// The nearest a coarse node comes to the eye before the quadtree splits it, the `SPLIT` of
/// `globe::quadtree`. Unit: node widths.
pub const NEAREST: f32 = 2.0;

/// How far a straight cell misses the ground under it, for a cell one metre wide: the error of a cell
/// grows with its width, as the slopes of hills and ranges keep their steepness at every scale up to
/// the planet. At 0.12, about 2 m under a 16 m cell and 120 m under a 1 km one, every coarse level
/// needs 32 cells per side for one pixel. Unit: metres of height per metre of cell width.
pub const ROUGHNESS: f32 = 0.12;

/// Narrowest cell of a coarse node: the 8 m grid of a far detail chunk, which the leaves and the two
/// levels over them share. Unit: metres.
pub const NODE_CELL: f32 = 8.0;

/// Levels over the leaves from which a coarse node reads the ground at the spacing of [`READ_CELLS`]
/// cells per side, not of its own cells: the nodes four levels up read the river valleys, as their 64 m
/// cells did before every coarse node had 32 cells, and the nodes a level up pay for no flow map, each of
/// which would read the flow maps of every atlas cell under it. Unit: quadtree levels.
pub const READ_LEVEL: u8 = 4;

/// Most cells per side a node from [`READ_LEVEL`] levels over the leaves reads the ground at, see
/// `globe::Grain`. Unit: cells.
pub const READ_CELLS: usize = 16;

/// Metres the skirts of a coarse node hang below the deepest gap a coarser neighbour can leave,
/// for the sag of its triangles and the rounding of the heights. Unit: metres.
pub const SKIRT_FLOOR: f32 = 3.0;
