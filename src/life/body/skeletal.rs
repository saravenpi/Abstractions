//! Skeletal archetypes: the quadruped grazer, the towering titan browser, the agile biped runner,
//! the winged flyer (or terror-bird strider), the armoured siege charger, the apex theropod predator,
//! the skeletal hexapod stalker, the sail-backed behemoth, the sprawling lizard, the long low weasel,
//! the heavy brute, the shelled tortoise, the tall deer, the eight-legged strider and the segmented
//! crawler.

mod giants;
mod girdle;
mod loft;
mod low;
mod odds;
mod stout;
mod torso;
mod tune;

pub use odds::{pick, skeleton};

use bevy::math::Vec3;

use self::girdle::four;
use self::torso::{Trunk, draw, dress};
use self::tune::{BENT, CURSOR, GRAZER, HEADS, MAMMAL, TITAN};
use super::frame::aim;
use super::head::head;
use super::leg::{DRUM, LegSpec, seat, set, stance};
use super::make::Make;
use super::piece::piece;
use super::segmented::{arachnid, legged};
use super::trunk::{DROOP, finback, flat, neck, tail};
use super::{Knee, PartKind, ShapeKind, Wings};
use crate::life::Guild;

/// Number of skeletal archetypes.
pub const COUNT: u8 = 15;

/// Leg length of a quadruped over its body length scale, hip joint to the ground along its three
/// bones. With the straight posture of a large body (`tune::UPRIGHT`) a 500 kg grazer stands about
/// 1.6 m at the hip, as a horse does, and a small one stands lower on bent legs.
pub(super) const LEG: f32 = 0.7;

/// Builds skeletal archetype `archetype`: 0 quadruped grazer, 1 towering titan browser, 2 agile biped
/// runner, 3 winged flyer (or flightless terror-bird strider), 4 armoured siege charger, 5 apex
/// theropod predator, 6 skeletal hexapod stalker, 7 sail-backed behemoth, 8 sprawling lizard or
/// crocodile, 9 long low weasel, 10 heavy rhino, boar or bear, 11 shelled tortoise or armadillo,
/// 12 tall-legged deer, 13 eight-legged strider, 14 segmented crawler on three or four pairs of legs.
/// The body gets its lofted trunk first, when its archetype has one, so its builder can set the hips
/// on the trunk the hide will draw.
pub fn build(m: &mut Make, archetype: u8) {
    let trunk = loft::trunk(m, archetype % COUNT);
    m.kit.body.trunk = trunk;
    match archetype % COUNT {
        0 => quadruped(m, false),
        1 => quadruped(m, true),
        2 => runner(m),
        3 if m.t.wing.is_some() => flyer(m),
        3 => strider(m),
        4 => giants::charger(m),
        5 => giants::theropod(m),
        6 => giants::basilisk(m),
        7 => giants::behemoth(m),
        8 => low::sprawler(m),
        9 => low::weasel(m),
        10 => stout::brute(m),
        11 => low::shelled(m),
        12 => stout::deer(m),
        13 => arachnid(m),
        _ => {
            let pairs = 3 + m.rng.below(2) as usize;
            legged(m, pairs);
        }
    }
}

/// Builds a four-legged body, with a towering 4 segment neck and pillar legs for a titan browser. A
/// plain grazer is round, teardrop or humped, and only some that browse reach up on a long neck.
fn quadruped(m: &mut Make, browser: bool) {
    let s = m.t.size;
    let trunk = match browser {
        true => Trunk::Round,
        false => draw(m, [2, 0, 1, 1]),
    };
    let (torso, extent) = stand(m, browser);
    dress(m, torso, extent, trunk);
    let long = browser || (m.guild == Guild::Browser && m.chance(0.35));
    let (count, reach, dir) = match long {
        true => (4, 1.3 * s, Vec3::new(0.0, 1.0, -0.35)),
        false => (1, 0.34 * s, Vec3::new(0.0, 0.55, -1.0)),
    };
    let socket = Vec3::new(0.0, 0.28 * extent.y, -0.42 * extent.z);
    let (tip, link) = neck(m, torso, (socket, dir), (count, reach * m.t.append));
    let skull = HEADS[usize::from(browser)] * extent.z;
    head(m, tip, Vec3::new(0.0, -link, 0.0), skull);
    let tail_len = if browser { 0.65 } else { 0.45 } * s * m.t.append;
    let tail_at = Vec3::new(0.0, 0.15 * extent.y, 0.46 * extent.z);
    tail(m, torso, (tail_at, DROOP), (2, tail_len));
    finback(m, torso, extent);
}

