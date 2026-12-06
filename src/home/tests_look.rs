//! Tests of the look of the base: every edge is chamfered, the hull shader holds the numbers of
//! `tune.rs`, the paints and finishes stay within physical ranges, and the door leaf keeps its size and
//! its time.

use std::collections::HashMap;

use bevy::prelude::*;

use super::block::Block;
use super::cover::triangles;
use super::door::{LEAF, seconds, stepped};
use super::hull::hull;
use super::paint::{ALL, DARK, FINISHES as KINDS, HULL};
use super::plan::plan;
use super::soup::Soup;
use super::tests::base;
use super::tune::{CLADDING, DUST, FINISHES, TONE, TREAD, WEAR};

/// Largest angle between two faces that share an edge, in radians: every right angle is cut by a chamfer.
const SHARPEST: f32 = 1.05;

/// Returns, for every edge of the triangles of `mesh`, the normals of the faces that share it.
fn edges(mesh: &Mesh) -> HashMap<[IVec3; 2], Vec<Vec3>> {
    let key = |p: Vec3| (p * 1.0e4).round().as_ivec3();
    let mut found: HashMap<[IVec3; 2], Vec<Vec3>> = HashMap::new();
    for [a, b, c] in triangles(mesh) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let mut pair = [key(p), key(q)];
            pair.sort_by_key(|k| k.to_array());
            found.entry(pair).or_default().push(normal);
        }
    }
    found
}

/// A box, a turned box, a bar and a drum are closed, and no two of their faces meet at a right angle:
/// each edge has its chamfer, so it catches the light.
#[test]
fn every_shape_is_closed_and_chamfered() {
    let mut shapes: Vec<Soup> = (0..4).map(|_| Soup::default()).collect();
    shapes[0].slab(Vec3::ZERO, Vec3::new(2.0, 2.8, 0.25), HULL);
    let turned = Block {
        at: Vec3::ONE,
        rot: Quat::from_rotation_x(0.5),
        size: Vec3::new(3.5, 0.06, 2.1),
    };
    shapes[1].block(turned, DARK);
    shapes[2].beam(Vec3::ZERO, Vec3::new(0.4, 2.0, -0.3), 0.03, DARK);
    shapes[3].drum(Vec3::ZERO, 0.9, 2.6, HULL);
    for (k, soup) in shapes.into_iter().enumerate() {
        for (edge, normals) in edges(&soup.into_mesh()) {
            assert_eq!(normals.len(), 2, "shape {k}: edge {edge:?} is open");
            let angle = normals[0].angle_between(normals[1]);
            assert!(
                angle < SHARPEST,
                "shape {k}: edge {edge:?} is {angle} rad sharp"
            );
        }
    }
}

/// Most triangles of the shell and of the rooms of a whole base are chamfers, read from the code each
/// carries for the shader: the walls, frames and furniture all have their bevels.
#[test]
fn the_base_is_drawn_bevelled() {
    let (base, globe) = base(1);
    let plan = plan(&base.lot(&globe));
    for (what, mesh) in [("shell", &plan.lit), ("rooms", &plan.inside)] {
        let codes = mesh.attribute(Mesh::ATTRIBUTE_UV_1).and_then(|a| match a {
            bevy::mesh::VertexAttributeValues::Float32x2(v) => Some(v.clone()),
            _ => None,
        });
        let codes = codes.expect("every triangle carries its code");
        let edged = codes
            .iter()
            .filter(|c| (c[0].round() as u32) & 2 != 0)
            .count();
        let share = edged as f32 / codes.len() as f32;
        assert!(
            share > 0.5,
            "{what}: only {share} of the triangles are chamfers"
        );
        assert!(
            codes.iter().all(|c| c[1].is_finite()),
            "{what}: a rise is not a number"
        );
    }
}

