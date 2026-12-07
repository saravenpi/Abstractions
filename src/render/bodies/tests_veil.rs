//! Veil tests: the ball of the planet under the camera fades in over the ground of the world through
//! the band of the hand-over, follows a climb at once and fades out under a descent over half a
//! second, stands over every ground and under the clouds, and is lit as the ground is.

use bevy::prelude::*;

use super::tune::{PEAK_SHARE, PEAK_SPARE, VEIL_SECONDS};
use super::veil::{eased, target, top};
use crate::render::air::Air;
use crate::render::daylight::Sky;
use crate::world::globe::far::{LEAVE, LIMIT};

/// The shader of the bodies.
const BODIES: &str = include_str!("../bodies.wesl");

/// The shader module whose `relit_under` lights the ground.
const DAYLIGHT: &str = include_str!("../daylight.wesl");

/// The veil is nothing under the band once the world covers the globe, rises smoothly through it,
/// is whole from the hand-over on, and whole anywhere the world does not cover the globe.
#[test]
fn the_veil_rises_through_the_band() {
    assert_eq!(target(LEAVE, true), 0.0);
    assert_eq!(target(1.1, true), 0.0);
    assert_eq!(target(LIMIT, true), 1.0);
    assert_eq!(target(3.0, true), 1.0);
    let steps: Vec<f32> = (0..=50)
        .map(|k| target(LEAVE + (LIMIT - LEAVE) * f64::from(k) / 50.0, true))
        .collect();
    assert!(steps.windows(2).all(|pair| pair[1] > pair[0]), "{steps:?}");
    let jumps = steps.windows(2).map(|pair| pair[1] - pair[0]);
    assert!(jumps.fold(0.0, f32::max) < 0.04, "{steps:?}");
    for radii in [1.0, 1.2, LEAVE, 1.45, LIMIT] {
        assert_eq!(target(radii, false), 1.0, "{radii}");
    }
}

/// A climb is followed at once, so the veil is whole when the world lets go of its ground; under a
/// descent, or when the world comes in at once, the veil fades no faster than whole to nothing in
/// half a second, frame after frame, and never under its target.
#[test]
fn the_veil_follows_a_climb_and_eases_out() {
    assert_eq!(eased(0.2, 0.8, 1.0 / 60.0), 0.8);
    assert_eq!(eased(0.0, 1.0, 0.0), 1.0);
    let frame = 1.0 / 60.0;
    let mut share = 1.0;
    let mut frames = 0;
    while share > 0.0 {
        let next = eased(share, 0.0, frame);
        assert!(
            share - next <= frame / VEIL_SECONDS + 1.0e-6,
            "{share} to {next}"
        );
        share = next;
        frames += 1;
    }
    let seconds = frames as f32 * frame;
    assert!((seconds - VEIL_SECONDS).abs() <= 1.5 * frame, "{seconds}");
    assert_eq!(eased(0.9, 0.5, 1.0), 0.5);
}

/// The veil stands over the highest ground the bake read, with a margin, and under the cloud shell,
/// whatever the size of the planet.
#[test]
fn the_veil_stands_over_the_ground_and_under_the_clouds() {
    for (radius, peak) in [(6.0e3, 300.0), (6.371e6, 8800.0), (1.2e7, 20_000.0)] {
        let over = top(radius, peak, None);
        let wanted = 1.0 + f64::from(peak * PEAK_SHARE + PEAK_SPARE) / radius;
        assert!(
            (f64::from(over) - wanted).abs() < 1.0e-6,
            "{radius}: {over}"
        );
        assert!(
            f64::from(over) * radius > radius + f64::from(peak),
            "{radius}"
        );
        let shell = radius + f64::from(peak) * 0.5;
        assert_eq!(top(radius, peak, Some(shell)), (shell / radius) as f32);
    }
    assert!(top(6.0e3, 0.0, None) > 1.0);
}