/// Adds the torso and the four legs of a quadruped, with tall pillar legs (`1.5 * LEG`) and a deeper
/// chest for a titan browser. Returns the torso and its extent, which the legs may have lengthened.
///
/// The leg is [`LEG`] of the body length, which grows as `mass^(1/3)`: mammal limb bones scale
/// close to geometric similarity (Alexander and others 1979, "Allometry of the limb bones of mammals
/// from shrews (Sorex) to elephant (Loxodonta)", <https://doi.org/10.1111/j.1469-7998.1979.tb03964.x>),
/// and a larger body stands on straighter legs (`Traits::stand`), so a 75 kg grazer stands about
/// 0.85 m at the hip and a 500 kg one about 1.6 m.
///
/// The legs are a mammal's: the elbow points back, the knee forward and the hock back, each over a
/// cannon bone that stands straight down. A grazer trots on hips set well behind its shoulders; the
/// titan paces on straight legs, as a giraffe does (`tune::CURSOR`).
fn stand(m: &mut Make, browser: bool) -> (u8, Vec3) {
    let s = m.t.size;
    let leg = LEG * s * m.t.reach * if browser { 1.5 } else { 1.0 } * m.vary(0.1);
    let girth = m.t.round * m.t.hide;
    let chest = if browser { TITAN } else { GRAZER };
    let extent = chest * Vec3::new(girth, girth, m.vary(0.1)) * s;
    let radius = (if browser { 0.052 } else { 0.045 }) * s * m.t.thick;
    let body = piece(PartKind::Torso, ShapeKind::Ball, extent);
    let limbs = if browser { CURSOR } else { MAMMAL };
    four(m, body, (leg, radius), &limbs)
}

/// Builds a two-legged runner, round or teardrop, with back-bending ankles and a tail for balance.
/// Its legs are a little longer than its trunk.
fn runner(m: &mut Make) {
    let s = m.t.size;
    let leg = 0.64 * s * m.t.reach * m.vary(0.1);
    let extent = Vec3::new(0.32, 0.34 * m.t.hide, 0.55 / m.t.round) * s * m.t.round;
    let bones = (leg, [0.36, 0.38, 0.26], 0.05 * s * m.t.thick);
    let torso = biped(m, extent, bones, Knee::Forward);
    let trunk = draw(m, [1, 0, 1, 0]);
    dress(m, torso, extent, trunk);
    let socket = Vec3::new(0.0, 0.3 * extent.y, -0.4 * extent.z);
    let dir = Vec3::new(0.0, 1.0, -0.6);
    let (tip, link) = neck(m, torso, (socket, dir), (2, 0.32 * s * m.t.append));
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[2] * extent.z);
    let root = Vec3::new(0.0, 0.0, 0.45 * extent.z);
    tail(m, torso, (root, DROOP), (2, 0.7 * s * m.t.append));
    finback(m, torso, extent);
}

/// Builds a tall flightless terror-bird strider when the air or mass cannot carry a flyer.
fn strider(m: &mut Make) {
    let s = m.t.size;
    let leg = 0.82 * s * m.t.reach * m.vary(0.1);
    let extent = Vec3::new(0.34, 0.38 * m.t.hide, 0.58 / m.t.round) * s * m.t.round;
    let bones = (leg, [0.34, 0.4, 0.26], 0.055 * s * m.t.thick);
    let torso = biped(m, extent, bones, Knee::Forward);
    let socket = Vec3::new(0.0, 0.32 * extent.y, -0.38 * extent.z);
    let (tip, link) = neck(
        m,
        torso,
        (socket, Vec3::new(0.0, 1.0, -0.3)),
        (2, 0.4 * s * m.t.append),
    );
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[3] * extent.z);
    let tail_at = Vec3::new(0.0, 0.1 * extent.y, 0.45 * extent.z);
    tail(m, torso, (tail_at, DROOP), (1, 0.35 * s * m.t.append));
}

