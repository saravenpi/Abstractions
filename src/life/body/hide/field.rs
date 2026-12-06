//! The distance field of a body at rest: its solid parts and the masses of muscle and fat on them,
//! each blended into its parent by a smooth minimum, and the grid it is sampled on. A part blends
//! only with its parent, so two legs that stand close never grow a web between them.

use bevy::math::{Quat, Vec3};

use super::Grain;
use super::blend::{share, smooth};
use super::grid::{Grid, corner};
use super::solid::Solid;
use super::tune::{
    FAR_CELLS, MASS_BLEND, MOST_CORNERS, NEAR_CELLS, PAD, SHORTEST, SMALL, SMALL_CELLS, THINNEST,
};
use crate::life::body::{Body, Locomotion, Mass, Part, PartKind, ShapeKind, frames};

/// The solid parts of a body and the grid that samples them.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The solids, parents first.
    pub solids: Vec<Solid>,
    /// The grid.
    pub grid: Grid,
    /// The parts in the hide, one bit per part index.
    pub parts: u64,
}

/// Returns whether `part` of a body that moves by `moves` is drawn by the hide of grain `grain`: the
/// trunk, the neck, the tail, the limbs, the segments, the bell of a jelly, the lobes of a slime and
/// the core of a crystal; the head and the jaw too from afar, where teeth and lids do not read. Eyes,
/// horns, plates, the prisms of a crystal, antennae, wings, fins and the gland on a head stay rigid
/// pieces.
pub fn drawn(part: &Part, grain: Grain, moves: Locomotion) -> bool {
    let kind = match part.kind {
        PartKind::Torso | PartKind::Pelvis | PartKind::Neck | PartKind::Tail => true,
        PartKind::Thigh | PartKind::Shin | PartKind::Foot => true,
        PartKind::Segment | PartKind::Tentacle | PartKind::Bell => true,
        PartKind::Blob => moves == Locomotion::Ooze,
        PartKind::Crystal => part.parent.is_none(),
        PartKind::Head | PartKind::Jaw => grain == Grain::Far,
        _ => false,
    };
    kind && matches!(
        part.shape,
        ShapeKind::Block | ShapeKind::Ball | ShapeKind::Taper
    )
}

impl Field {
    /// Returns the field of `body` at grain `grain` without the parts of `keep`, one bit per part
    /// index, on cells `coarse` times as wide as the grain asks, or nothing for a body shorter than
    /// [`SHORTEST`] or with no solid part. A near hide of a body shorter than [`SMALL`] is grown on
    /// [`SMALL_CELLS`].
    pub fn of(body: &Body, grain: Grain, keep: u64, coarse: f32) -> Option<Self> {
        let picks: Vec<usize> = (0..body.parts.len().min(64))
            .filter(|&i| keep >> i & 1 == 0 && drawn(&body.parts[i], grain, body.locomotion))
            .collect();
        if body.length < SHORTEST || picks.is_empty() {
            return None;
        }
        let cells = match grain {
            Grain::Near if body.length < SMALL => SMALL_CELLS,
            Grain::Near => NEAR_CELLS,
            Grain::Far => FAR_CELLS,
        };
        let first = coarse.max(1.0) * body.length / cells;
        let rough = place(body, &picks, first);
        let cell = widened(&rough, first);
        let solids = place(body, &picks, cell);
        let parts = picks.iter().fold(0u64, |m, &i| m | 1 << i);
        let grid = fit(&solids, cell);
        Some(Self {
            solids,
            grid,
            parts,
        })
    }

    /// Returns the field sampled at every corner of the grid. A corner far from every solid holds a
    /// small positive value: only the sign and the values next to the surface matter.
    pub fn sample(&self) -> Vec<f32> {
        let grid = &self.grid;
        let mut values = vec![2.0 * grid.cell; grid.dims.iter().product()];
        for solid in &self.solids {
            let parent = solid.parent.map(|p| &self.solids[p]);
            let margin = Vec3::splat(2.0 * solid.blend + 2.0 * grid.cell);
            let (low, high) = solid.bounds();
            let (from, to) = (corner(grid, low - margin), corner(grid, high + margin));
            let span = [0, 1, 2].map(|a| to[a] + 1 - from[a]);
            for n in 0..span.iter().product() {
                let at = [
                    from[0] + n % span[0],
                    from[1] + n / span[0] % span[1],
                    from[2] + n / (span[0] * span[1]),
                ];
                let p = grid.point(at);
                let own = solid.distance(p);
                let d = parent.map_or(own, |s| smooth(own, s.distance(p), solid.blend));
                let slot = &mut values[grid.index(at)];
                *slot = slot.min(d);
            }
        }
        values
    }
}

