//! Tests of the muscle masses: each but a foot stays inside the reach of its part plus a set margin,
//! so the plain parts that reach and contact read stay true; a four-legged vertebrate has shoulders,
//! haunches and a belly; and every thigh of a vertebrate is at least 1.6 times as thick as its shin.
//! A foot reaches forward and sideways out of the last bone of its leg on purpose (`tests::feet`).

use bevy::math::Vec3;

use super::every;
use crate::life::Plan;
use crate::life::body::{Body, Mass};

/// Share of its half extent a muscle mass may stand out of its part.
const MARGIN: f32 = 0.15;

/// Least thigh thickness over shin thickness on a vertebrate.
const THIGH: f32 = 1.6;

/// Last skeletal archetype with muscled legs: the deer.
const VERTEBRATES: u8 = 12;

/// Returns how far `mass` of `body` stands past the reach of its part plus [`MARGIN`], in metres along
/// its worst axis: 0 or less when it stays in.
fn past(body: &Body, mass: &Mass) -> f32 {
    let part = &body.parts[usize::from(mass.part)];
    let centre = match part.shape.hangs() {
        true => Vec3::new(0.0, -0.5 * part.size.y, 0.0),
        false => Vec3::ZERO,
    };
    let room = 0.5 * part.size * (1.0 + MARGIN);
    ((mass.at - centre).abs() + mass.radii - room).max_element()
}

/// Every mass of every body lies on a part the body has, is finite and round, and, unless it is a
/// foot, stays inside the reach of its part plus the margin.
#[test]
fn masses_stay_inside_their_parts() {
    let mut masses = 0;
    every(|body, form, _| {
        let slack = 1e-4 * body.length.max(0.01);
        for mass in &body.masses {
            assert!(usize::from(mass.part) < body.parts.len(), "{form:?}");
            assert!(mass.at.is_finite() && mass.radii.is_finite(), "{form:?}");
            assert!(mass.radii.min_element() > 0.0, "{form:?} flat mass");
            let out = past(body, mass);
            assert!(
                mass.foot || out <= slack,
                "{form:?} mass on part {} {out} m out",
                mass.part
            );
            masses += 1;
        }
        if form.0 != Plan::Skeletal {
            assert!(body.masses.is_empty(), "{form:?} has masses");
        }
    });
    assert!(masses > 10_000, "only {masses} masses");
}

/// A four-legged vertebrate carries at least shoulders, haunches and a belly on its torso, and every
/// thigh of a vertebrate carries a muscle at least [`THIGH`] times as thick as its shin.
#[test]
fn vertebrates_have_shoulders_haunches_and_thick_thighs() {
    every(|body, form, _| {
        if form.0 != Plan::Skeletal || form.1 > VERTEBRATES {
            return;
        }
        let on = |part: u8| body.masses.iter().filter(move |m| m.part == part);
        if body.legs.len() == 4 {
            assert!(
                on(0).count() >= 5,
                "{form:?}: {} on the torso",
                on(0).count()
            );
        }
        for leg in &body.legs {
            let (thigh, shin) = (leg.bones[0], leg.bones[1]);
            let width = body.parts[usize::from(shin)].size.x;
            let thick = on(thigh).map(|m| 2.0 * m.radii.x).fold(0.0, f32::max);
            assert!(
                thick >= THIGH * width * (1.0 - 1e-4),
                "{form:?}: thigh {thick} m over a shin of {width} m"
            );
        }
    });
}
