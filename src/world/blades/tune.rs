//! Tuning of the blades near the camera.

use crate::settings::GrassDensity;

/// Width in chart metres of one square tile of blades: four cells of the terrain grid.
pub const TILE: f32 = 8.0;

/// Blades per square metre of fully covered ground at rank 1: the densest the grass density setting asks.
/// A rank is a share of this count.
pub const DENSE: f32 = 100.0;

/// Metres at which the share [`Density::far`] of the blades stands: past the radius where every blade the
/// setting asks for stands, the share kept falls with the square of the distance, so the blades on screen do
/// not thin out with the distance. The `REACH` of `blades.wesl`.
pub const REACH: f32 = 6.2;

/// Distance in metres from the camera past which no blade stands: the `END` of `blades.wesl`.
pub const END: f32 = 50.0;

/// Metres before [`END`] over which every blade shrinks to nothing: the `FADE` of `blades.wesl`.
#[cfg(test)]
pub const FADE: f32 = 12.0;

/// Share of its keep, 0 to 1, over which a blade the distance thins out shrinks away instead of vanishing: the
/// `SOFT` of `blades.wesl`.
#[cfg(test)]
pub const SOFT: f32 = 0.3;

/// Height of the farthest blades as a share of the nearest, 0 to 1: the `SHORT` of `blades.wesl`.
#[cfg(test)]
pub const SHORT: f32 = 0.6;

/// Metres from the camera where a blade starts to take the look of the ground under it: its colour, its
/// light and its normal. The `BLEND_FROM` of `blades.wesl`.
#[cfg(test)]
pub const BLEND_FROM: f32 = 8.0;

/// Metres from the camera where a blade has the look of the ground under it, before it shrinks away: the
/// `BLEND_TO` of `blades.wesl`, [`END`] less [`FADE`].
#[cfg(test)]
pub const BLEND_TO: f32 = 38.0;

/// The highest rank, 0 to 1, of the blades of each band of a tile, the farthest band first. A band holds the
/// blades ranked from the top of the band before it, is built where the distance keeps any of them, and is
/// dropped past that, so a tile the camera nears gains bands and never builds again what it holds. The tops
/// 0.3, 0.6 and 1.0 are the caps of the three steps of the grass density setting.
pub const BANDS: [f32; 6] = [0.04, 0.1, 0.2, 0.3, 0.6, 1.0];

/// The lowest rank, 0 to 1, of a blade that bends along its length: the top of the third band, so the blades
/// of the bands built within about 14 m of the camera bend and the ones seen from afar stay one triangle.
pub const FINE: f32 = 0.2;

/// Width in chart metres of one cell of the grid the clumps of blades grow on: one clump a cell. It divides a
/// block of 3,840 m, so a clump is found from its global cell.
pub const CLUMP: f32 = 1.25;

/// Metres the landing pad keeps blade roots off beyond its edge: about one blade length, so none leans over it.
pub const PAD_MARGIN: f64 = 1.0;

/// Metres past its reach a band of a tile keeps its blades before it is dropped, so a camera that paces a
/// border builds nothing.
pub const LINGER: f32 = 4.0;

/// Metres the ground near the camera may rise over the ground under it: taken off the height of the camera
/// before that height counts in its distance to a tile, so a hillside above a low flyer keeps its blades.
pub const RELIEF: f32 = 10.0;

/// Metres before its reach a band nearer than the farthest is built, so its first blades never show late: a
/// band arrives where they stand barely grown.
pub const AHEAD: f32 = 1.0;

/// Most blades landed, and most started, in one frame: three of the densest bands, of 2,560 blades each. A far
/// band holds 256, so the far bands, the most numerous, land ten a frame. A band finished off-thread waits for
/// its turn; a band alone lands whatever it holds.
pub const LANDS: usize = 7_680;

/// Most blades being built at once: eight of the densest bands.
pub const FLIGHTS: usize = 20_480;

/// Threads of the pool the bands are built on, apart from the shared compute pool.
pub const WORKERS: usize = 1;

/// Metres added to the sphere that holds the blades of a tile, so a prop is never dropped for a tile whose
/// blades curve a little past the corners.
pub const SLACK: f32 = 1.0;

/// Metres the box a band is culled by reaches past its roots: up for the blade height, sideways for its lean.
pub const RISE: f32 = 3.0;

/// Metres of bare ground left around a trunk, a stem or a rock.
pub const ROOM: f32 = 0.2;

/// How thick the blades stand for one step of the grass density setting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density {
    /// The highest rank that stands, 0 to 1: the share of [`DENSE`] blades per square metre near the camera.
    pub cap: f32,
    /// The share of the blades that stands [`REACH`] metres away when it is under the cap: how thick the
    /// blades stand far off.
    pub far: f32,
}

impl Density {
    /// Returns the density of the setting `step`: 30, 60 and 100 blades per square metre near the camera, and
    /// fewer far off at Low and more at High.
    pub const fn of(step: GrassDensity) -> Self {
        match step {
            GrassDensity::Low => Self { cap: 0.3, far: 0.6 },
            GrassDensity::Medium => Self { cap: 0.6, far: 1.0 },
            GrassDensity::High => Self {
                cap: 1.0,
                far: 1.25,
            },
        }
    }
}
