//! Growing a focal feature as real parts of existing kinds, hung on parts the body already has: a horn
//! set or a crest on the head, a club or a row of spines on the tail, a mane along the neck, and
//! armour plates over the shoulders. Each is drawn `f` times its plain size, and none spans a joint.

use bevy::math::{Quat, Vec3};

use super::super::frame::{aim, frame};
use super::super::head::horns;
use super::super::make::Make;
use super::super::piece::piece;
use super::super::{Part, PartKind, ShapeKind};
use super::FeatureKind;
use super::tune::{
    CLUB, CREST, CREST_LONG, HORN, MANE, PLATE, PLATE_AT, PLATE_TILT, SPINE, SPINES,
};

/// Grows a focal feature of `kind` on the body in `m`, `f` times its plain size, if it has room and the
/// part it hangs on. Returns the indices of the parts it added, or nothing when it grew none.
pub fn grow(m: &mut Make, kind: FeatureKind, f: f32) -> Option<Vec<u8>> {
    let before = m.kit.body.parts.len();
    match kind {
        FeatureKind::Horn => horn(m, f),
        FeatureKind::Crest => crest(m, f),
        FeatureKind::Club => club(m, f),
        FeatureKind::Spike => spines(m, f),
        FeatureKind::Mane => mane(m, f),
        FeatureKind::Plate => shoulders(m, f),
        FeatureKind::Tail | FeatureKind::Neck | FeatureKind::Jaw | FeatureKind::Gland => {}
    }
    let after = m.kit.body.parts.len();
    (after > before).then(|| (before..after).map(|i| i as u8).collect())
}

/// Grows a horn set on the head, [`HORN`] times its plain length.
fn horn(m: &mut Make, f: f32) {
    let parts = &m.kit.body.parts;
    if let Some(head) = parts.iter().position(|p| p.kind == PartKind::Head) {
        let size = parts[head].size;
        horns(m, head as u8, size, HORN * f);
    }
}

/// Grows a crest on the midline of the head, swept up and back, as a casque or a frill the animal can
/// raise: [`CREST`] of the head height tall, [`CREST_LONG`] of its length long.
fn crest(m: &mut Make, f: f32) {
    let parts = &m.kit.body.parts;
    let head = parts.iter().position(|p| p.kind == PartKind::Head);
    let Some(head) = head.filter(|_| m.kit.fits(1)) else {
        return;
    };
    let size = parts[head].size;
    let height = CREST * size.y * f;
    let fan = piece(
        PartKind::Plate,
        ShapeKind::Fan,
        Vec3::new(0.02 * size.x, height, CREST_LONG * size.z),
    )
    .at(Vec3::new(0.0, 0.45 * size.y, 0.1 * size.z))
    .turned(aim(Vec3::new(0.0, 1.0, 0.6)))
    .of(1, 1.0);
    m.kit.add(Some(head as u8), fan);
    m.kit.feature(FeatureKind::Crest, height, 1);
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
fn dorsal(parts: &[Part], index: u8) -> Vec3 {
    let (_, turn) = frame(parts, usize::from(index));
    let up = turn.inverse() * Vec3::new(0.0, 1.0, 0.6);
    up.reject_from(Vec3::Y).normalize_or(Vec3::Z)
}

/// Grows a row of spines along the back of the tail, or of the spine of a crawler: one on the middle
/// of each of its first [`SPINES`] links, swept back, [`SPINE`] of the body scale past the surface.
fn spines(m: &mut Make, f: f32) {
    let chain = m.kit.body.tail.as_ref().or(m.kit.body.spine.as_ref());
    let links = chain.map_or_else(Vec::new, |c| c.parts.clone());
    let free = m.kit.cap.saturating_sub(m.kit.body.parts.len());
    let count = links.len().min(SPINES).min(free);
    let reach = SPINE * m.t.size * f;
    for &link in &links[..count] {
        let host = m.kit.body.parts[usize::from(link)].size;
        let girth = host.x.min(host.z);
        let dir = (dorsal(&m.kit.body.parts, link) + 0.35 * Vec3::NEG_Y).normalize();
        let size = Vec3::new(0.35 * girth, 0.5 * girth + reach, 0.35 * girth);
        let spine = piece(PartKind::Horn, ShapeKind::Spike, size)
            .at(Vec3::new(0.0, -0.5 * host.y, 0.0))
            .turned(aim(dir))
            .of(1, 1.0);
        m.kit.add(Some(link), spine);
    }
    if count > 0 {
        m.kit.feature(FeatureKind::Spike, reach, 1);
    }
}

/// Grows a mane along the back of the first neck link: a fan of hair in the tissue of the hide, as long
/// as most of the link and [`MANE`] of the body scale past the surface.
fn mane(m: &mut Make, f: f32) {
    let first = m
        .kit
        .body
        .neck
        .as_ref()
        .and_then(|n| n.parts.first().copied());
    let Some(link) = first.filter(|_| m.kit.fits(1)) else {
        return;
    };
    let host = m.kit.body.parts[usize::from(link)].size;
    let height = 0.5 * host.x + MANE * m.t.size * f;
    let fan = piece(
        PartKind::Plate,
        ShapeKind::Fan,
        Vec3::new(0.02, height, 0.9 * host.y),
    )
    .at(Vec3::new(0.0, -0.5 * host.y, 0.0))
    .turned(aim(dorsal(&m.kit.body.parts, link)))
    .of(0, 1.0);
    m.kit.add(Some(link), fan);
    m.kit.feature(FeatureKind::Mane, height, 0);
}

/// Grows a pair of armour plates over the shoulders, [`PLATE`] of the extent of what carries them and
/// `f` times as tall, inside it along its length so a gap of hide stays at the neck. They sit on the
/// hump of a humped back, which is the top of the back there: on the torso under it they were hidden
/// in the hump and did not change the outline.
fn shoulders(m: &mut Make, f: f32) {
    let parts = &m.kit.body.parts;
    let hump = parts
        .iter()
        .position(|p| p.kind == PartKind::Torso && p.parent == Some(0));
    let host = hump.unwrap_or(0);
    let Some(back) = parts.get(host).copied() else {
        return;
    };
    if back.shape.hangs() || !m.kit.fits(2) {
        return;
    }
    let size = PLATE * back.size * Vec3::new(1.0, f, 1.0);
    let plate = piece(PartKind::Plate, ShapeKind::Block, size)
        .at(PLATE_AT * back.size)
        .turned(Quat::from_rotation_z(-PLATE_TILT))
        .of(1, 1.0);
    m.kit.pair([host as u8; 2], plate);
    m.kit.feature(FeatureKind::Plate, size.y, 1);
}
