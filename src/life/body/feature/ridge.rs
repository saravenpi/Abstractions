//! Growing a dorsal ridge: a row of spines, or of plates on an armoured build, along the midline of the
//! back, over the torso and on along the first links of the neck and the tail. Each carrying part gets
//! one ridge part that draws its whole row, so a ridge of up to [`MOST`] blades costs at most one part
//! for the back and [`LINKS`] for each of the neck and the tail.
//!
//! The row is graded as a real one is: tallest over the shoulders for spines and over the hips for
//! plates, falling towards the head and the tip of the tail, across every joint.
//!
//! Armour is the same row: an armoured build carries a row of small graded plates over its torso
//! ([`plates`]), where it once carried a pair of slabs. A ridge that grows on such a body draws that
//! row taller and carries it on along the neck and the tail.

use bevy::math::Vec3;

use super::super::frame::frame;
use super::super::make::Make;
use super::super::piece::piece;
use super::super::ridge::tune::{
    COVER, COVER_LINK, FALL, HIPS, JOIN, LEAST, LINKS, MOST, PITCH, PLATE, PLATE_THIN, ROW,
    SHOULDERS, SPINE, SPINE_THICK,
};
use super::super::ridge::{count, is};
use super::super::sail::stand;
use super::super::{Body, Chain, Part, PartKind, ShapeKind};
use super::FeatureKind;
use super::back::back;
use super::grow::dorsal;

/// One row of the ridge, before it is laid: where it goes and how tall its tallest blade is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    /// Index of the part that carries it.
    host: u8,
    /// Its socket on the back of the host, in the frame of the host, metres.
    socket: Vec3,
    /// Unit direction out of the back, in the frame of the host.
    up: Vec3,
    /// Unit direction along the back towards the tail, in the frame of the host.
    back: Vec3,
    /// Length of the row, metres.
    long: f32,
    /// Where along the row its tallest blade stands, 0 at the front to 1 at the back.
    peak: f32,
    /// Height of its tallest blade, metres.
    height: f32,
}

/// Returns whether `body` is armoured, which it shows by listing plates.
fn armoured(body: &Body) -> bool {
    body.features.iter().any(|x| x.kind == FeatureKind::Plate)
}

/// Grows a dorsal ridge on the body in `m`, its blades `f` times their plain height: plates when the
/// body is armoured, spines otherwise. Lays rows while parts fit and blades are left, the torso first,
/// then the tail and the neck link by link from the torso out. Returns the parts that draw it, in part
/// order.
pub fn ridge(m: &mut Make, f: f32) -> Vec<u8> {
    let plated = armoured(&m.kit.body);
    let tall = if plated { PLATE } else { SPINE } * m.t.size * f;
    let rows = rows(&m.kit.body, tall, plated);
    let tallest = rows.iter().map(|r| r.height).fold(0.0, f32::max);
    let (mut left, mut laid) = (MOST, Vec::new());
    for row in &rows {
        let more = (left > 0).then(|| lay(m, row, left, plated));
        let Some((part, blades)) = more.flatten() else {
            break;
        };
        left -= blades;
        laid.push(part);
    }
    if !laid.is_empty() {
        m.kit.feature(FeatureKind::Spike, tallest, 1);
    }
    laid.sort_unstable();
    laid
}

/// Lays the armour of the body in `m`: one row of plates over its torso, `f` times their plain height,
/// or the row it has drawn that tall. Lists the plates. Returns the part that draws them, or nothing
/// when the body has no free back or no room.
pub fn plates(m: &mut Make, f: f32) -> Vec<u8> {
    let tall = PLATE * m.t.size * f;
    let body = &m.kit.body;
    let Some(row) = back(body).map(|host| over(body, host, tall, true)) else {
        return Vec::new();
    };
    let laid = lay(m, &row, ROW, true);
    if laid.is_some() && !armoured(&m.kit.body) {
        m.kit.feature(FeatureKind::Plate, row.height, 1);
    }
    laid.map(|(part, _)| part).into_iter().collect()
}

