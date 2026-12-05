//! The girdles of a four-legged skeleton: where its shoulders and its hips sit on the trunk, how far
//! apart along it, and the four legs hung from them.
//!
//! A hip is set on the side of the trunk and moved in only from the side, until it lies inside the
//! trunk as the hide draws it. Before, a hip was pulled toward the middle of the torso until it lay a
//! whole thigh deep, which on a narrow chest brought the four legs together under the belly: the fore
//! and hind legs of a side then stood less than their own reach apart and crossed at a trot.

use bevy::math::Vec3;

use super::super::girth::girth;
use super::super::kit::seat::Solid;
use super::super::leg::{LANE, LegSpec, set, stance};
use super::super::make::Make;
use super::super::sink::depth;
use super::super::{Knee, Part, ShapeKind};
use super::tune::{
    APART, BELLY, BROAD, DEEP, LOWEST, Limbs, REST, SIT, SLIM, SNUG, SPREAD, THIN, TRACK, UNDER,
};

/// Tries of the search that moves a hip in from the side of the drawn torso.
const STEPS: u32 = 24;

/// Returns half the distance along the body between the shoulders and the hips of a body `height`
/// metres high at the hip on a torso `long` metres long: where `limbs` puts its sockets, or the `need`
/// metres apart its legs ask for when that is more, kept inside the span of hip heights `limbs` asks
/// for.
fn spread(limbs: &Limbs, height: f32, long: f32, need: f32) -> f32 {
    let (least, most) = limbs.span;
    let span = (2.0 * limbs.socket.z * long).max(need);
    0.5 * span.clamp(least * height, most * height)
}

/// Returns how far under the middle of `body` the hips of legs `leg` metres long sit, on a body
/// `height` metres high at the hip, its shoulders and hips `reach` metres from its middle: where
/// `limbs` puts its sockets, or lower, down to [`LOWEST`], until the top of the cannon stands [`BELLY`]
/// clear under the belly. A hip is never lowered nearer than [`SIT`] to the belly line of the trunk of
/// the body in `m`, and a leg without a cannon keeps its sockets.
fn lowered(m: &Make, body: &Part, (height, leg): (f32, f32), limbs: &Limbs, reach: f32) -> f32 {
    let drop = -limbs.socket.y * body.size.y;
    let cannon = limbs.fore.0[2].max(limbs.hind.0[2]);
    if cannon <= 0.0 {
        return drop;
    }
    let along = 2.0 * reach / body.size.z.max(1e-4);
    let belly = |z: f32| girth(body, m.kit.body.trunk.as_ref(), z).bottom;
    let most = -(belly(along).max(belly(-along)) + SIT) * 0.5 * body.size.y;
    let floor = BELLY * body.size.z + UNDER * 0.5 * body.size.y;
    let lack = cannon * leg + floor - height;
    drop.max(lack.min(LOWEST * body.size.y).min(most))
}

/// Returns how far the elbow or the knee of a leg stands out of the line from its hip to its ankle, in
/// metres: the leg is `leg` metres long in bones of `shares`, its hip `height` metres over the ground
/// and its cannon upright.
fn bow(shares: [f32; 3], (height, leg): (f32, f32)) -> f32 {
    let (a, b) = (shares[0] * leg, shares[1] * leg);
    let line = (height - shares[2] * leg)
        .clamp((a - b).abs(), a + b)
        .max(1e-4);
    let along = (a * a - b * b + line * line) / (2.0 * line);
    (a * a - along * along).max(0.0).sqrt()
}

/// Returns how far the elbow and the knee of a side of `limbs` reach toward each other at rest, in
/// metres, on legs `leg` metres long under hips `height` metres high, or nothing when they do not
/// point at each other.
fn bows(limbs: &Limbs, stand: (f32, f32)) -> Option<f32> {
    let facing = limbs.fore.1 == Knee::Back && limbs.hind.1 == Knee::Forward;
    facing.then(|| bow(limbs.fore.0, stand) + bow(limbs.hind.0, stand))
}

/// Returns the hip `at` in the frame of `body`, moved in from the side until it lies [`DEEP`] thigh
/// radii `radius` inside the trunk the hide draws, the loft of the body in `m` when it has one, and
/// inside the plain torso and its faceted shape, which the far meshes draw. It keeps its height and
/// its place along the body.
pub(super) fn seated(m: &Make, body: &Part, at: Vec3, radius: f32) -> Vec3 {
    let half = 0.5 * body.size;
    let section = girth(body, m.kit.body.trunk.as_ref(), at.z / half.z.max(1e-4));
    let wide = section.width(at.y / half.y.max(1e-4)) * half.x - DEEP * radius;
    let drawn = Solid::of(body, m.guild);
    let inside = |p: Vec3| depth(body, p).min(drawn.depth(p));
    let mut x = at.x.min(wide).max(0.0);
    for _ in 0..STEPS {
        if inside(at.with_x(x)) >= DEEP * radius {
            break;
        }
        x *= 0.9;
    }
    at.with_x(x)
}

