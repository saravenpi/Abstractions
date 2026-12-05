//! Segmented archetypes: the many-legged crawler, the legless worm, the hexapod with its thorax and
//! abdomen, the rearing mantid stalker and the eight-legged arachnid. They stand on thin jointed legs
//! whose knees rise over their hips (`leg::joint`).

use bevy::math::{Quat, Vec3};

mod more;
mod tune;

pub(super) use self::more::arachnid;
use self::more::{abdomen, belly, hind, mantid};
use self::tune::{
    CRAWLER_FAN, CRAWLER_LEG, CRAWLER_LENGTH, CRAWLER_TAIL, CRAWLER_WIDTH, DEEP, HEXAPOD_ABDOMEN,
    HEXAPOD_FAN, HEXAPOD_LEG, NAPE, OVERLAP, RING, SWELL, TAIL, TAIL_TIP,
};
use super::frame::aim;
use super::head::head;
use super::leg::joint::{crouch, jointed, slender};
use super::leg::{PACED, spaced};
use super::make::Make;
use super::piece::piece;
use super::{Chain, FeatureKind, Part, PartKind, ShapeKind};

/// Number of segmented archetypes.
pub const COUNT: u8 = 5;

/// Largest bend between two segments, in radians.
const BEND: f32 = 0.35;

/// Builds segmented archetype `archetype`: 0 many-legged crawler, 1 legless worm, 2 hexapod,
/// 3 rearing mantid stalker, 4 eight-legged arachnid.
pub fn build(m: &mut Make, archetype: u8) {
    match archetype % COUNT {
        0 => crawler(m),
        1 => worm(m),
        2 => hexapod(m),
        3 => mantid(m),
        _ => arachnid(m),
    }
}

/// Returns the width of segment `i` of a chain of `count` over the width of its widest: it swells
/// from the nape behind the head to its widest at [`SWELL`], then thins to the tail.
fn girth(i: usize, count: usize) -> f32 {
    let along = i as f32 / (count.max(2) - 1) as f32;
    match along < SWELL {
        true => NAPE + (1.0 - NAPE) * along / SWELL,
        false => 1.0 + (TAIL - 1.0) * (along - SWELL) / (1.0 - SWELL),
    }
}

/// Adds a spine of `count` hanging segments laid backward from the front end at `front`, joined every
/// `link` metres and `width` wide at its widest, and returns it. Each segment reaches inside the next
/// and ends a little narrower than the next begins, so the chain thins from its head end to a pointed
/// tail with a ring at every joint.
fn spine(m: &mut Make, front: Vec3, (count, link, width): (usize, f32, f32)) -> Chain {
    let segment = |i: usize| {
        let wide = width * girth(i, count);
        let size = Vec3::new(wide, OVERLAP * link, DEEP * wide);
        let (at, rest) = match i {
            0 => (front, aim(Vec3::Z)),
            _ => (Vec3::new(0.0, -link, 0.0), Quat::IDENTITY),
        };
        let kind = if i == 0 {
            PartKind::Torso
        } else {
            PartKind::Segment
        };
        let tip = match i + 1 == count {
            true => TAIL_TIP,
            false => (RING * girth(i + 1, count) / girth(i, count)).min(1.0),
        };
        piece(kind, ShapeKind::Taper, size)
            .at(at)
            .turned(rest)
            .of(0, tip)
    };
    let links: Vec<Part> = (0..count).map(segment).collect();
    m.kit.chain(None, &links, BEND)
}

/// Builds a crawler with one pair of short, splayed legs on each of its 3 to 5 leading segments.
fn crawler(m: &mut Make) {
    let pairs = 3 + m.rng.below(3) as usize;
    legged(m, pairs);
}

