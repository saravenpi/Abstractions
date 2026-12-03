//! Tests of contact: a blow lands only where a drawn part touches the robot. On every species of the
//! rig's planet, a robot against the foremost striking part is touched, one metre of air past it is
//! not, and no attack takes it on from there.

use bevy::math::{Vec2, Vec3};

use super::kinds::Kind;
use super::span::Drawn;
use super::touch::{Rod, apart, carries, gap, nearest, rod, standing};
use super::trail::{Trail, swept};
use super::tune::CONTACT;
use crate::fauna::motion::Placed;
use crate::fauna::rig::planet;
use crate::life::body::{Body, frames};
use crate::player::BODY_RADIUS;

/// Returns the pose of `body` standing at rest: each part where its rest frame puts it.
fn resting(body: &Body) -> Vec<Placed> {
    let rest = frames(&body.parts);
    rest.iter()
        .map(|&(at, turn)| (at, turn, Vec3::ONE))
        .collect()
}

/// The attacks thrown ahead of the body, which between them use every part that strikes there.
const AHEAD: [Kind; 4] = [Kind::Bite, Kind::Charge, Kind::Swipe, Kind::Trample];

/// Returns true when part `index` of `body` carries the blow of one of `kinds`.
fn strikes(body: &Body, index: usize, kinds: &[Kind]) -> bool {
    kinds.iter().any(|&kind| carries(kind, body, index))
}

/// Returns the middle of the foremost ball of the parts of `body` that strike in `kinds`, drawn as
/// `pose`, and its radius: the point of the body that gets farthest ahead.
fn tip(body: &Body, pose: &[Placed], kinds: &[Kind]) -> Option<(Vec3, f32)> {
    let parts = body.parts.iter().zip(pose).enumerate();
    let rods = parts
        .filter(|&(i, _)| strikes(body, i, kinds))
        .map(|(_, (part, placed))| rod(part, *placed));
    let ends = rods.flat_map(|r| [(r.from, r.radius), (r.to, r.radius)]);
    ends.max_by(|a, b| (a.1 - a.0.z).total_cmp(&(b.1 - b.0.z)))
}

/// Two segments are measured at their nearest points: crossing ones touch, parallel ones stay their
/// distance apart, and two rods are apart by the air between their skins.
#[test]
fn rods_are_apart_by_the_air_between_their_skins() {
    let across = (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let over = (Vec3::new(0.0, 2.0, -1.0), Vec3::new(0.0, 2.0, 1.0));
    let (a, b) = nearest(across, over);
    assert!(a.length() < 1e-5 && (b - Vec3::Y * 2.0).length() < 1e-5);
    let beside = (Vec3::new(-1.0, 0.0, 3.0), Vec3::new(1.0, 0.0, 3.0));
    let (a, b) = nearest(across, beside);
    assert!((a.distance(b) - 3.0).abs() < 1e-5);
    let thick = |(from, to): (Vec3, Vec3), radius: f32| Rod { from, to, radius };
    let air = apart(&thick(across, 0.5), &thick(over, 0.25));
    assert!((air - 1.25).abs() < 1e-5, "{air} m of air");
    let point = (Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0));
    let air = apart(&thick(across, 0.5), &thick(point, 0.5));
    assert!((air - 2.0).abs() < 1e-5, "{air} m from a ball");
}

/// On every species, a robot whose skin is on the foremost striking part is touched, and the same
/// robot one metre farther ahead has a metre of air between it and every part that strikes.
#[test]
fn a_robot_one_metre_past_the_drawn_body_is_not_touched() {
    let (_, _, life) = planet(true);
    let life = life.expect("living planet");
    let mut seen = 0;
    for species in &life.species {
        let body = &species.body;
        let pose = resting(body);
        let Some((point, radius)) = tip(body, &pose, &AHEAD) else {
            continue;
        };
        seen += 1;
        let on = point + Vec3::NEG_Z * (radius + BODY_RADIUS);
        let touch = gap(body, &pose, on, |i| strikes(body, i, &AHEAD));
        assert!(touch <= CONTACT, "{}: {touch} m at the nose", species.name);
        let past = on + Vec3::NEG_Z;
        let air = gap(body, &pose, past, |i| strikes(body, i, &AHEAD));
        assert!(air >= 1.0 - 1e-3, "{}: {air} m of air", species.name);
        assert!(apart(&standing(past), &standing(on)) > 0.0);
    }
    assert!(seen > 0, "no species with a part that strikes");
}

/// The reach an animal goes for is the reach of its drawn body: it covers the foremost solid part at
/// rest, and no attack thrown ahead takes on a robot whose skin is one metre past that reach.
#[test]
fn no_attack_takes_on_a_robot_one_metre_past_its_reach() {
    let (_, _, life) = planet(true);
    let life = life.expect("living planet");
    for species in &life.species {
        let body = &species.body;
        let rest = frames(&body.parts);
        let drawn = Drawn { body, rest: &rest };
        let head = tip(body, &resting(body), &[Kind::Bite, Kind::Charge]);
        let nose = head.map_or(0.0, |(point, radius)| radius - point.z);
        assert!(drawn.fore() >= nose - 1e-4, "{}: short reach", species.name);
        for kind in [Kind::Bite, Kind::Lunge, Kind::Swipe, Kind::Trample] {
            let reach = kind.reach(&drawn);
            let near = Vec2::NEG_Y * (reach + BODY_RADIUS);
            let far = Vec2::NEG_Y * (reach + BODY_RADIUS + 1.0);
            assert!(kind.fits(&drawn, (near, Vec2::NEG_Y)));
            assert!(!kind.fits(&drawn, (far, Vec2::NEG_Y)));
        }
        let behind = Vec2::Y * (Kind::Sweep.reach(&drawn) + BODY_RADIUS + 1.0);
        assert!(!Kind::Sweep.fits(&drawn, (behind, Vec2::NEG_Y)));
    }
}

/// A tail swung through a quarter turn in one frame passes the robot between where it was drawn and
/// where it is drawn now: neither touches it, but the way it swept does, so the blow lands. The same
/// swing on the other side of the body misses, and a trail keeps the rods of the last frame.
#[test]
fn a_tail_swept_through_the_robot_lands() {
    let robot = [standing(Vec3::new(1.5, 0.9, -1.5))];
    let tail = |dir: Vec3| Rod {
        from: Vec3::Y * 0.6,
        to: Vec3::Y * 0.6 + dir * 3.0,
        radius: 0.1,
    };
    let (was, now) = (tail(Vec3::X), tail(Vec3::NEG_Z));
    assert!(apart(&was, &robot[0]) > CONTACT && apart(&now, &robot[0]) > CONTACT);
    assert!(
        swept(&was, &now, &robot),
        "the swing passes through the robot"
    );
    let (back, side) = (tail(Vec3::NEG_X), tail(Vec3::Z));
    assert!(!swept(&back, &side, &robot), "the swing behind it");
    let mut trail = Trail::default();
    trail.push(was);
    assert_eq!((trail.count(), trail.get(0)), (1, Some(&was)));
}