/// Returns the rows of a ridge of tallest blade `tall` on `body`, first laid first: the back, then the
/// links of the tail and of the neck in turn, each starting a little under where the row before it ends.
/// A body whose back is taken by a sail gets none; one whose root hangs gets the rows of its links.
fn rows(body: &Body, tall: f32, plated: bool) -> Vec<Row> {
    let hung = body.parts.first().is_none_or(|p| p.shape.hangs());
    let torso = back(body).map(|host| over(body, host, tall, plated));
    if torso.is_none() && !hung {
        return Vec::new();
    }
    let ends = |t: Row| {
        let front = t.height * (1.0 - FALL * t.peak);
        (front, t.height * (1.0 - FALL * (1.0 - t.peak)))
    };
    let (front, rear) = torso.map_or((tall, tall), ends);
    let neck = chain(body, body.neck.as_ref(), 1.0, front);
    let tail = chain(body, body.tail.as_ref().or(body.spine.as_ref()), -1.0, rear);
    let mut out: Vec<Row> = torso.into_iter().collect();
    for i in 0..LINKS {
        out.extend(tail.get(i).copied());
        out.extend(neck.get(i).copied());
    }
    out
}

/// Returns the row over part `host` of `body`, a round or boxy back, of tallest blade at most `tall`:
/// lower when the back is short, so the row holds at least [`LEAST`] blades. On a lofted trunk the row
/// sits on the lowest point of the back line under it, so no blade stands in the air over the dip.
fn over(body: &Body, host: u8, tall: f32, plated: bool) -> Row {
    let part = body.parts[usize::from(host)];
    let (_, turn) = frame(&body.parts, usize::from(host));
    let up = (turn.inverse() * Vec3::Y).normalize_or(Vec3::Y);
    let back = (turn.inverse() * Vec3::Z)
        .reject_from(up)
        .normalize_or(Vec3::Z);
    let long = COVER * part.size.z;
    let lofted = body.trunk.as_ref().filter(|_| host == 0);
    let low = lofted.map_or(1.0, |loft| loft.back(COVER));
    Row {
        host,
        socket: up * 0.5 * part.size.y * low,
        up,
        back,
        long,
        peak: if plated { HIPS } else { SHOULDERS },
        height: tall.min(long / (LEAST as f32 * PITCH)),
    }
}

/// Returns the rows on the first [`LINKS`] links of `chain` of `body`, from the torso out: on a neck,
/// whose links run away from the tail, `sign` is 1, on a tail -1. The first is [`JOIN`] times `start`
/// tall, and each next one as tall as the one before it ends.
fn chain(body: &Body, chain: Option<&Chain>, sign: f32, start: f32) -> Vec<Row> {
    let links = chain.map_or(&[][..], |c| c.parts.as_slice());
    let mut height = start * JOIN;
    let mut make = |&index: &u8| {
        let part = body.parts[usize::from(index)];
        let up = dorsal(&body.parts, index);
        let row = Row {
            host: index,
            socket: Vec3::new(0.0, -0.5 * part.size.y, 0.0)
                + up * 0.5 * part.size.x.max(part.size.z),
            up,
            back: Vec3::Y * sign,
            long: COVER_LINK * part.size.y,
            peak: 0.5 + 0.5 * sign,
            height,
        };
        height *= (1.0 - FALL) * JOIN;
        row
    };
    links.iter().take(LINKS).map(&mut make).collect()
}

/// Lays `row` on the body in `m` as one ridge part of at most `left` blades, its row shortened when it
/// would carry more: in place of the row its host already carries, or as a new part when one fits.
/// Returns the part and how many blades it carries, or nothing when there is no room.
fn lay(m: &mut Make, row: &Row, left: usize, plated: bool) -> Option<(u8, usize)> {
    let thick = if plated { PLATE_THIN } else { SPINE_THICK } * row.height;
    let mut size = Vec3::new(thick, row.height, row.long);
    let n = count(size).min(left);
    if n < count(size) {
        size.z = n as f32 * PITCH * row.height;
    }
    let part = piece(PartKind::Horn, ShapeKind::Fan, size)
        .at(row.socket)
        .turned(stand(row.up, row.back))
        .of(1, row.peak);
    let parts = &m.kit.body.parts;
    let old = (0..parts.len()).find(|&i| is(&parts[i]) && parts[i].parent == Some(row.host));
    let index = match old {
        Some(i) => {
            let socket = m.kit.socket(Some(row.host), &part);
            m.kit.body.parts[i] = Part {
                parent: Some(row.host),
                socket,
                ..part
            };
            i as u8
        }
        None if m.kit.fits(1) => m.kit.add(Some(row.host), part),
        None => return None,
    };
    Some((index, n))
}
