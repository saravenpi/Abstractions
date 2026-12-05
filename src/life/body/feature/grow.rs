//! Growing a focal feature as real parts of existing kinds, hung on parts the body already has: a horn
//! set or a crest on the head, a club on the tail, a ridge of spines or plates down the back (`ridge`),
//! a mane along the neck, and a row of armour plates over the back. Each is drawn `f` times its plain
//! size, and none spans a joint.
//!
//! A crest and a mane are sails (`sail`): each rises from a long base that lies on the skull or on the
//! nape, thick where it leaves the body, and not from one point as a fan stuck on it would.

use std::f32::consts::FRAC_PI_2;

use bevy::math::Vec3;

use super::super::fine::skull::Skull;
use super::super::frame::frame;
use super::super::head::horns;
use super::super::make::Make;
use super::super::piece::piece;
use super::super::sail::stand;
use super::super::{Part, PartKind, ShapeKind};
use super::FeatureKind;
use super::ridge::{plates, ridge};
use super::tune::{
    CLUB, CREST, CREST_LEAN, CREST_PEAK, CREST_SPAN, CREST_SUNK, CREST_THICK, CREST_TOLD, HORN,
    MANE, MANE_PEAK, MANE_SPAN, MANE_THICK,
};

/// Grows a focal feature of `kind` on the body in `m`, `f` times its plain size, if it has room and the
/// part it hangs on. Returns the indices of the parts that draw it, or nothing when it grew none: the
/// rows a ridge or armour laid, or else the parts it added.
pub fn grow(m: &mut Make, kind: FeatureKind, f: f32) -> Option<Vec<u8>> {
    let before = m.kit.body.parts.len();
    let rows = match kind {
        FeatureKind::Spike => ridge(m, f),
        FeatureKind::Plate => plates(m, f),
        _ => Vec::new(),
    };
    match kind {
        FeatureKind::Horn => horn(m, f),
        FeatureKind::Crest => crest(m, f),
        FeatureKind::Club => club(m, f),
        FeatureKind::Mane => mane(m, f),
        _ => {}
    }
    let added = (before..m.kit.body.parts.len()).map(|i| i as u8);
    let all: Vec<u8> = match rows.is_empty() {
        true => added.collect(),
        false => rows,
    };
    (!all.is_empty()).then_some(all)
}

/// Grows a horn set on the head, [`HORN`] times its plain length.
fn horn(m: &mut Make, f: f32) {
    let parts = &m.kit.body.parts;
    if let Some(head) = parts.iter().position(|p| p.kind == PartKind::Head) {
        let size = parts[head].size;
        horns(m, head as u8, size, HORN * f);
    }
}

/// Grows a crest on the midline of the head, as a casque or a frill the animal can raise: a sail whose
/// base lies level in the top of the skull from behind the brow to the nape, its crown towards the
/// back. Its base is sunk under the top of the skull, and its height is counted from the plain ball
/// the head is from afar, which stands over the skull: [`CREST`] of the head height clear of it on
/// a harmless species, and up to 3.5 times that on a boss, whose crest must show from 30 metres.
fn crest(m: &mut Make, f: f32) {
    let parts = &m.kit.body.parts;
    let head = parts.iter().position(|p| p.kind == PartKind::Head);
    let Some(head) = head.filter(|_| m.kit.fits(1)) else {
        return;
    };
    let (size, skull) = (parts[head].size, Skull::of(&parts[head], m.guild));
    let from = (skull.face.muzzle + CREST_SPAN.0).min(CREST_SPAN.1 - 0.2);
    let (brow, nape) = (skull.at(from, FRAC_PI_2), skull.at(CREST_SPAN.1, FRAC_PI_2));
    let top = skull.at(0.5 * (from + CREST_SPAN.1), FRAC_PI_2);
    let (thick, long) = (CREST_THICK * size.x, (nape.z - brow.z).abs());
    let socket = Vec3::new(0.0, top.y - CREST_SUNK * thick, 0.5 * (brow.z + nape.z));
    let round = (1.0 - (2.0 * socket.z / size.z.max(1e-4)).powi(2))
        .max(0.0)
        .sqrt();
    let clear = (0.5 * size.y * round - socket.y).max(0.0);
    let told = 1.0 + CREST_TOLD * (f - 1.0);
    let height = clear + (CREST * size.y).min(CREST_LEAN * long) * told;
    let fan = piece(
        PartKind::Plate,
        ShapeKind::Fan,
        Vec3::new(thick, height, long),
    )
    .at(socket)
    .turned(stand(Vec3::Y, Vec3::Z))
    .of(0, CREST_PEAK);
    m.kit.add(Some(head as u8), fan);
    m.kit.feature(FeatureKind::Crest, height, 0);
}

