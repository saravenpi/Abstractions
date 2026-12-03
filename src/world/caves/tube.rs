//! Sweeping rings along a spine into one tube of shared vertices: neighbouring rings are joined quad
//! by quad, each vertex shared by the six triangles around it, so the wall is smooth along and around
//! the tube with no seam. A tube ends in a rounded dome, never a flat cap or a pinch.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::buf::ShellBuf;
use super::mesh::rock_color;
use super::plan::SpineNode;
use super::ring::{Grain, RING_SIDES, ring};
use super::station::{Station, dome, stations};

/// The vertex indices of one ring in the shell buffer.
pub type Loop = [u32; RING_SIDES];

/// One swept tube: the vertices of each of its rings and the stations they were laid at.
pub struct Tube {
    /// The rings, from the start of the spine to its end, before the dome.
    pub rings: Vec<Loop>,
    /// The station of each ring.
    pub stations: Vec<Station>,
}

/// Lays the ring of `station` in `buf`, coloured as the rock of the cave of `grain` and `seed`.
fn lay(buf: &mut ShellBuf, station: &Station, (grain, seed): (&Grain, u64)) -> Loop {
    let points = ring(station, grain);
    std::array::from_fn(|s| {
        let rise = (TAU * s as f32 / RING_SIDES as f32).sin();
        buf.vertex(points[s], rock_color(grain.kind, points[s], seed, rise))
    })
}

/// Lays the rings of a tube along `spine` in `buf`, without joining them.
pub fn sweep(buf: &mut ShellBuf, spine: &[SpineNode], cave: (&Grain, u64)) -> Tube {
    let stations = stations(spine);
    let rings = stations.iter().map(|st| lay(buf, st, cave)).collect();
    Tube { rings, stations }
}

/// Joins quad `[p, q, r, w]`, `p` and `q` on one ring and `r` and `w` across from them on the next,
/// with two triangles facing `inside`, or without one the side their winding gives: the inside, for
/// rings that both turn from the right wall over the roof, with the second further in.
pub fn quad(buf: &mut ShellBuf, [p, q, r, w]: [u32; 4], inside: Option<Vec3>) {
    let centre = (buf.position(p) + buf.position(q) + buf.position(r) + buf.position(w)) * 0.25;
    for tri in [[p, q, w], [p, w, r]] {
        let [a, b, c] = tri.map(|i| buf.position(i));
        let hint = inside.map_or((b - a).cross(c - a), |inside| inside - centre);
        buf.tri(tri, hint);
    }
}

/// Joins rings `a` and `b` of a tube side by side, facing `inside`, leaving out the quads `open` names
/// by their side.
fn band(buf: &mut ShellBuf, (a, b): (&Loop, &Loop), inside: Vec3, open: &dyn Fn(usize) -> bool) {
    for s in (0..RING_SIDES).filter(|s| !open(*s)) {
        let t = (s + 1) % RING_SIDES;
        quad(buf, [a[s], a[t], b[s], b[t]], Some(inside));
    }
}

/// Joins the rings of `tube` with quads facing its axis, leaving out the quads `open` names by the
/// ring they start at and their side: the openings of its side passages.
pub fn skin(buf: &mut ShellBuf, tube: &Tube, open: &dyn Fn(usize, usize) -> bool) {
    for (i, pair) in tube.rings.windows(2).enumerate() {
        let inside = (tube.stations[i].node.pos + tube.stations[i + 1].node.pos) * 0.5;
        band(buf, (&pair[0], &pair[1]), inside, &|s| open(i, s));
    }
}

/// Closes the end of `tube` with a dome of rings shrinking to one point, coloured as the rock of the
/// cave of `grain` and `seed`.
pub fn close(buf: &mut ShellBuf, tube: &Tube, cave: (&Grain, u64)) {
    let (Some(last), Some(&end)) = (tube.stations.last(), tube.rings.last()) else {
        return;
    };
    let (stations, point) = dome(last);
    let mut prev = end;
    for station in &stations {
        let next = lay(buf, station, cave);
        band(buf, (&prev, &next), station.node.pos, &|_| false);
        prev = next;
    }
    let tip = buf.vertex(point, rock_color(cave.0.kind, point, cave.1, 0.0));
    for s in 0..RING_SIDES {
        let tri = [prev[s], prev[(s + 1) % RING_SIDES], tip];
        let centre = tri.map(|i| buf.position(i)).into_iter().sum::<Vec3>() / 3.0;
        buf.tri(tri, last.node.pos - centre);
    }
}

/// Returns the way out of the rock at side `s` of `ring`, square to the rock there: the way to
/// `centre` without its part along the ring, so a node grown on a flattened floor stands flush on it.
pub(super) fn inward(buf: &ShellBuf, ring: &[u32; RING_SIDES], s: usize, centre: Vec3) -> Vec3 {
    let p = buf.position(ring[s]);
    let next = buf.position(ring[(s + 1) % RING_SIDES]);
    let prev = buf.position(ring[(s + RING_SIDES - 1) % RING_SIDES]);
    let along = (next - prev).normalize_or_zero();
    let to = centre - p;
    (to - along * to.dot(along)).normalize_or(to.normalize_or(Vec3::Y))
}