/// The hull shader holds the numbers of `tune.rs`: the roughness and metalness of each finish, the panels,
/// the tread, the tones, the dust and the wear.
#[test]
fn the_hull_shader_holds_the_tuned_numbers() {
    let shader = include_str!("hull.wesl");
    let list = |pick: fn(&(f32, f32)) -> f32| {
        let numbers: Vec<String> = FINISHES.iter().map(|f| format!("{:?}", pick(f))).collect();
        numbers.join(", ")
    };
    let lines = [
        format!("const FINISHES: u32 = {KINDS}u;"),
        format!("const ROUGH = array<f32, {KINDS}>({});", list(|f| f.0)),
        format!("const METAL = array<f32, {KINDS}>({});", list(|f| f.1)),
        format!(
            "const PANEL: vec2<f32> = vec2<f32>({:?}, {:?});",
            CLADDING.0, CLADDING.1
        ),
        format!("const SEAM: f32 = {:?};", CLADDING.2),
        format!("const PLATE: f32 = {:?};", TREAD.0),
        format!("const STUD: f32 = {:?};", TREAD.1),
        format!("const TONE: f32 = {:?};", TONE.0),
        format!("const GRAIN: f32 = {:?};", TONE.1),
        format!("const DUST_RISE: f32 = {:?};", DUST.0),
        format!("const DUST_FOOT: f32 = {:?};", DUST.1),
        format!("const DUST_TOP: f32 = {:?};", DUST.2),
        format!("const WEAR_MOST: f32 = {:?};", WEAR.0),
        format!("const WEAR_CELLS: f32 = {:?};", WEAR.1),
    ];
    for line in lines {
        assert!(shader.contains(&line), "the shader lacks {line}");
    }
}

/// Every finish is fully metal or not at all, and rough within what real surfaces are; every paint is
/// a colour real surfaces have: no dielectric darker than charcoal or whiter than fresh snow, no metal
/// darker than a polished metal reflects; and the material of the base and its dust stay in range.
#[test]
fn the_materials_stay_within_physical_ranges() {
    assert_eq!(FINISHES.len(), KINDS);
    for (rough, metal) in FINISHES {
        assert!((0.05..=1.0).contains(&rough), "roughness {rough}");
        assert!(metal == 0.0 || metal == 1.0, "metalness {metal}");
    }
    for paint in ALL {
        let metal = FINISHES[paint.finish as usize].1 == 1.0;
        let (low, high) = paint
            .srgb
            .iter()
            .fold((1.0_f32, 0.0_f32), |(l, h), c| (l.min(*c), h.max(*c)));
        match metal {
            true => assert!(low >= 0.5, "{paint:?} is too dark for a metal"),
            false => assert!(
                (0.12..=0.9).contains(&high),
                "{paint:?} is out of the range of paint"
            ),
        }
    }
    let (base, globe) = base(7);
    let dust = super::hull::dust(&base.lot(&globe));
    assert!(
        dust.xyz().cmpge(Vec3::ZERO).all() && dust.xyz().cmple(Vec3::ONE).all(),
        "{dust}"
    );
    let material = hull(dust);
    assert_eq!(material.base.metallic, 0.0);
    assert_eq!(material.base.base_color, Color::WHITE);
}

/// The leaf of the door keeps the size its time is worked out from, and the motor opens and shuts it in
/// [`seconds`] whatever it looks like: not done a frame early, done on time.
#[test]
fn the_door_opens_in_its_seconds() {
    let (base, globe) = base(1);
    let leaf = plan(&base.lot(&globe)).leaf;
    let reach = Vec3::new(LEAF.x, LEAF.y, LEAF.z + 0.05) * 0.5 + 1e-4;
    for p in triangles(&leaf).into_iter().flatten() {
        assert!(p.abs().cmple(reach).all(), "the leaf reaches {p}");
    }
    let (time, frame) = (seconds(), 1.0 / 60.0);
    let early = stepped(0.0, true, time - frame);
    assert!(early < 1.0, "open after {} s", time - frame);
    assert_eq!(stepped(0.0, true, time + 1e-4), 1.0);
    assert_eq!(stepped(1.0, false, time + 1e-4), 0.0);
}