/// Grows a club at the tip of the tail: a wide, flat ball [`CLUB`] tail widths in radius, centred on
/// the end of the last link.
fn club(m: &mut Make, f: f32) {
    let tail = m.kit.body.tail.as_ref();
    let end = tail.and_then(|t| t.parts.last().copied().zip(t.lengths.last().copied()));
    let Some((tip, link)) = end.filter(|_| m.kit.fits(1)) else {
        return;
    };
    let radius = CLUB * m.kit.body.parts[usize::from(tip)].size.x * f;
    let size = Vec3::new(2.6, 1.8, 1.6) * radius;
    let ball = piece(PartKind::Plate, ShapeKind::Ball, size)
        .at(Vec3::new(0.0, -link, 0.0))
        .of(1, 1.0);
    m.kit.add(Some(tip), ball);
    m.kit.feature(FeatureKind::Club, size.x, 1);
}

/// Returns the direction away from the back of part `index` of `parts`, in its own frame: up, and back
/// along a neck that rises, square to the axis the part hangs along.
pub(super) fn dorsal(parts: &[Part], index: u8) -> Vec3 {
    let (_, turn) = frame(parts, usize::from(index));
    let up = turn.inverse() * Vec3::new(0.0, 1.0, 0.6);
    up.reject_from(Vec3::Y).normalize_or(Vec3::Z)
}

/// Returns the point of the nape of the neck link `host` the share `u` down its length, in its frame:
/// on its surface along `up`, a unit direction square to its axis. The link is oval and tapers.
fn nape(host: &Part, up: Vec3, u: f32) -> Vec3 {
    let half = (0.5 * Vec3::new(host.size.x, 1.0, host.size.z)).max(Vec3::splat(1e-4));
    let oval = ((up.x / half.x).powi(2) + (up.z / half.z).powi(2)).sqrt();
    let wide = 1.0 + (host.taper - 1.0) * u;
    Vec3::new(0.0, -u * host.size.y, 0.0) + up * wide / oval.max(1e-4)
}

/// Grows a mane along the nape of the first neck link: a sail of hair in the tissue of the hide, its
/// base on the nape along most of the link and [`MANE`] of the body scale tall.
fn mane(m: &mut Make, f: f32) {
    let neck = m.kit.body.neck.as_ref();
    let first = neck.and_then(|n| n.parts.first().copied());
    let Some(link) = first.filter(|_| m.kit.fits(1)) else {
        return;
    };
    let host = m.kit.body.parts[usize::from(link)];
    let up = dorsal(&m.kit.body.parts, link);
    let (front, rear) = (nape(&host, up, MANE_SPAN.1), nape(&host, up, MANE_SPAN.0));
    let back = (rear - front).normalize_or(Vec3::Y);
    let height = MANE * m.t.size * f;
    let extent = Vec3::new(MANE_THICK * host.size.x, height, front.distance(rear));
    let fan = piece(PartKind::Plate, ShapeKind::Fan, extent)
        .at(0.5 * (front + rear))
        .turned(stand(up.reject_from(back).normalize_or(up), back))
        .of(0, MANE_PEAK);
    m.kit.add(Some(link), fan);
    m.kit.feature(FeatureKind::Mane, height, 0);
}
