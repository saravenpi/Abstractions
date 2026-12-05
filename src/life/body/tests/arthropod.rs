//! Tests of the jointed legs of spiders, insects, centipedes and star walkers: at rest the knee of
//! every leg stands over its hip, its tip is on the ground further out than its knee, the legs are
//! thin against the body and span a few body widths, they grow from the sides of the front body, and
//! no body holds more parts than a body may.

use bevy::math::Vec3;

use super::{PLANET, every, kind, world};
use crate::life::body::{Body, Leg, MAX_PARTS, PartKind, ShapeKind, build, frames};
use crate::life::{Guild, Habitat, Plan};

/// Forms that stand on jointed legs: the crawler, the hexapod, the mantid and the arachnid, the
/// eight-legged strider and the crawler on a skeleton, and the star walker.
const JOINTED: [(Plan, u8); 7] = [
    (Plan::Segmented, 0),
    (Plan::Segmented, 2),
    (Plan::Segmented, 3),
    (Plan::Segmented, 4),
    (Plan::Skeletal, 13),
    (Plan::Skeletal, 14),
    (Plan::Radial, 1),
];

/// Forms whose legs are as thin as an arthropod's: every form of [`JOINTED`] but the star walker.
const THIN: usize = 6;

/// Forms that carry an abdomen behind the front body their legs grow from: the hexapod, the arachnid
/// and the eight-legged strider on a skeleton.
const WAISTED: [(Plan, u8); 3] = [
    (Plan::Segmented, 2),
    (Plan::Segmented, 4),
    (Plan::Skeletal, 13),
];

/// Least height of a knee over its hip at rest, in leg lengths.
const KNEE: f32 = 0.05;

/// Most distance of the tip of a leg from the ground at rest, in leg lengths.
const LEVEL: f32 = 1e-3;

/// Least and most radius of a leg at its hip over the width of the part it grows from.
const GIRTH: (f32, f32) = (0.04, 0.08);

/// Least and most distance between the tips of the widest pair of legs over the width of the body.
const SPAN: (f32, f32) = (1.5, 3.5);

/// Least distance of a hip from the midline over the width of the part it grows from.
const SIDE: f32 = 0.15;

/// Returns the hip, the knee and the tip of `leg` of `body` at rest in the body frame, and its length.
fn joints(body: &Body, leg: &Leg) -> ([Vec3; 3], f32) {
    let at = frames(&body.parts);
    let bone = |k: usize| usize::from(leg.bones[k]);
    let last = bone(leg.bones.len() - 1);
    let tip = at[last].0 + at[last].1 * (Vec3::NEG_Y * body.parts[last].size.y);
    (
        [at[bone(0)].0, at[bone(1)].0, tip],
        leg.lengths.iter().sum(),
    )
}

/// Returns the bodies of `form` on a home-like world, hunters of half a kilogram to half a tonne over
/// sixteen seeds each.
fn homely(form: (Plan, u8)) -> Vec<Body> {
    let w = world(1.0, 1.0, 288.0);
    let masses = [0.5, 5.0, 50.0, 500.0_f32];
    let cases = masses
        .into_iter()
        .flat_map(|mass| (0..16).map(move |seed| (mass, seed)));
    cases
        .map(|(mass, seed)| {
            let (role, history) = kind(Guild::Hunter, Habitat::Ground, mass);
            build((PLANET, seed), form, &role, &history, &w)
        })
        .collect()
}

/// Returns the width of the body of `body`: of its widest segment for a chain, else of its torso.
fn width(body: &Body) -> f32 {
    let chain = body.spine.iter().flat_map(|c| &c.parts);
    let wide = chain
        .map(|&p| body.parts[usize::from(p)].size.x)
        .fold(0.0, f32::max);
    wide.max(body.parts[0].size.x)
}

