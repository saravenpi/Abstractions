//! The bounce of a walker: its hips and its chest bob out of step at a trot, its head bobs less than
//! its chest, a heavy body bobs less for its height than a light one, and the back arches only at a
//! gallop.

use bevy::math::{Vec2, Vec3};

use super::fixtures::quadruped_with;
use super::frame::Role;
use super::pose::Placed;
use super::rig::Motion;
use super::tests_plans::drive;
use super::tune::{FLEX, Tune};
use crate::life::body::Body;

/// Gravity on the test planet, metres per second squared.
const G: f32 = 9.81;

/// Returns the mean height of the hips of the legs of `rank` of `body` posed as `pose`.
fn hip(body: &Body, pose: &[Placed], rank: u8) -> f32 {
    let hips: Vec<f32> = body
        .legs
        .iter()
        .filter(|l| l.rank == rank)
        .map(|l| pose[usize::from(l.bones[0])].0.y)
        .collect();
    hips.iter().sum::<f32>() / hips.len().max(1) as f32
}

/// Returns `series` less its mean.
fn centred(series: &[f32]) -> Vec<f32> {
    let mean = series.iter().sum::<f32>() / series.len().max(1) as f32;
    series.iter().map(|x| x - mean).collect()
}

/// Walks the test quadruped tuned as a body of `kg` kilograms 6 s at Froude number `fr` on flat ground,
/// and returns its motion, its body, and the heights of its chest, its hips and its head and the arch
/// of its back over the last four seconds, each less its mean.
fn run(kg: f32, fr: f32) -> (Motion, Body, [Vec<f32>; 4]) {
    let body = quadruped_with(2, 0.3);
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 7);
    motion.tune = Tune::of_mass(kg);
    let head = motion.frame.roles.iter().position(|r| *r == Role::Head);
    let head = head.expect("the test quadruped has a head");
    let asked = drive(Vec3::NEG_Z * (fr * G * body.height).sqrt(), 0.0);
    let mut seen: [Vec<f32>; 4] = Default::default();
    for frame in 0..360 {
        motion.step(&body, &asked, &|_: Vec2| 0.0, 1.0 / 60.0);
        if frame >= 120 {
            let pose = motion.pose(&body);
            seen[0].push(hip(&body, &pose, 0));
            seen[1].push(hip(&body, &pose, 1));
            seen[2].push(pose[head].0.y);
            seen[3].push(motion.root.bounce.flex);
        }
    }
    let seen = seen.map(|s| centred(&s));
    (motion, body, seen)
}

/// Returns the root mean square of `series`, in its unit.
fn spread(series: &[f32]) -> f32 {
    (series.iter().map(|x| x * x).sum::<f32>() / series.len().max(1) as f32).sqrt()
}

/// At a trot the chest and the hips each bob, as two balls offset in time: their bobs are far from in
/// step, though the diagonal feet land together.
#[test]
fn chest_and_hips_bob_out_of_step_at_a_trot() {
    let (_, _, [chest, hips, ..]) = run(30.0, 1.2);
    let (a, b) = (spread(&chest), spread(&hips));
    assert!(a > 0.005 && b > 0.005, "chest {a} m, hips {b} m");
    let along: f32 = chest.iter().zip(&hips).map(|(x, y)| x * y).sum();
    let step = along / (a * b * chest.len() as f32);
    assert!(step < 0.8, "the chest and the hips bob in step: {step}");
}

/// The head bobs less than the chest it rides on: it is held steady in space.
#[test]
fn the_head_bobs_less_than_the_chest() {
    let (_, _, [chest, _, head, _]) = run(30.0, 1.2);
    let (chest, head) = (spread(&chest), spread(&head));
    assert!(head < chest, "head {head} m, chest {chest} m");
}

/// A body of four tonnes bobs less for its height than one of ten kilograms on the same legs at the
/// same Froude number: the heavy one lumbers, the light one bounces.
#[test]
fn a_heavy_body_bobs_less_than_a_light_one() {
    let (_, body, [heavy, ..]) = run(4000.0, 1.2);
    let (_, _, [light, ..]) = run(10.0, 1.2);
    let (heavy, light) = (spread(&heavy) / body.height, spread(&light) / body.height);
    assert!(heavy < light, "heavy {heavy}, light {light} hip heights");
}

/// The back of a light body arches and stretches with the stride at a gallop, and stays still at a
/// trot.
#[test]
fn the_back_flexes_only_at_a_gallop() {
    let (gallop, _, [.., flex]) = run(10.0, 3.6);
    assert!(
        gallop.clock.mix.gallop > 0.9,
        "the light body did not gallop"
    );
    let flex = spread(&flex);
    assert!(flex > 0.05 && flex < FLEX, "the back flexed {flex} rad");
    let (_, _, [.., still]) = run(10.0, 1.2);
    assert!(spread(&still) < 1e-6, "the back flexed at a trot");
}
