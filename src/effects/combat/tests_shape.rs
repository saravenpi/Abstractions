//! Tests of the geometry of the marks: each form stays in its share of the mesh, grows then fades,
//! never shrinks under a few rows, a flash covers the eye, and cracks lie on a sloping ground.

use bevy::prelude::*;

use super::fx::Effect;
use super::look::{Form, Spec};
use super::shape::{Quad, View, band, curve, draw, least};
use super::tune::{DASH_LEAST, FLASH_AT, LEAST_ROWS, QUADS, RING_LIFT, ROW};

/// The eye five metres in front of the origin, looking at it.
const VIEW: View = View {
    eye: Vec3::new(0.0, 0.0, 5.0),
    right: Vec3::X,
    up: Vec3::Y,
    ahead: Vec3::NEG_Z,
};

/// Every form the canvas draws: sparks are streaks of the soft sheet instead.
const FORMS: [Form; 7] = [
    Form::Star(12),
    Form::Ring,
    Form::Floor,
    Form::Rake,
    Form::Dash,
    Form::Flash,
    Form::Cracks,
];

/// Returns an effect of `form` at the origin, `share` through its life of one second.
fn effect(form: Form, share: f32) -> Effect {
    Effect {
        spec: Spec {
            form,
            colour: Vec3::ONE,
            size: 1.0,
            life: 1.0,
        },
        at: Vec3::ZERO,
        axis: Vec3::Y,
        to: Vec3::X * 2.0,
        follow: None,
        age: share,
        seed: 7,
    }
}

/// Every form of the canvas writes some quads, no more than its share, all finite; sparks write none.
#[test]
fn every_form_stays_in_its_share() {
    for form in FORMS {
        let mut out = [Quad::default(); QUADS];
        let n = draw(&effect(form, 0.3), &VIEW, &mut out);
        assert!(n > 0 && n <= QUADS, "{form:?}");
        let finite = out.iter().flat_map(|q| q.corners).all(|c| c.is_finite());
        assert!(finite, "{form:?}");
    }
    let mut out = [Quad::default(); QUADS];
    assert_eq!(draw(&effect(Form::Star(6), 0.3), &VIEW, &mut out), 6);
    assert_eq!(draw(&effect(Form::Streaks(12), 0.3), &VIEW, &mut out), 0);
}

/// An effect grows to full in its first quarter and fades to nothing at its end.
#[test]
fn marks_pop_then_fade() {
    assert_eq!(curve(0.0), (0.0, 1.0));
    assert_eq!(curve(0.25), (1.0, 1.0));
    assert_eq!(curve(1.0), (1.0, 0.0));
    let (_, mid) = curve(0.6);
    assert!(mid > 0.0 && mid < 1.0);
}

/// A far mark is drawn no smaller than its rows, and a band is as wide as asked.
#[test]
fn far_marks_keep_their_rows() {
    assert!((least(&VIEW, Vec3::ZERO) - LEAST_ROWS * ROW * 5.0).abs() < 1e-6);
    let far = View {
        eye: Vec3::Z * 400.0,
        ..VIEW
    };
    assert!(least(&far, Vec3::ZERO) > 1.0);
    let corners = band(Vec3::ZERO, Vec3::Y, (0.2, 0.0), Vec3::Z);
    assert!((corners[0].distance(corners[1]) - 0.2).abs() < 1e-6);
    assert_eq!(corners[2], corners[3]);
}

/// A dodge draws nothing until the body moved, then a line at each height.
#[test]
fn a_dodge_shows_once_the_body_moved() {
    let mut out = [Quad::default(); QUADS];
    let mut still = effect(Form::Dash, 0.1);
    still.to = Vec3::X * 0.5 * DASH_LEAST;
    assert_eq!(draw(&still, &VIEW, &mut out), 0);
    assert_eq!(draw(&effect(Form::Dash, 0.1), &VIEW, &mut out), 4);
}

/// The flash stands just in front of the eye, across the whole view.
#[test]
fn the_flash_covers_the_eye() {
    let mut out = [Quad::default(); QUADS];
    draw(&effect(Form::Flash, 0.0), &VIEW, &mut out);
    let centre = out[0].corners.iter().sum::<Vec3>() / 4.0;
    assert!(centre.distance(VIEW.eye + VIEW.ahead * FLASH_AT.0) < 1e-5);
    assert!(out[0].corners[0].distance(out[0].corners[2]) > 2.0 * FLASH_AT.0);
}

/// On a 25 degree slope every crack lies on the slope, a hair over it, all the way out: not on a level
/// plane through the foot.
#[test]
fn cracks_lie_on_their_ground_on_a_slope() {
    let tilt = 25.0_f32.to_radians();
    let up = Vec3::new(tilt.sin(), tilt.cos(), 0.0);
    let mut cracked = effect(Form::Cracks, 0.5);
    (cracked.axis, cracked.spec.size) = (up, 3.0);
    let mut out = [Quad::default(); QUADS];
    let n = draw(&cracked, &VIEW, &mut out);
    assert!(n > 0);
    for corner in out.iter().take(n).flat_map(|q| q.corners) {
        let over = (corner - cracked.at).dot(up);
        assert!(
            (over - 0.5 * RING_LIFT).abs() < 1e-4,
            "{corner} is {over} m over the slope"
        );
    }
    let reach = out
        .iter()
        .take(n)
        .flat_map(|q| q.corners)
        .map(|c| c.length());
    assert!(reach.fold(0.0, f32::max) > 1.0, "the cracks did not open");
}
