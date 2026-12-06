//! Tests of the veins in dug ground: a dug triangle in a vein takes its tint and the others keep their
//! colour, the crystals of a brick follow from the seed alone, and a crystal mined away stays gone
//! through a save.

use std::sync::Arc;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::base::Base;
use super::brick::matter;
use super::crystal::{Crystal, Outcrop, crystals, standing};
use super::embed::{Shape, Site};
use super::key::{RegionKey, point};
use super::lit::meshed;
use super::live::Live;
use super::mend::site_of;
use super::region::holds;
use super::rig::{globe, hole, middle};
use super::store::Vox;
use super::tune::{CORE, CRYSTAL_SPACING, CRYSTALS};
use crate::universe::{BodyId, PlanetClass, PlanetRecord};
use crate::world::Globe;
use crate::world::colormap;
use crate::world::digs::Digs;
use crate::world::rocks::{Mineral, Taken, Vein};

/// Cells under the ground the pit of the tint test is centred at: 2.5 m, in the stone.
const UNDER: i32 = 5;

/// Returns the column of region `key` of `globe`, away from its edges, whose point [`UNDER`] cells under
/// the ground lies nearest the middle of a vein, and how near.
fn richest(globe: &Arc<Globe>, key: RegionKey) -> ((i32, i32), f32) {
    let site = site_of(globe, key);
    let base = Base::of(globe, key, &[]);
    let near = |(x, z): (i32, i32)| {
        let ground = base.floor(x as f32, z as f32) - UNDER as f32;
        let cells = Vec3::new(x as f32, ground, z as f32);
        site.vein
            .closeness(point(key, (site.level, site.radius), cells))
    };
    let columns = (24..104).flat_map(|x| (24..104).map(move |z| (x, z)));
    columns
        .map(|column| (column, near(column)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("the region has columns")
}

/// Returns region `key` of `globe` brought to life with a pit six metres wide dug around the point
/// [`UNDER`] cells under the ground of column `(x, z)`.
fn pit(globe: &Arc<Globe>, key: RegionKey, column: (i32, i32)) -> Live {
    let (mut vox, body) = (Vox::default(), BodyId::default());
    let op = hole(globe, key, column, (UNDER, 6));
    vox.carve(globe, (body, key), op, &Digs::default())
        .expect("the middle region is far from every edge");
    let region = vox.region(body, key).expect("the dig opened the region");
    let feet = vox.feet(body, key);
    Live::warm(globe, body, (region, feet), site_of(globe, key))
}

/// Returns the linear colour of each vertex of `shape`.
fn colours(shape: &Shape) -> Vec<[f32; 3]> {
    match shape.mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(colours)) => {
            colours.iter().map(|[r, g, b, _]| [*r, *g, *b]).collect()
        }
        _ => Vec::new(),
    }
}

/// Returns how many vertices of brick `brick` of `live` take another colour than on the planet with no
/// vein of `barren`, and how many keep the colour of stone. A vertex that changes is dug soil or stone,
/// never the undug top, and the brick grows no crystal without a vein and no more than its share with one.
///
/// Rewritten on purpose: dug ground carries a linear colour in each shared vertex, as the terrain does,
/// where it carried a colour lookup in each corner of each triangle.
fn tally(live: &Live, barren: &Site, brick: IVec3) -> (usize, usize) {
    let view = live.view(brick);
    let both = (
        meshed(&view, &live.site, brick),
        meshed(&view, barren, brick),
    );
    let (Some(veined), Some(bare)) = both else {
        return (0, 0);
    };
    assert!(bare.crystals.is_empty(), "a crystal with no vein");
    assert!(veined.crystals.len() <= CRYSTALS);
    let plain = [matter::SOIL, matter::STONE]
        .map(|stuff| colormap::colour(live.base.colour(stuff, (0.0, 0.0), None)));
    let (mut tinted, mut stone) = (0, 0);
    for (with, without) in colours(&veined).into_iter().zip(colours(&bare)) {
        let changed = with != without;
        assert!(!changed || plain.contains(&without), "the top took a tint");
        tinted += usize::from(changed);
        stone += usize::from(!changed && without == plain[1]);
    }
    (tinted, stone)
}

/// A pit dug through the middle of a vein shows it: against the same pit on a planet with no vein, some
/// vertices change colour, every one that does is dug soil or stone and never the undug top, and stone
/// out of the vein keeps the colour of stone.
#[test]
fn a_dug_triangle_in_a_vein_takes_its_tint() {
    let globe = globe();
    let key = middle(&globe);
    let (column, near) = richest(&globe, key);
    assert!(near >= CORE, "no vein core in the region: {near}");
    let live = pit(&globe, key, column);
    let gas = PlanetRecord {
        class: PlanetClass::GasGiant,
        ..PlanetRecord::TEMPERATE
    };
    let barren = Site {
        vein: Vein::new(&gas, globe.seed()),
        ..live.site
    };
    let drawn = live.bricks.keys().filter(|b| holds(live.foot, b.xz()));
    let (tinted, stone) = drawn
        .map(|brick| tally(&live, &barren, *brick))
        .fold((0, 0), |sum, more| (sum.0 + more.0, sum.1 + more.1));
    assert!(tinted > 0, "the vein does not show in the pit");
    assert!(stone > 0, "no stone is left out of the vein");
}

/// Returns a row of places in the core of a vein of quartz, one every four cells along x: 2 m apart.
fn row() -> Vec<Outcrop> {
    let outcrop = |i: i32| Outcrop {
        cell: IVec3::new(i * 4, -9, 40),
        at: Vec3::new(i as f32 * 2.0, -4.5, 20.0),
        out: Vec3::Z,
        mineral: Mineral::Quartz,
    };
    (0..64).map(outcrop).collect()
}

/// The same wall grows the same crystals under the same seed, in whatever order its triangles come,
/// and others under another seed: a few, each from a place of the wall, standing apart.
#[test]
fn crystals_follow_the_seed() {
    let key = middle(&globe());
    let grown = |seed: u64| crystals(seed, key, &row());
    let (first, again, other) = (grown(7), grown(7), grown(8));
    assert_eq!(first, again);
    let mut turned = row();
    turned.reverse();
    assert_eq!(crystals(7, key, &turned), first);
    let ids = |all: &[Crystal]| all.iter().map(|c| c.id).collect::<Vec<_>>();
    assert_ne!(ids(&first), ids(&other));
    assert!(!first.is_empty() && first.len() <= CRYSTALS, "{first:?}");
    for (i, a) in first.iter().enumerate() {
        assert_eq!(a.mineral, Mineral::Quartz);
        for b in &first[i + 1..] {
            assert!(a.at.distance(b.at) >= CRYSTAL_SPACING, "{a:?} and {b:?}");
        }
    }
}

/// A crystal mined away does not come back when the quarry ledger went through the world file, one
/// half mined comes back at half its mass, and the others stand whole.
#[test]
fn a_harvested_crystal_stays_gone_through_a_save() {
    let all = crystals(7, middle(&globe()), &row());
    assert!(all.len() >= 3, "{} crystals", all.len());
    let mut taken = Taken::default();
    taken.quarry(all[0].id, 6.0, 6.0);
    taken.quarry(all[1].id, 3.0, 6.0);
    let back = Taken::from_text(&taken.to_text());
    let left = standing(&all, &back);
    assert_eq!(left.len(), all.len() - 1);
    assert!(left.iter().all(|(crystal, _)| crystal.id != all[0].id));
    assert_eq!(left[0], (all[1], 0.5));
    assert!(left[1..].iter().all(|(_, share)| *share == 1.0));
}
