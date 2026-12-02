//! Tests of what the body wears: every plate is a closed shape that hugs the segment it covers, and
//! the backpack sits behind the back, behind a chestplate too, inside the flanks.

use bevy::prelude::*;

use super::bag::FRONT;
use super::{Tones, armor, bag, build};
use crate::avatar::rig::Seg;
use crate::avatar::tune::CHEST;
use crate::craft::armor::ArmorSlot;
use crate::craft::matter::Bag;
use crate::skin::rig::{Tri, open_edges, pieces, volume};
use crate::skin::{Detail, Soup};

/// How far a plate may stand off the box of the segment it covers, in meters.
const PROUD: f32 = 0.045;

/// Most triangles a full set of armor and the largest backpack add to a body.
const BUDGET: usize = 2000;

/// Returns the tones of a grey mineral, `shielded` or not.
fn grey(shielded: bool) -> Tones {
    Tones::of([0.3, 0.3, 0.32], shielded)
}

/// Returns the lowest and the highest corner of the box round `soup`.
fn bounds(soup: &Soup) -> (Vec3, Vec3) {
    let low = soup.points().fold(Vec3::MAX, Vec3::min);
    (low, soup.points().fold(Vec3::MIN, Vec3::max))
}

/// Asserts that every shape of `soup` is closed, faces outward and has no degenerate triangle.
fn assert_solid(soup: &Soup, what: &str) {
    for tri in soup.tris() {
        let area = (tri[1] - tri[0]).cross(tri[2] - tri[0]).length();
        assert!(area > 1e-9, "{what}: degenerate {tri:?}");
    }
    for piece in pieces(soup) {
        assert_eq!(open_edges(&piece), 0, "{what}: open at {:?}", piece[0]);
        assert!(
            volume(&piece) > 1e-8,
            "{what}: inside out at {:?}",
            piece[0]
        );
    }
}

/// Returns the sack of `bag`: its shape of the greatest volume.
fn sack(bag: &Soup) -> Vec<Tri> {
    let shapes = pieces(bag);
    let largest = shapes
        .into_iter()
        .max_by(|a, b| volume(a).total_cmp(&volume(b)));
    largest.expect("a backpack has a sack")
}

/// Every armor piece, plain and shielded, is made of closed shapes, covers the segments it
/// should on both sides, and stands no further than 45 mm off the box of the segment under it.
#[test]
fn armor_plates_are_solid_and_hug_the_body() {
    for (slot, shielded) in ArmorSlot::ALL
        .into_iter()
        .flat_map(|s| [(s, false), (s, true)])
    {
        let parts = armor(slot, &grey(shielded));
        assert!(!parts.is_empty());
        for (seg, soup) in &parts {
            assert_solid(soup, &format!("{slot:?} on {seg:?}"));
            let (low, high) = bounds(&build(*seg, Detail::Near));
            let (least, most) = bounds(soup);
            let fits = least.cmpge(low - PROUD).all() && most.cmple(high + PROUD).all();
            assert!(
                fits,
                "{slot:?} on {seg:?}: {least} to {most} off {low} to {high}"
            );
        }
    }
    let boots = armor(ArmorSlot::Boots, &grey(false));
    let sole = bounds(&build(Seg::BootR, Detail::Near)).0.y;
    assert!(boots.iter().all(|(_, soup)| bounds(soup).0.y > sole + 0.01));
}

/// A shielded piece differs from a plain one by its trim only, and a full set with the largest
/// backpack stays in its triangle budget.
#[test]
fn a_set_stays_in_its_budget() {
    let count = |shielded: bool| -> usize {
        let set = ArmorSlot::ALL.into_iter();
        set.flat_map(|slot| armor(slot, &grey(shielded)))
            .map(|(_, soup)| soup.triangles())
            .sum()
    };
    assert_eq!(count(false), count(true));
    let chest = |shielded: bool| armor(ArmorSlot::Chest, &grey(shielded)).remove(0).1;
    assert_ne!(chest(false), chest(true));
    let all = count(true) + bag(Bag::Expedition).triangles();
    assert!(all <= BUDGET && all > 300, "{all} triangles worn");
}

/// The backpack is made of closed shapes. Its sack starts at the bare back, within a centimetre,
/// and behind the back plate of a chestplate, grows with its size, and nothing of it reaches the
/// flanks, where the fabric of the wingsuit takes root. Its straps stand proud of a breastplate.
#[test]
fn the_backpack_sits_behind_the_back() {
    let plate = armor(ArmorSlot::Chest, &grey(false)).remove(0);
    assert_eq!(plate.0, Seg::Torso);
    let (front, back) = bounds(&plate.1);
    let bare = bounds(&build(Seg::Torso, Detail::Near)).1.z;
    assert!(back.z < FRONT && (bare - FRONT).abs() < 0.01, "{bare}");
    let mut last = 0.0;
    for size in Bag::ALL {
        let worn = bag(size);
        assert_solid(&worn, &format!("{size:?}"));
        let sack = sack(&worn);
        let near = sack.iter().flatten().map(|p| p.z).fold(f32::MAX, f32::min);
        assert!((near - FRONT).abs() < 1e-5, "{size:?} starts at {near}");
        assert!(volume(&sack) > last * 1.3, "{size:?} is no larger");
        last = volume(&sack);
        let (low, high) = bounds(&worn);
        let flank = CHEST.1[0] * 0.9;
        assert!(
            low.x > -flank && high.x < flank,
            "{size:?} reaches the flanks"
        );
        assert!(
            low.z < front.z,
            "{size:?}: the straps sink into a breastplate"
        );
        assert!(high.z < FRONT + 0.19, "{size:?} is {} deep", high.z);
    }
}