/// Returns the solids of the parts `picks` of `body` on a grid of cells `cell` metres wide, then the
/// masses on them, each part joined to the solid of its parent part with the blend radius of that
/// joint and each mass to its part with [`MASS_BLEND`].
fn place(body: &Body, picks: &[usize], cell: f32) -> Vec<Solid> {
    let at: Vec<(Vec3, Quat)> = frames(&body.parts);
    let thin = 0.5 * THINNEST * cell;
    let mut solids: Vec<Solid> = picks
        .iter()
        .map(|&i| Solid::grown(body, i, at[i], thin))
        .collect();
    let parts = solids.len();
    masses(body, &at, thin, &mut solids);
    for n in 0..solids.len() {
        let up = match solids[n].mass {
            true => Some(solids[n].part),
            false => body.parts[usize::from(solids[n].part)].parent,
        };
        let parent = up.and_then(|p| solids[..parts].iter().position(|s| s.part == p));
        if let Some(p) = parent {
            let radius = solids[n].radius.min(solids[p].radius);
            solids[n].parent = Some(p);
            let joint = match solids[n].mass {
                true => MASS_BLEND,
                false => share(solids[n].kind, solids[p].kind),
            };
            solids[n].blend = joint * radius;
        }
    }
    solids
}

/// Adds to `solids` the masses of `body` on the parts already among them, placed on the rest frames
/// `at` of the parts. A mass thinner than `thin` metres in radius, the thinnest the grid draws, is
/// left out: swollen to that radius, the feet and the joints of a thin leg were beads on it, and on
/// the coarse grid of a far hide they took it over its budget of triangles.
fn masses(body: &Body, at: &[(Vec3, Quat)], thin: f32, solids: &mut Vec<Solid>) {
    let on = |m: &&Mass| m.radii.min_element() >= thin && solids.iter().any(|s| s.part == m.part);
    let grown: Vec<Solid> = body
        .masses
        .iter()
        .filter(on)
        .map(|m| {
            let part = usize::from(m.part);
            Solid::mass(m, body.parts[part].kind, at[part], thin)
        })
        .collect();
    solids.extend(grown);
}

/// Returns the lowest and highest corners of the box that holds every solid of `solids`.
fn reach(solids: &[Solid]) -> (Vec3, Vec3) {
    solids
        .iter()
        .map(Solid::bounds)
        .fold((Vec3::MAX, Vec3::MIN), |(l, h), (low, high)| {
            (l.min(low), h.max(high))
        })
}

/// Returns the cell `cell` metres wide, widened so the grid around `solids` keeps under
/// [`MOST_CORNERS`] corners.
fn widened(solids: &[Solid], cell: f32) -> f32 {
    let (low, high) = reach(solids);
    let blend = solids.iter().map(|s| s.blend).fold(0.0, f32::max);
    let size = high - low + Vec3::splat(2.0 * (blend + (PAD + 2.0) * cell));
    let wide = (size.x * size.y * size.z / MOST_CORNERS as f32).cbrt();
    cell.max(wide)
}

/// Returns the grid of cells `cell` metres wide around `solids`, with room for every blend and
/// [`PAD`] empty cells on every side.
fn fit(solids: &[Solid], cell: f32) -> Grid {
    let (low, high) = reach(solids);
    let blend = solids.iter().map(|s| s.blend).fold(0.0, f32::max);
    let margin = Vec3::splat(blend + (PAD + 1.0) * cell);
    let origin = low - margin;
    let span = (high + margin - origin) / cell;
    Grid {
        origin,
        cell,
        dims: [
            span.x.ceil() as usize + 1,
            span.y.ceil() as usize + 1,
            span.z.ceil() as usize + 1,
        ],
    }
}