/// On every world, the knee of every jointed leg stands at least [`KNEE`] leg lengths over its hip,
/// its tip lies on the ground within [`LEVEL`] leg lengths, further from the hip than the knee is,
/// and the leg has two bones that narrow to a blunt tip.
#[test]
fn knees_stand_over_hips_and_tips_on_the_ground() {
    let mut legs = 0;
    every(|body, form, _| {
        if !JOINTED.contains(&form) {
            return;
        }
        assert!(body.parts.len() <= MAX_PARTS, "{form:?}");
        for leg in &body.legs {
            let ([hip, knee, tip], length) = joints(body, leg);
            let rise = (knee.y - hip.y) / length;
            assert!(rise >= KNEE, "{form:?}: knee {rise} leg lengths over hip");
            assert!(tip.y.abs() <= LEVEL * length, "{form:?}: tip at {}", tip.y);
            let out = |p: Vec3| (p - hip).with_y(0.0).length();
            assert!(
                out(tip) > out(knee),
                "{form:?}: tip {tip} inside knee {knee}"
            );
            let shin = &body.parts[usize::from(leg.bones[1])];
            assert_eq!(leg.bones.len(), 2, "{form:?}");
            assert_eq!(shin.shape, ShapeKind::Taper, "{form:?}");
            assert!((0.2..0.6).contains(&shin.taper), "{form:?}: {}", shin.taper);
            legs += 1;
        }
    });
    assert!(legs > 8_000, "only {legs} jointed legs");
}

/// On a home-like world, the legs of an arthropod are [`GIRTH`] of the part they grow from thick at
/// the hip, their widest pair spans [`SPAN`] body widths, and every tip lies outside the body.
#[test]
fn legs_are_thin_and_span_a_few_body_widths() {
    for form in &JOINTED[..THIN] {
        for body in homely(*form) {
            let wide = width(&body);
            let mut reach = 0.0_f32;
            for leg in &body.legs {
                let thigh = &body.parts[usize::from(leg.bones[0])];
                let host = &body.parts[usize::from(thigh.parent.unwrap_or(0))];
                let girth = 0.5 * thigh.size.x / host.size.x;
                assert!(
                    (GIRTH.0..=GIRTH.1).contains(&girth),
                    "{form:?}: leg {girth} of its host thick"
                );
                let tip = joints(&body, leg).0[2];
                assert!(
                    tip.x.abs() > 0.5 * wide,
                    "{form:?}: tip {tip} under the body"
                );
                reach = reach.max(tip.x.abs());
            }
            let span = 2.0 * reach / wide;
            assert!(
                (SPAN.0..=SPAN.1).contains(&span),
                "{form:?}: legs span {span} body widths"
            );
        }
    }
}

/// The legs of an insect or a spider grow from the sides of its front body, ahead of the middle of
/// the abdomen it carries behind, and an insect has three pairs.
#[test]
fn legs_grow_from_the_sides_of_the_front_body() {
    for form in WAISTED {
        for body in homely(form) {
            let at = frames(&body.parts);
            let hind = |i: &usize| {
                let part = &body.parts[*i];
                part.parent == Some(0) && part.kind == PartKind::Segment
            };
            let abdomen = (0..body.parts.len()).find(hind).expect("an abdomen");
            assert_eq!(body.parts[abdomen].shape, ShapeKind::Ball, "{form:?}");
            for leg in &body.legs {
                let thigh = &body.parts[usize::from(leg.bones[0])];
                assert_eq!(thigh.parent, Some(0), "{form:?}: a leg off the front body");
                let hip = joints(&body, leg).0[0];
                assert!(hip.z < at[abdomen].0.z, "{form:?}: hip {hip} behind");
                assert!(
                    hip.x.abs() >= SIDE * body.parts[0].size.x,
                    "{form:?}: {hip}"
                );
            }
            if form == (Plan::Segmented, 2) {
                assert_eq!(body.legs.len(), 6, "an insect has three pairs of legs");
            }
        }
    }
}
