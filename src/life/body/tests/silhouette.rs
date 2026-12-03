//! Tests of the silhouette of the largest animals at 30 metres, where one pixel of the 540 rows at a
//! field of view of 75 degrees covers 8.5 cm (rule 5 of `handoff/PLAN-creature-realism.md`): seen
//! from the side, the head, the neck, the trunk and the tail of a boss are each at least 3 pixels
//! thick, and its focal feature adds at least 4 pixels to its outline.

use std::collections::HashSet;

use bevy::math::{Vec2, Vec3};

use super::anatomy::GROWN;
use crate::life::body::shape::geometry;
use crate::life::body::{Body, Part, PartKind, frames};
use crate::life::web::tests::lives;
use crate::life::{Plan, Species};

/// Metres one pixel covers at 30 metres.
const CELL: f32 = 0.085;

/// Least thickness of a region of the body, in pixels.
const THICK: f32 = 3.0;

/// Least pixels the focal feature adds to the outline.
const FOCAL: usize = 4;

/// Returns whether `p` lies inside the triangle `t`, either way round.
fn holds(p: Vec2, [a, b, c]: [Vec2; 3]) -> bool {
    let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
    let s = [side(a, b), side(b, c), side(c, a)];
    s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0)
}

/// Adds to `out` the pixels whose centres the triangle `t`, in pixels, covers.
fn fill(t: [Vec2; 3], out: &mut HashSet<(i32, i32)>) {
    let low = t[0].min(t[1]).min(t[2]).floor();
    let high = t[0].max(t[1]).max(t[2]).ceil();
    for x in low.x as i32..high.x as i32 {
        for y in low.y as i32..high.y as i32 {
            if holds(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), t) {
                out.insert((x, y));
            }
        }
    }
}

/// Returns the pixels of the side view of the parts of `body` that `keep` keeps, at rest.
fn side(body: &Body, keep: impl Fn(usize) -> bool) -> HashSet<(i32, i32)> {
    let at = frames(&body.parts);
    let mut out = HashSet::new();
    for (i, part) in body.parts.iter().enumerate().filter(|(i, _)| keep(*i)) {
        let (origin, turn) = at[i];
        let flat = |c: Vec3| {
            let p = origin + turn * c;
            Vec2::new(p.z, p.y) / CELL
        };
        for face in geometry(part).faces {
            fill(face.corners.map(flat), &mut out);
        }
    }
    out
}

/// Returns the thickness in pixels of `part` seen from the side: across its bone for a hanging part,
/// its height for a round or boxy one.
fn thickness(part: &Part) -> f32 {
    let across = match part.shape.hangs() {
        true => part.size.x.min(part.size.z),
        false => part.size.y,
    };
    across / CELL
}

/// Checks the regions and the focal feature of the boss `body` named `name`, and returns whether its
/// focal feature is one that grows.
fn seen(body: &Body, name: &str) -> bool {
    for region in [
        PartKind::Head,
        PartKind::Neck,
        PartKind::Torso,
        PartKind::Tail,
    ] {
        let parts = body.parts.iter().filter(|p| p.kind == region);
        let thick = parts.map(thickness).fold(0.0, f32::max);
        let has = body.parts.iter().any(|p| p.kind == region);
        assert!(
            !has || thick >= THICK,
            "{name}: {region:?} {thick} px thick"
        );
    }
    let focal = body.focal.as_ref().expect("a boss has a focal feature");
    if !GROWN.contains(&focal.kind) {
        return false;
    }
    let all = side(body, |_| true);
    let rest = side(body, |i| !focal.parts.contains(&(i as u8)));
    let added = all.difference(&rest).count();
    assert!(
        added >= FOCAL,
        "{name}: focal {:?} adds {added} px",
        focal.kind
    );
    true
}

/// Every boss on a skeleton reads from 30 metres: thick head, neck, trunk and tail, and a focal feature that changes
/// its outline. Almost every boss is told by a feature that grows, drawn 1.5 times its plain size.
#[test]
fn bosses_read_from_thirty_metres() {
    let (mut bosses, mut grown) = (0usize, 0usize);
    for (_, _, life) in lives(300) {
        let skeletal = |s: &&Species| s.boss && s.plan == Plan::Skeletal;
        for boss in life.species.iter().filter(skeletal) {
            bosses += 1;
            if seen(&boss.body, &boss.name) {
                grown += 1;
                let scale = boss.body.focal.as_ref().map_or(0.0, |f| f.scale);
                assert!((scale - 1.5).abs() < 1e-3, "{}: scale {scale}", boss.name);
            }
        }
    }
    assert!(bosses > 10, "only {bosses} bosses");
    assert!(
        grown * 10 >= bosses * 9,
        "{grown} of {bosses} bosses grew their focal feature"
    );
}
