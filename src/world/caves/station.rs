//! The stations a cave tube is swept through: its spine sampled [`SUB`] times per segment on a
//! Catmull-Rom spline (<https://en.wikipedia.org/wiki/Cubic_Hermite_spline#Catmull%E2%80%93Rom_spline>), so the
//! walls bend and swell smoothly between the nodes of the layout, each with the frame its ring is laid
//! in. And the stations of the dome that rounds off the end of a tube.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::layout::FLOOR;
use super::plan::SpineNode;
use super::tune::EASE;

/// Rings per segment of a spine: about 1.6 m apart on a tunnel whose nodes are about 5 m apart.
pub const SUB: usize = 3;

/// Rings of the dome at the end of a tube, the point at its end not counted.
pub const DOME: usize = 4;

/// One station of a swept tube: the size and centre of its ring and the frame it is laid in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    /// Centre, half-width and half-height of the ring.
    pub node: SpineNode,
    /// The way the tube runs.
    pub along: Vec3,
    /// Level and square to the way the tube runs, to its right.
    pub right: Vec3,
    /// Square to both, up the ring.
    pub up: Vec3,
}

/// Returns the point at `t` in `0..1` between `p[1]` and `p[2]` of a uniform Catmull-Rom spline through
/// `p`, and its derivative.
fn spline(p: [Vec3; 4], t: f32) -> (Vec3, Vec3) {
    let a = p[1] * 2.0;
    let b = p[2] - p[0];
    let c = p[0] * 2.0 - p[1] * 5.0 + p[2] * 4.0 - p[3];
    let d = p[1] * 3.0 - p[0] - p[2] * 3.0 + p[3];
    let at = (a + b * t + c * (t * t) + d * (t * t * t)) * 0.5;
    let slope = (b + c * (2.0 * t) + d * (3.0 * t * t)) * 0.5;
    (at, slope)
}

/// Returns the station at `t` along segment `k` of `spine`, its ends held by repeating the end nodes.
fn segment(spine: &[SpineNode], k: usize, t: f32) -> Station {
    let last = spine.len() - 1;
    let pick = |i: isize| spine[i.clamp(0, last as isize) as usize];
    let four = [-1, 0, 1, 2].map(|d| pick(k as isize + d));
    let (pos, slope) = spline(four.map(|n| n.pos), t);
    let (size, _) = spline(four.map(|n| Vec3::new(n.rx, n.ry, 0.0)), t);
    let (low, high) = (four[1].rx.min(four[2].rx), four[1].ry.min(four[2].ry));
    let along = slope.normalize_or(Vec3::Z);
    let right = along.cross(Vec3::Y).normalize_or(Vec3::X);
    Station {
        node: SpineNode {
            pos,
            rx: size.x.max(low * 0.8),
            ry: size.y.max(high * 0.8),
        },
        along,
        right,
        up: right.cross(along).normalize_or(Vec3::Y),
    }
}

/// Blurs the half-sizes of the inner `stations` [`EASE`] times, each taking half its own and a quarter of
/// each neighbour's, so a room swelling over a few nodes, or a chamber narrower than the room before it,
/// rounds off over several rings and never creases the wall at one. The first and last stations keep
/// theirs, so the mouth and the dome still meet them.
fn ease(stations: &mut [Station]) {
    for _ in 0..EASE {
        let sizes: Vec<Vec2> = stations
            .iter()
            .map(|st| Vec2::new(st.node.rx, st.node.ry))
            .collect();
        for (st, w) in stations.iter_mut().skip(1).zip(sizes.windows(3)) {
            let size = w[0] * 0.25 + w[1] * 0.5 + w[2] * 0.25;
            (st.node.rx, st.node.ry) = (size.x, size.y);
        }
    }
}

/// Returns the stations of a tube swept along `spine`: [`SUB`] per segment and one at its last node, their
/// half-sizes eased along the tube.
pub fn stations(spine: &[SpineNode]) -> Vec<Station> {
    let segments = spine.len().saturating_sub(1);
    let mut out = Vec::with_capacity(segments * SUB + 1);
    for k in 0..segments {
        out.extend((0..SUB).map(|j| segment(spine, k, j as f32 / SUB as f32)));
    }
    if segments > 0 {
        out.push(segment(spine, segments - 1, 1.0));
    }
    ease(&mut out);
    out
}

/// Returns the stations of the dome that closes a tube ending at `last`, and the point it closes
/// on. The dome reaches one half-width past the end: seen from above its wall is a half circle, seen
/// from the side its roof comes down to the floor in a quarter circle, and its floor stays level.
pub fn dome(last: &Station) -> (Vec<Station>, Vec3) {
    let node = last.node;
    let ring = |phi: f32| {
        let pos = node.pos + last.along * (node.rx * phi.sin())
            - last.up * (FLOOR * node.ry * (1.0 - phi.cos()));
        Station {
            node: SpineNode {
                pos,
                rx: node.rx * phi.cos(),
                ry: node.ry * phi.cos(),
            },
            ..*last
        }
    };
    let rings = (1..DOME).map(|j| ring(FRAC_PI_2 * j as f32 / DOME as f32));
    (rings.collect(), ring(FRAC_PI_2).node.pos)
}
