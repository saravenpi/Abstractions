//! The back of a body: which part carries a dorsal feature, how high its back line runs, and the pass
//! that roots what the builders laid on the back once the trunk is known.
//!
//! A builder lays a sail or a row of plates before the body has its lofted trunk, on the plain torso.
//! The loft has withers, a dip and a croup the plain torso has not, so a feature laid level stands in
//! the air over the dip or is lost in the withers. [`settle`] lays each again on the back line: a row
//! on its lowest point, a sail along the line through both ends of its stretch of back, tilted with a
//! sloping back and lowered until no point of its base is over the hide.

use bevy::math::Vec3;

use super::super::frame::frame;
use super::super::make::Make;
use super::super::ridge::is as ridged;
use super::super::ridge::tune::COVER;
use super::super::sail::{is as sailed, stand};
use super::super::{Body, Part, PartKind, ShapeKind};
use super::tune::{SAIL_SPAN, SAMPLES};

/// Returns the part whose top is the top of the back of `body`: the torso, or the hump on it when it
/// stands higher. A shell is of another tissue and carries nothing, so plates rise through it from the
/// torso. Nothing when the root hangs, as the spine of a crawler does, or when a sail already stands
/// on that midline: a back carries one dorsal feature.
pub fn back(body: &Body) -> Option<u8> {
    let parts = &body.parts;
    if parts.first().is_none_or(|p| p.shape.hangs()) {
        return None;
    }
    let on = |i: &usize| {
        let p = &parts[*i];
        let kind = p.kind == PartKind::Torso && p.tissue == 0;
        *i == 0 || (p.parent == Some(0) && p.side == 0 && kind && !p.shape.hangs())
    };
    let top = |i: &usize| {
        let (at, turn) = frame(parts, *i);
        (at + turn * Vec3::Y * 0.5 * parts[*i].size.y).y
    };
    let host = (0..parts.len())
        .filter(on)
        .max_by(|a, b| top(a).total_cmp(&top(b)))?;
    let carried = |p: &&Part| p.parent.is_some_and(|q| q == 0 || usize::from(q) == host);
    let taken = parts.iter().filter(carried).any(sailed);
    (!taken).then_some(host as u8)
}

/// Returns the height of the back line of the torso of `body` at `along`, from -1 at its head end to 1
/// at its tail end, over the half height of the torso from its middle. A lofted trunk is read between
/// its stations, level past the first and the last; a plain ball arches, a box is flat.
pub fn line(body: &Body, along: f32) -> f32 {
    let round = body.parts.first().map(|p| p.shape) == Some(ShapeKind::Ball);
    let plain = match round {
        true => (1.0 - along * along).max(0.0).sqrt(),
        false => 1.0,
    };
    let Some(loft) = body.trunk.as_ref().filter(|l| !l.stations.is_empty()) else {
        return plain;
    };
    let rows = &loft.stations;
    match rows.iter().position(|s| s.along > along) {
        None => rows[rows.len() - 1].top,
        Some(0) => rows[0].top,
        Some(i) => {
            let (a, b) = (rows[i - 1], rows[i]);
            a.top + (b.top - a.top) * (along - a.along) / (b.along - a.along).max(1e-4)
        }
    }
}

/// Returns the sail `part` of the torso of `body` laid along its back line: its base runs from behind
/// the shoulders to the hips on the line through the back at both ends, lowered by how far the back
/// dips under that line between them.
fn fit(body: &Body, part: Part) -> Part {
    let half = 0.5 * body.parts[0].size;
    let at = |a: f32| Vec3::new(0.0, line(body, a) * half.y, a * half.z);
    let (from, to) = (at(SAIL_SPAN.0), at(SAIL_SPAN.1));
    let over = |k: usize| {
        let t = k as f32 / SAMPLES as f32;
        let along = SAIL_SPAN.0 + (SAIL_SPAN.1 - SAIL_SPAN.0) * t;
        from.lerp(to, t).y - at(along).y
    };
    let sag = (1..SAMPLES).map(over).fold(0.0, f32::max);
    let back = (to - from).normalize_or(Vec3::Z);
    Part {
        socket: 0.5 * (from + to) - Vec3::Y * sag,
        rest: stand(Vec3::new(0.0, back.z, -back.y), back),
        size: Vec3::new(part.size.x, part.size.y, from.distance(to)),
        ..part
    }
}

/// Returns the ridge `part` of the torso of `body` on the lowest point of the back line under its row.
fn low(body: &Body, part: Part) -> Part {
    let dip = body.trunk.as_ref().map_or(1.0, |loft| loft.back(COVER));
    Part {
        socket: Vec3::Y * 0.5 * body.parts[0].size.y * dip,
        ..part
    }
}

/// Lays every sail and every row of the ridge on the torso of the body in `m` on its back line, and
/// seats each anew. A body whose root hangs has no back and keeps what it has.
pub fn settle(m: &mut Make) {
    if m.kit.body.parts.first().is_none_or(|p| p.shape.hangs()) {
        return;
    }
    for i in 1..m.kit.body.parts.len() {
        let part = m.kit.body.parts[i];
        let laid = match part.parent == Some(0) {
            true if sailed(&part) => fit(&m.kit.body, part),
            true if ridged(&part) => low(&m.kit.body, part),
            _ => continue,
        };
        let socket = m.kit.socket(Some(0), &laid);
        m.kit.body.parts[i] = Part { socket, ..laid };
    }
}
