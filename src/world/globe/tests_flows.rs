//! Tests of the flows: rivers fall all the way to the sea or a basin, are cut into the ground, and run only
//! on the worlds they belong to.

use super::Globe;
use super::atlas::tune::{CUT, FLOOR, GORGE, REACH, SIDE};
use super::atlas::{Cell, End, Flow, downhill, valley};
use super::cube::Face;
use super::tests_landform::world;
use bevy::math::DVec3;

use crate::universe::{PlanetClass, STANDARD_GRAVITY, Water};
use crate::world::{SEA_LEVEL, Surface};

/// Returns every flow of `globe`, cell by cell over the six faces.
pub(super) fn flows(globe: &Globe) -> Vec<Flow> {
    let n = globe.cells();
    let cells = Face::ALL
        .into_iter()
        .flat_map(move |face| (0..n).flat_map(move |i| (0..n).map(move |j| Cell { face, i, j })));
    cells
        .flat_map(|c| globe.sources(c).as_ref().clone())
        .collect()
}

/// Every river of two home planets falls at each step, its bed too, and ends at or under the sea or in a
/// hollow whose every neighbour is higher.
#[test]
fn rivers_fall_to_the_sea_or_a_basin() {
    for seed in [42, 7] {
        let globe = Globe::new(seed, 6000.0, 22.0);
        let rivers = flows(&globe);
        assert!(rivers.len() >= 3, "seed {seed} has {} rivers", rivers.len());
        for river in &rivers {
            let falls = river.nodes.windows(2);
            assert!(
                falls
                    .clone()
                    .all(|w| w[1].height < w[0].height && w[1].bed < w[0].bed)
            );
            let last = river.nodes[river.nodes.len() - 1];
            match river.end {
                End::Sea => assert!(last.height <= SEA_LEVEL, "{last:?}"),
                End::Basin => assert!(downhill(&globe, last.dir).1 > last.height - 0.05),
            }
        }
    }
}

/// The ground never stands above a river bed along the river, and above the sea it is a river bed, which
/// the meshes paint too. Two home planets together have more than ten such beds.
#[test]
fn rivers_are_cut_into_the_ground() {
    let mut beds = 0;
    for seed in [42, 7] {
        let globe = Globe::new(seed, 6000.0, STANDARD_GRAVITY);
        for node in flows(&globe).iter().flat_map(|f| f.nodes.clone()) {
            let h = globe.height(node.dir);
            assert!(h <= node.bed.max(SEA_LEVEL) + 1e-3, "{h} over {node:?}");
            if h > SEA_LEVEL + 0.1 && !globe.pond_at(node.dir) {
                assert_eq!(globe.surface(node.dir), Surface::River, "{node:?}");
                assert_eq!(globe.mark(node.dir, 0.0), Some(Surface::River));
                beds += 1;
            }
        }
    }
    assert!(beds > 10, "only {beds} river beds above the sea");
}

/// Rivers run only on worlds of liquid water seas, molten rock runs in dark rock beds on a lava world,
/// and nothing flows on a desert, an ice world, a barren one or a dry world of islands.
#[test]
fn flows_follow_the_class() {
    let lava = world(PlanetClass::Lava, 0.25, 1400.0);
    let streams = flows(&lava);
    assert!(!streams.is_empty(), "no lava flows");
    for node in streams.iter().flat_map(|f| f.nodes.clone()) {
        if lava.height(node.dir) > SEA_LEVEL + 0.1 {
            assert_eq!(lava.surface(node.dir), Surface::Rock);
        }
    }
    let dry = [
        world(PlanetClass::Desert, 0.0, 320.0),
        world(PlanetClass::Ice, 0.0, 200.0),
        world(PlanetClass::Barren, 0.0, 250.0),
        world(PlanetClass::Island, 0.0, 288.0),
    ];
    for globe in &dry {
        assert!(
            flows(globe).is_empty(),
            "{:?} has flows",
            globe.record().class
        );
    }
    let frozen = Globe::new(42, 6000.0, 22.0).with_record(crate::universe::PlanetRecord {
        water: Water::Ice,
        ..crate::universe::PlanetRecord::TEMPERATE
    });
    assert!(
        flows(&frozen).is_empty(),
        "a sea that is not water has rivers"
    );
}

