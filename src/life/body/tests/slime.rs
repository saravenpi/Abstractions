//! Tests of the shape of a slime: one soft mass that spreads on the ground, wider than tall, on a sole
//! that rests on the ground plane with its eyes on a lobe in front, and every lobe sunk deep enough in
//! the lobe it grows from for the hide to blend the two with no crease.

use bevy::math::Vec3;

use super::every;
use crate::life::Plan;
use crate::life::body::kit::seat::Solid;
use crate::life::body::{Body, PartKind, frames};

/// Least depth of the middle of a lobe inside the lobe it grows from, over its own smallest radius.
const OVERLAP: f32 = 0.3;

/// Returns the lowest and highest corners of the box that holds every part of `body` at rest, each
/// part a ball or a block centred on its socket.
fn reach(body: &Body) -> (Vec3, Vec3) {
    let at = frames(&body.parts);
    let parts = body.parts.iter().zip(at);
    parts.fold(
        (Vec3::MAX, Vec3::MIN),
        |(low, high), (part, (centre, turn))| {
            let half = 0.5 * part.size;
            let [a, b, c] = [
                turn * Vec3::X * half.x,
                turn * Vec3::Y * half.y,
                turn * Vec3::Z * half.z,
            ];
            let out = (a * a + b * b + c * c).sqrt();
            (low.min(centre - out), high.max(centre + out))
        },
    )
}

/// Returns how many eyes of `body` sit in front of its middle at rest.
fn ahead(body: &Body) -> usize {
    let at = frames(&body.parts);
    let eyes = body.parts.iter().zip(&at);
    eyes.filter(|(p, (centre, _))| p.kind == PartKind::Eye && centre.z < 0.0)
        .count()
}

/// A slime spreads on a pad over twice as wide as it is high, whose underside rests on the ground
/// plane, and the whole mass is wider than it is tall. Its eyes look out of the front half.
#[test]
fn a_slime_spreads_wider_than_tall_on_its_sole() {
    let mut checked = 0;
    every(|body, (plan, archetype), _| {
        if plan != Plan::Amorphous {
            return;
        }
        let (low, high) = reach(body);
        let slack = 1e-3 * body.length.max(0.01);
        let sole = body.parts[0].size;
        assert!(
            low.y.abs() <= slack,
            "{archetype}: lowest point {} m",
            low.y
        );
        assert!(sole.x > 2.0 * sole.y, "{archetype}: sole {sole}");
        assert!(
            high.x - low.x > high.y - low.y,
            "{archetype}: {} m wide, {} m tall",
            high.x - low.x,
            high.y - low.y
        );
        assert_eq!(ahead(body), 2, "{archetype}: no pair of eyes in front");
        checked += 1;
    });
    assert!(checked > 100, "only {checked} slimes checked");
}

/// Every lobe of a slime has its middle well inside the lobe it grows from, as that lobe is drawn,
/// and every slime has a hump and a leading lobe on its sole.
#[test]
fn every_lobe_sinks_into_the_one_it_grows_from() {
    every(|body, (plan, archetype), role| {
        if plan != Plan::Amorphous {
            return;
        }
        let mut lobes = 0;
        for (i, part) in body.parts.iter().enumerate() {
            let host = part.parent.map(|p| &body.parts[usize::from(p)]);
            let Some(host) =
                host.filter(|h| h.kind == PartKind::Blob && part.kind == PartKind::Blob)
            else {
                continue;
            };
            let depth = Solid::of(host, role.guild).depth(part.socket);
            let want = OVERLAP * 0.5 * part.size.min_element();
            assert!(
                depth >= want,
                "{archetype}: lobe {i} {depth} m deep, under {want} m"
            );
            lobes += 1;
        }
        assert!(lobes >= 2, "{archetype}: {lobes} lobes on the sole");
    });
}