/// Builds a flyer: a light torso, a pair of wings, short legs and a fanned tail.
fn flyer(m: &mut Make) {
    let s = m.t.size;
    let extent = Vec3::new(0.28 * m.t.round, 0.26 * m.t.round, 0.6) * s;
    let torso = biped(
        m,
        extent,
        (
            0.4 * s * m.t.reach,
            [0.45, 0.55, 0.0],
            0.035 * s * m.t.thick,
        ),
        Knee::Back,
    );
    wings(m, torso, extent);
    let socket = Vec3::new(0.0, 0.2 * extent.y, -0.45 * extent.z);
    let (tip, link) = neck(m, torso, (socket, Vec3::new(0.0, 0.5, -1.0)), (1, 0.15 * s));
    head(m, tip, Vec3::new(0.0, -link, 0.0), HEADS[13] * extent.z);
    if m.kit.fits(1) {
        let fan = piece(
            PartKind::Tail,
            ShapeKind::Fan,
            Vec3::new(0.02, 0.35, 0.3) * s,
        )
        .at(Vec3::new(0.0, 0.0, 0.45 * extent.z))
        .turned(flat(Vec3::new(0.0, -0.15, 1.0)));
        m.kit.add(Some(torso), fan);
    }
}

/// Adds a torso of extent `extent` on the pair of legs of a bird or a theropod, of length `leg`, split
/// into bones by `split`, of thigh radius `radius`. Returns the torso.
///
/// The first joint of the leg bends the way `knee` says, and a three-bone leg is a drumstick over a
/// thin shank (`leg::DRUM`). With the knee forward the thigh lies forward
/// against the body and the ankle points back, as an ostrich holds its thigh in its flank and its
/// knee under its chest. The leg stands bent however heavy the body is ([`BENT`]): before, a heavy
/// biped stood on straight poles.
pub(super) fn biped(
    m: &mut Make,
    extent: Vec3,
    (leg, split, radius): (f32, [f32; 3], f32),
    knee: Knee,
) -> u8 {
    let body = piece(PartKind::Torso, ShapeKind::Ball, extent);
    let hip = seat(
        &body,
        Vec3::new(0.28 * extent.x, -0.3 * extent.y, 0.1 * extent.z),
        radius,
    );
    let torso = m.kit.add(
        None,
        body.at(Vec3::Y * (stance(m.t.stand.min(BENT), leg, 0.0) - hip.y)),
    );
    let spec = LegSpec {
        hip,
        bones: split.map(|f| f * leg),
        radius,
        knee,
        out: Vec3::ZERO,
        rank: 0,
        shapes: [ShapeKind::Taper; 2],
    };
    set(&mut m.kit, torso, &spec, (split[2] > 0.0).then_some(&DRUM));
    torso
}

/// Adds a pair of wings at the shoulders of a torso of extent `extent`, spanning what the air allows.
fn wings(m: &mut Make, torso: u8, extent: Vec3) {
    let span = m.t.wing.unwrap_or(1.2) * m.t.size;
    let length = 0.5 * span - 0.4 * extent.x;
    let wing = piece(
        PartKind::Wing,
        ShapeKind::Fan,
        Vec3::new(0.02, length, 0.45 * m.t.size),
    )
    .at(Vec3::new(0.4 * extent.x, 0.25 * extent.y, -0.1 * extent.z))
    .turned(aim(Vec3::X));
    let parts = m.kit.pair([torso; 2], wing);
    let rate = (4.5 / span.max(0.01).sqrt()).clamp(1.0, 30.0);
    m.kit.body.wings = Some(Wings { parts, span, rate });
}
