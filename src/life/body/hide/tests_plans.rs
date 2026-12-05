//! Tests that no animal over a tenth of a metre is drawn up close as plain low-poly parts: a body of
//! every plan, jellies, swarm members and tumbling crystals among them, grows a near hide over its
//! trunk, limbs, segments, bell, lobes and crystal core. Every part left out of it is a rigid crisp
//! piece with a near shape of its own: an eye, a horn, a plate, a crystal prism, a feeler, a wing, a
//! fin, a head or a jaw.

use std::collections::HashMap;

use super::{Grain, shape};
use crate::life::Plan;
use crate::life::body::tests::every;
use crate::life::body::{Body, Locomotion, Part, PartKind, ShapeKind};

/// Shortest body in metres that must grow a near hide.
const LEAST: f32 = 0.1;

/// One body in this many of each plan and archetype grows its hide, to keep the test short.
const EVERY: usize = 16;

/// Returns true when `part` of `body` is soft: a trunk, a limb, a segment, a bell, a lobe of a slime
/// or the core of a crystal, which only the hide draws smooth.
fn soft(body: &Body, part: &Part) -> bool {
    let kind = match part.kind {
        PartKind::Torso | PartKind::Pelvis | PartKind::Neck | PartKind::Tail => true,
        PartKind::Thigh | PartKind::Shin | PartKind::Foot => true,
        PartKind::Segment | PartKind::Tentacle | PartKind::Bell => true,
        PartKind::Blob => body.locomotion == Locomotion::Ooze,
        PartKind::Crystal => part.parent.is_none(),
        _ => false,
    };
    kind && matches!(
        part.shape,
        ShapeKind::Ball | ShapeKind::Block | ShapeKind::Taper
    )
}

#[test]
fn every_body_over_a_tenth_of_a_metre_grows_a_near_hide_over_its_soft_parts() {
    let mut seen: HashMap<(Plan, u8), usize> = HashMap::new();
    let mut plans: Vec<Plan> = Vec::new();
    every(|body, form, _| {
        let count = seen.entry(form).or_default();
        *count += 1;
        if *count % EVERY != 1 || body.length < LEAST {
            return;
        }
        let hide = shape(body, Grain::Near, 0);
        let moves = body.locomotion;
        assert!(
            hide.is_some(),
            "{form:?} {moves:?} {} m grows no near hide",
            body.length
        );
        let parts = hide.map_or(0, |h| h.parts);
        let plain = (0..body.parts.len().min(64))
            .find(|&i| parts >> i & 1 == 0 && soft(body, &body.parts[i]));
        assert!(
            plain.is_none(),
            "{form:?} {moves:?} {} m draws part {plain:?} plain",
            body.length
        );
        if !plans.contains(&form.0) {
            plans.push(form.0);
        }
    });
    for plan in [Plan::Radial, Plan::Amorphous, Plan::Crystalline] {
        assert!(plans.contains(&plan), "no {plan:?} body checked");
    }
}