/// Returns `body` widened until each hip of the sockets `side`, seated for a thigh of radius
/// `radius`, lies [`SPREAD`] thigh radii from the midline, or until the trunk is [`BROAD`] of its
/// depth wide, and the thigh radius the widened trunk seats [`SNUG`] radii out, down to [`SLIM`] of
/// `radius`. A trunk wide enough is returned as it is, with `radius`.
fn widened(m: &Make, body: Part, side: Vec3, radius: f32) -> (Part, f32) {
    let least = |body: &Part, side: Vec3, radius: f32| {
        [-1.0, 1.0]
            .map(|z| seated(m, body, side * Vec3::new(1.0, 1.0, z), radius).x)
            .into_iter()
            .fold(f32::INFINITY, f32::min)
    };
    let x = least(&body, side, radius);
    let scale = ((SPREAD + DEEP) * radius / (x + DEEP * radius).max(1e-4)).max(1.0);
    let wide = (scale * body.size.x)
        .min(BROAD * body.size.y)
        .max(body.size.x);
    let side = side * Vec3::new(wide / body.size.x, 1.0, 1.0);
    let body = Part {
        size: body.size.with_x(wide),
        ..body
    };
    let fit = radius
        .min(least(&body, side, radius) / SNUG)
        .max(SLIM * radius);
    (body, fit)
}

/// Hangs the fore and the hind pair of legs of `limbs` on `torso`, the part `body`, from the sockets
/// `side` on its right fore corner mirrored back. The legs are `leg` metres long with a thigh radius
/// of `radius` metres, and a foot may rest `room` metres out of its hip.
fn hang(
    m: &mut Make,
    (torso, body): (u8, &Part),
    side: Vec3,
    limbs: &Limbs,
    (leg, radius, room): (f32, f32, f32),
) {
    let mut lane = 0.0;
    for (rank, z, (shares, knee)) in [(0, -1.0, limbs.fore), (1, 1.0, limbs.hind)] {
        let hip = seated(m, body, side * Vec3::new(1.0, 1.0, z), radius);
        lane = hip.x.max(LANE * radius).max(lane + TRACK * radius);
        let spec = LegSpec {
            hip,
            bones: shares.map(|f| f * leg),
            radius,
            knee,
            out: Vec3::X * (lane - hip.x).clamp(0.0, room),
            rank,
            shapes: [ShapeKind::Taper; 2],
        };
        set(&mut m.kit, torso, &spec, None);
    }
}

/// Adds the quadruped torso `body` on four legs of length `leg` and thigh radius `radius`, laid out as
/// `limbs`, standing as far bent as the mass of the body asks. Returns the torso index and the extent
/// of the torso, which is `body`'s or longer.
///
/// The shoulders and the hips stand as far apart as `limbs` asks, in hip heights: at least
/// `tune::FAR` for a body that trots, and far enough that its elbow and its knee, which point at each
/// other, keep [`APART`] thigh radii of air between them. The torso is lengthened to carry them when
/// it is shorter, so thick legs, as a heavy world grows them, stay thick. Only a body whose span is
/// capped, one that paces, has its legs thinned to the room it has. The hind feet track [`TRACK`]
/// thigh radii outside the fore feet.
pub(super) fn four(
    m: &mut Make,
    body: Part,
    (leg, radius): (f32, f32),
    limbs: &Limbs,
) -> (u8, Vec3) {
    let height = stance(m.t.stand.max(limbs.straight), leg, 0.0);
    let bent = bows(limbs, (height, leg));
    let need = bent.map_or(0.0, |b| b + APART * radius);
    let reach = spread(limbs, height, body.size.z, need);
    let long = body.size.z.max(reach / limbs.socket.z);
    let body = Part {
        size: body.size.with_z(long),
        ..body
    };
    let drop = lowered(m, &body, (height, leg), limbs, reach);
    let side = |body: &Part| Vec3::new(limbs.socket.x * body.size.x, -drop, reach);
    let fit = |b: f32| radius.min((2.0 * reach - b) / APART).max(THIN * radius);
    let radius = bent.map_or(radius, fit);
    let (body, radius) = widened(m, body, side(&body), radius);
    let torso = m.kit.add(None, body.at(Vec3::Y * (height + drop)));
    let room = ((REST * leg).powi(2) - height * height).max(0.0).sqrt();
    hang(m, (torso, &body), side(&body), limbs, (leg, radius, room));
    (torso, body.size)
}