/// On globes of 3 and 6 km, every node of every river is cut into the ground of the cell it lies in and
/// painted as a bed there, so no channel stops at a cell border.
#[test]
fn rivers_cross_every_cell_border() {
    let planets = [(42, 3000.0), (7, 3000.0), (42, 6000.0), (7, 6000.0)];
    for (seed, radius) in planets {
        let globe = Globe::new(seed, radius, 22.0);
        let nodes = flows(&globe).into_iter().flat_map(|f| f.nodes);
        for node in nodes.filter(|n| n.height > SEA_LEVEL + 0.5) {
            let h = globe.shaped(node.dir * radius);
            let cut = globe.flowed(node.dir * radius, h);
            assert!(cut <= node.bed.max(SEA_LEVEL) + 1e-3 || h <= SEA_LEVEL);
            assert_eq!(globe.mark(node.dir, 0.0), Some(Surface::River), "{node:?}");
        }
    }
}

/// A valley has a flat floor at the height of the water, cut down through any hill on the course, sides
/// that rise at [`SIDE`], a side cut no deeper than [`CUT`] past the gorge, nothing past [`REACH`], and
/// never raises the ground.
#[test]
fn a_valley_has_a_floor_and_sides() {
    let (half, top) = (6.0, 20.0);
    let floor = |distance: f32| valley(distance, half, (top, top + 5.0));
    assert_eq!(floor(0.0), top);
    assert_eq!(floor(half * FLOOR), top);
    let side = valley(half * FLOOR + 10.0, half, (top, top + 10.0 * SIDE + 1.0));
    assert!((side - (top + 10.0 * SIDE)).abs() < 1.0e-4, "{side}");
    assert_eq!(valley(0.0, half, (top, top + 50.0)), top);
    let past = half * FLOOR * GORGE + 1.0;
    assert!(valley(past, half, (top, top + 50.0)) >= top + 50.0 - CUT);
    assert_eq!(valley(REACH, half, (top, top + 30.0)), top + 30.0);
    assert_eq!(valley(0.0, half, (top, top - 3.0)), top - 3.0);
}

/// Returns the unit direction `metres` to the side of the river course at `node`, which flows towards
/// `next`, on a globe of `radius` metres.
pub(super) fn aside(node: DVec3, next: DVec3, metres: f64, radius: f64) -> DVec3 {
    let side = node.cross(next - node).normalize();
    (node + side * (metres / radius)).normalize()
}

/// Along the rivers of two home planets the ground of the course lies under the ground 40 m to both sides
/// at more than half of the points above the sea: the rivers run in valleys. The course is traced on the
/// coarse region grid, so where it crosses a slope the fine ground of one side can lie under its water, and
/// a valley, which never raises the ground, leaves that bank as it is.
#[test]
fn rivers_run_lower_than_their_banks() {
    let (mut lower, mut points) = (0, 0);
    for seed in [42, 7] {
        let globe = Globe::new(seed, 6000.0, STANDARD_GRAVITY);
        let radius = globe.radius();
        for river in flows(&globe) {
            for pair in river
                .nodes
                .windows(2)
                .filter(|w| w[0].height > SEA_LEVEL + 2.0)
            {
                let (at, next) = (pair[0].dir, pair[1].dir);
                let course = globe.height(at);
                let banks = [40.0, -40.0].map(|m| globe.height(aside(at, next, m, radius)));
                lower += usize::from(banks.iter().all(|b| *b > course));
                points += 1;
            }
        }
    }
    assert!(points > 20, "only {points} river points");
    assert!(lower * 2 > points, "{lower} of {points}");
}
