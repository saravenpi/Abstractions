//! How the blades thin out and shrink away with the distance from the camera, as `blades.wesl` draws them,
//! and which bands of a tile the distance wants.
//!
//! Every blade carries a rank from 0 to 1. At a distance the share [`kept`] of the blades stands: those ranked
//! under it. A blade whose rank nears that share shrinks to nothing before it goes, and every blade shrinks to
//! nothing before [`END`], so nothing on the ground ever pops in or out: the field thins blade by blade, an
//! ordered dither over the blades, with no transparency.

use std::ops::Range;

use super::tune::{BANDS, Density, END, REACH};
#[cfg(test)]
use super::tune::{BLEND_FROM, BLEND_TO, FADE, SHORT, SOFT};

/// Every rank: the blades of every band at once.
#[cfg(test)]
pub const ALL: Range<f32> = 0.0..1.0;

/// Returns the smooth step from 0 at `low` to 1 at `high` of `x`, as the shader's `smoothstep`.
#[cfg(test)]
pub fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the share of the blades, 0 to 1, that stands `distance` metres from the camera on fully covered
/// ground at `density`: its cap near the camera, then falling with the square of the distance.
#[cfg(test)]
pub fn kept(distance: f32, density: Density) -> f32 {
    let r = REACH / distance.max(0.01);
    density.cap.min(density.far * r * r)
}

/// Returns the height of the blade of `rank` that stands `distance` metres from the camera on ground covered
/// `thick` at `density`, as a share of its full height: 0 where it does not stand, shrinking as the distance
/// thins it out, as it nears [`END`] and towards the [`SHORT`] far blades.
#[cfg(test)]
pub fn grown(rank: f32, distance: f32, thick: f32, density: Density) -> f32 {
    let keep = kept(distance, density) * thick;
    if rank >= keep {
        return 0.0;
    }
    let thin = ((1.0 - rank / keep) / SOFT).clamp(0.0, 1.0);
    let end = 1.0 - smooth(END - FADE, END, distance);
    thin * end * (1.0 + (SHORT - 1.0) * smooth(BLEND_FROM, END, distance))
}

/// Returns how far, 0 to 1, a blade `distance` metres from the camera has taken the look of the ground under
/// it, as `far` in `blades.wesl`: 0 near, 1 from [`BLEND_TO`] on.
#[cfg(test)]
pub fn merged(distance: f32) -> f32 {
    smooth(BLEND_FROM, BLEND_TO, distance)
}

/// Returns the share of the carpet colour a blade shows at its height `t`, 0 at the root and 1 at the tip,
/// `distance` metres from the camera, with its `seed`: darker roots and brighter tips near, tinted by its
/// clump through the seed, and the carpet colour itself once it has merged into the ground. The `tone`
/// times the `clump` of `blades.wesl`.
#[cfg(test)]
pub fn shade(t: f32, distance: f32, seed: f32) -> f32 {
    let far = merged(distance);
    let tone = 0.55 + 0.45 * t;
    let clump = 0.9 + 0.2 * seed;
    (tone + (1.0 - tone) * far) * (clump + (1.0 - clump) * far)
}

/// Returns the ranks of the blades of `band`: from the top of the band before it to its own top.
pub fn ranks(band: usize) -> Range<f32> {
    let low = band.checked_sub(1).map_or(0.0, |below| BANDS[below]);
    low..BANDS[band]
}

/// Returns the distance in metres from the camera within which `band` holds a blade that stands at `density`:
/// where the share kept passes the lowest rank of the band, [`END`] for the farthest band, and none for a band
/// over the cap of the density.
pub fn reach(band: usize, density: Density) -> Option<f32> {
    let low = ranks(band).start;
    match low {
        _ if low >= density.cap => None,
        _ if low <= 0.0 => Some(END),
        _ => Some((REACH * (density.far / low).sqrt()).min(END)),
    }
}