/// Builds a crawler of `pairs` leading segments with one pair of short jointed legs on each, then
/// [`CRAWLER_TAIL`] segments with none, a head and feelers. Its legs fan from forward at the head end
/// to backward at the tail. A segment is at most [`PACED`] hip heights long, so the legs of a side step
/// together: a crawler of three or four long segments put the feet of neighbouring legs into each
/// other at a run.
pub(super) fn legged(m: &mut Make, pairs: usize) {
    let s = m.t.size;
    let width = CRAWLER_WIDTH * s * m.t.round;
    let leg = CRAWLER_LEG * s * m.t.reach * m.vary(0.1);
    let stand = crouch(leg, 0.5 * DEEP * width);
    let count = pairs + CRAWLER_TAIL;
    let link = (CRAWLER_LENGTH * s / count as f32).min(PACED * stand.hip);
    let front = Vec3::new(0.0, stand.hip, -0.5 * link * count as f32);
    let chain = spine(m, front, (count, link, width));
    for (rank, &segment) in chain.parts.iter().take(pairs).enumerate() {
        let wide = width * girth(rank, count);
        let hip = Vec3::new(0.42 * wide, -0.5 * link, 0.0);
        let fan = CRAWLER_FAN * (2.0 * rank as f32 / (pairs.max(2) - 1) as f32 - 1.0);
        let radius = spaced(slender(wide, m.t.thick), link);
        let spec = stand.pair(hip, radius, (fan, rank as u8));
        jointed(&mut m.kit, segment, &spec);
    }
    let index = head(m, chain.parts[0], Vec3::ZERO, 0.26 * s);
    feelers(m, index, 0.26 * s);
    m.kit.body.spine = Some(chain);
}

/// Builds a legless worm of 6 to 10 segments that slithers.
fn worm(m: &mut Make) {
    let s = m.t.size;
    let count = 6 + m.rng.below(5) as usize;
    let width = 0.12 * s * m.t.round * m.t.hide;
    let chain = spine(
        m,
        Vec3::new(0.0, 0.45 * width, -0.5 * s),
        (count, s / count as f32, width),
    );
    let index = head(m, chain.parts[0], Vec3::ZERO, 0.2 * s);
    feelers(m, index, 0.2 * s);
    m.kit.body.spine = Some(chain);
}

/// Builds a hexapod: a thorax that carries three pairs of jointed legs on its sides, the front pair
/// reaching ahead and the hind pair back, a larger abdomen behind it, a head and feelers. Its thorax is
/// low against the length of its femurs: a dead one lies on its belly, and a femur that hangs steeply
/// from a high hip turns its tibia in under the body.
fn hexapod(m: &mut Make) {
    let s = m.t.size;
    let extent = Vec3::new(0.42 * m.t.round, 0.26 * m.t.hide, 0.5) * s;
    let hind = hind(m, HEXAPOD_ABDOMEN);
    let leg = HEXAPOD_LEG * s * m.t.reach * m.vary(0.1);
    let stand = crouch(leg, belly(extent, hind));
    let shell = piece(PartKind::Torso, ShapeKind::Ball, extent).at(Vec3::Y * stand.hip);
    let torso = m.kit.add(None, shell);
    abdomen(m, torso, extent, hind);
    let gap = stand.gap(0.3 * extent.z);
    let radius = spaced(slender(extent.x, m.t.thick), gap);
    for rank in 0..3u8 {
        let k = f32::from(rank) - 1.0;
        let hip = Vec3::new(0.38 * extent.x, 0.0, (k - 0.2) * gap);
        let spec = stand.pair(hip, radius, (HEXAPOD_FAN * k, rank));
        jointed(&mut m.kit, torso, &spec);
    }
    m.kit
        .feature(FeatureKind::Plate, extent.z + 0.5 * hind.z, 0);
    let index = head(m, torso, Vec3::new(0.0, 0.0, -0.5 * extent.z), 0.3 * s);
    feelers(m, index, 0.3 * s);
}

/// Adds a pair of feelers on a head of length `length`, if they fit.
pub(super) fn feelers(m: &mut Make, head: u8, length: f32) {
    if !m.kit.fits(2) {
        return;
    }
    let reach = 1.4 * length * m.t.append;
    let feeler = piece(
        PartKind::Antenna,
        ShapeKind::Spike,
        Vec3::new(0.08 * length, reach, 0.08 * length),
    )
    .at(Vec3::new(0.2 * length, 0.25 * length, -0.35 * length))
    .turned(aim(Vec3::new(0.35, 0.6, -1.0)));
    m.kit.pair([head; 2], feeler);
}
