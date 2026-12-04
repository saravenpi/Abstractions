//! Tests of the models: every solid of every table is closed and faces outward, so nothing is
//! culled in the world; every model stays within its budget; every tool ends at its reach.

use bevy::prelude::*;

use super::{Fit, Skin, Tri, bounds, goods, guns, lay, stones, tools};
use crate::craft::build::Figure;
use crate::craft::gun::KINDS;
use crate::craft::matter::Mineral;

/// The most triangles a model may have.
const BUDGET: usize = 2000;

/// A skin to draw the tables with.
const ANY: Skin = Skin::matte([0.5; 3]);

/// Returns six times the volume the triangles `tris` enclose: positive when they face outward.
fn volume(tris: &[Tri]) -> f32 {
    tris.iter()
        .map(|tri| tri.v[0].dot(tri.v[1].cross(tri.v[2])))
        .sum()
}

/// Returns true when every triangle of `tris` has unit normals on the side its winding faces.
fn sound(tris: &[Tri]) -> bool {
    tris.iter().all(|tri| {
        let geo = (tri.v[1] - tri.v[0]).cross(tri.v[2] - tri.v[0]);
        let unit = tri.n.iter().all(|n| (n.length() - 1.0).abs() < 1e-3);
        unit && geo.dot(tri.n[0] + tri.n[1] + tri.n[2]) > 0.0
    })
}

/// Every solid of every table of guns, tools and goods is closed, faces outward and has sound
/// normals.
#[test]
fn every_solid_faces_outward() {
    let mut tables: Vec<&[super::Part]> = KINDS.iter().map(|kind| guns::table(*kind)).collect();
    tables.extend(tools::tables());
    tables.extend(goods::tables());
    for (t, table) in tables.iter().enumerate() {
        for (p, part) in table.iter().enumerate() {
            let mut tris = Vec::new();
            lay(
                &mut tris,
                std::slice::from_ref(part),
                &[ANY, ANY],
                &Fit::SAME,
            );
            assert!(!tris.is_empty(), "table {t} part {p} is empty");
            assert!(volume(&tris) > 0.0, "table {t} part {p} faces inward");
            assert!(sound(&tris), "table {t} part {p} has a bad normal");
        }
    }
}

/// Every stone is sound, faces outward and stays within the budget.
#[test]
fn every_stone_is_sound() {
    for mineral in Mineral::ALL {
        let tris = stones::stone(mineral);
        assert!(volume(&tris) > 0.0 && sound(&tris), "{mineral:?}");
        assert!(
            tris.len() > 12 && tris.len() <= BUDGET,
            "{mineral:?}: {}",
            tris.len()
        );
    }
}

/// Every tool stays within the budget and ends at the reach it is drawn at; the head of a pickaxe
/// lies across its shaft, under its reach. A tool asked for a longer reach ends there.
#[test]
fn every_tool_ends_at_its_reach() {
    let top = |tris: &[Tri]| {
        tris.iter()
            .flat_map(|tri| tri.v)
            .map(|v| v.y)
            .fold(f32::MIN, f32::max)
    };
    for figure in Figure::ALL {
        let drawn = tools::drawn(figure);
        let tris = tools::tool(figure, ANY, None);
        assert!(tris.len() <= BUDGET && sound(&tris), "{figure:?}");
        match figure {
            Figure::Pickaxe => assert!(top(&tris) > 0.92 * drawn && top(&tris) < drawn),
            _ => assert!(
                (top(&tris) - drawn).abs() < 0.006,
                "{figure:?}: {}",
                top(&tris)
            ),
        }
        let long = tools::tool(figure, ANY, Some(drawn * 1.2));
        assert!(top(&long) > top(&tris) * 1.19, "{figure:?}");
    }
}

/// Every gun stays within the budget and lies along -Z, longer than it is wide.
#[test]
fn every_gun_lies_along_its_barrel() {
    for kind in KINDS {
        let tris = guns::gun(kind, [0.3, 0.2, 0.1]);
        let (lo, hi) = bounds(&tris);
        assert!(tris.len() <= BUDGET && sound(&tris), "{kind:?}");
        assert!(hi.z - lo.z > hi.x - lo.x && lo.z < -0.03, "{kind:?}");
    }
}

/// Returns how many parts of `table` are reached from the first through parts whose boxes touch.
fn joined(table: &[super::Part]) -> usize {
    let boxed = |part: &super::Part| {
        let mut tris = Vec::new();
        lay(
            &mut tris,
            std::slice::from_ref(part),
            &[ANY, ANY],
            &Fit::SAME,
        );
        bounds(&tris)
    };
    let boxes: Vec<(Vec3, Vec3)> = table.iter().map(boxed).collect();
    let touch = |a: usize, b: usize| {
        (boxes[a].0 - 0.004).cmple(boxes[b].1).all() && (boxes[b].0 - 0.004).cmple(boxes[a].1).all()
    };
    let mut seen = vec![0];
    let mut at = 0;
    while at < seen.len() {
        let fresh = (0..boxes.len()).filter(|next| !seen.contains(next) && touch(seen[at], *next));
        let fresh: Vec<usize> = fresh.collect();
        seen.extend(fresh);
        at += 1;
    }
    seen.len()
}

/// Every tool and every gun is one piece: each part touches the rest, nothing floats.
#[test]
fn every_weapon_is_one_piece() {
    let guns = KINDS.iter().map(|kind| guns::table(*kind));
    for (t, table) in tools::tables().into_iter().chain(guns).enumerate() {
        assert_eq!(joined(table), table.len(), "table {t} has a floating part");
    }
}