/// Returns the light the ground shader gives a point past the shadow maps and the occlusion pass,
/// whose responses to the sun and to the sky are `response`: the lights of the scene, which carry
/// the light at the camera `eye`, then the correction of `relit_under` from it to the light `here`
/// of the place, the sun in the open and the sky over it.
fn ground(eye: (Vec3, Vec3), here: (Vec3, Vec3), response: (Vec3, Vec3)) -> Vec3 {
    let scene = eye.0 * response.0 + eye.1 * response.1;
    let (share, fade) = (1.0, 1.0);
    let back = (1.0 - share) * fade;
    let sun = ((here.0 - eye.0) * share + here.0 * back) * response.0;
    let sky = (here.1 - eye.1) * response.1;
    scene + sun + sky
}

/// Returns the light the veil and the ball under the camera give the same point: the light of the
/// place alone, as `placed` in `bodies.wesl` works it out.
fn ball(here: (Vec3, Vec3), response: (Vec3, Vec3)) -> Vec3 {
    here.0 * response.0 + here.1 * response.1
}

/// For the same normal, albedo, star and air, the ball under the camera and the ground give the same
/// light within a thousandth, wherever the camera stands and wherever the star stands over the
/// point: the ground through the lights of the scene and its correction, the ball straight from
/// the rule of the place. Diffuse responses stand in for the shared `sun_response` and
/// `sky_response`, which both draws call with the same input.
#[test]
fn the_ball_and_the_ground_give_the_same_light() {
    let sky = Sky::of(Vec3::ONE, &Air::HOME, (6.371e6, 1.0e5), 0.02);
    let albedo = Vec3::new(0.25, 0.3, 0.12);
    for (eye_height, eye_altitude) in [(0.9, 2.0), (0.1, 3.0e6), (-0.3, 400.0)] {
        let at_eye = sky.light(eye_height, eye_altitude);
        for (height, tilt) in [(1.0, 0.0), (0.5, 0.3), (0.05, -0.4), (-0.1, 0.2)] {
            let here = sky.light(height, 0.0);
            let lean = (height + tilt).clamp(0.0, 1.0);
            let response = (albedo * lean / std::f32::consts::PI, albedo);
            let near = ground((at_eye.sun, at_eye.sky), (here.sun, here.sky), response);
            let far = ball((here.sun, here.sky), response);
            let off = (near - far).abs().max_element() / far.max_element().max(1.0);
            assert!(
                off < 1.0e-3,
                "{eye_height} {eye_altitude} {height}: {near} against {far}"
            );
        }
    }
}

/// The ball under the camera takes the ambient light of its place from the very function
/// `relit_under` takes it from for the ground, reads the air between it and the camera as the ground
/// does, and is drawn with the share and at the depth of its veil.
#[test]
fn the_shader_lights_the_ball_as_the_ground() {
    for line in [
        "let ground = bounce_of(ground_of(place), here.sun, at.x, here.sky);",
        "let lean = place.star.xyz - up * dot(place.star.xyz, up);",
        "let toward = select(0.0, saturate(dot(in.N, lean / max(length(lean), 0.000001))), length(lean) > 0.001);",
        "let around = hemisphere(here.sky, ground, dot(in.N, up)) + here.glow * toward;",
        "let around = sky_around(in, place, here, at, up);",
    ] {
        assert!(DAYLIGHT.contains(line), "daylight: {line}");
    }
    for line in [
        "let around = sky_around(in, site, here, at, up);",
        "return aerial(vec4<f32>(near, 1.0), in.world_position.xyz, place).rgb;",
        "lit = below(ground, n, mix(1.0, tilt.w, body.map.z), ember);",
        "return shown(lit, body.veil.x, veil_depth(hit, in.position.z));",
        "@builtin(frag_depth) depth: f32,",
    ] {
        assert!(BODIES.contains(line), "bodies: {line}");
    }
    assert!(!BODIES.contains("fn sky_around("));
    assert!(!BODIES.contains("dither("));
}
