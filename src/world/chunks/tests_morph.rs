//! Tests of the morph of the coarse nodes: how the drawn factor follows the wanted one, when a
//! merge waits for it, and the colour the ground shader works out for the parent of a node.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Chunks;
use super::horizon::Bounds;
use super::morph::{MORPH_SECONDS, STEPS, as_parent, drawn_at, eased, step};
use super::nodes::Node;
use super::pace::Pace;
use crate::world::colormap;
use crate::world::globe::quadtree::{Changes, children, leaf_at};
use crate::world::shapes::srgb;

/// Returns a node on the screen drawn at the factor `morph`.
fn node(morph: Option<f32>) -> Node {
    Node {
        entity: Entity::PLACEHOLDER,
        visible: true,
        bounds: Bounds::WHOLE,
        beyond: false,
        shadowless: true,
        morph,
        relief: None,
    }
}

/// Returns the linear colour of the texel of the colour lookup at `uv`, worked out as `lookup` of
/// `ground.wesl` does. Keep the two in step.
fn lookup(uv: [f32; 2]) -> [f32; 3] {
    let column = (uv[0] * 1024.0) as u32;
    let levels = [column % 32, (uv[1] * 32.0).floor() as u32, column / 32];
    levels.map(|level| {
        let stored = (level as f32 * 255.0 / 31.0).round() / 255.0;
        match stored <= 0.04045 {
            true => stored / 12.92,
            false => ((stored + 0.055) / 1.055).powf(2.4),
        }
    })
}

/// The drawn factor moves towards the wanted one no faster than the whole way in
/// [`MORPH_SECONDS`], lands on it exactly, and never passes it.
#[test]
fn the_drawn_factor_follows_the_wanted_one_at_a_bounded_speed() {
    let frame = MORPH_SECONDS / 8.0;
    assert!((eased(0.0, 1.0, frame) - 0.125).abs() < 1e-6);
    assert!((eased(1.0, 0.0, frame) - 0.875).abs() < 1e-6);
    assert_eq!(eased(0.3, 0.35, frame), 0.35);
    assert_eq!(eased(0.3, 0.3, frame), 0.3);
    assert_eq!(eased(0.6, 0.2, 0.0), 0.6);
    assert_eq!(eased(0.0, 1.0, 10.0), 1.0);
    let mut shown = 0.0;
    for k in 0..8 {
        assert!(shown < 1.0, "there after {k} frames");
        shown = eased(shown, 1.0, frame * 1.001);
    }
    assert_eq!(shown, 1.0);
}

/// The step written to a mesh is 0 at factor 0, [`STEPS`] at factor 1, and never outside.
#[test]
fn the_step_of_a_factor_spans_the_tag() {
    assert_eq!(step(0.0), 0);
    assert_eq!(step(1.0), STEPS);
    assert_eq!(step(0.5), 128);
    assert_eq!(step(-3.0), 0);
    assert_eq!(step(7.0), STEPS);
}

/// The tag of a mesh, the one value its vertex stages mix its own shape and its parent's by, holds the
/// step of the factor it is drawn at, and a new node starts whole in the shape of its parent. No Bevy
/// morph weight goes with it.
#[test]
fn the_tag_of_a_mesh_holds_its_step() {
    assert_eq!(as_parent().value, STEPS);
    for factor in [0.0, 0.25, 0.5, 0.999, 1.0] {
        assert_eq!(drawn_at(factor).value, step(factor));
    }
}

/// A merge waits while a child on the screen has not taken the shape of its parent whole, and
/// passes once it has. A hidden child and a child that does not morph hold nothing back.
#[test]
fn a_merge_waits_for_the_children_on_the_screen() {
    let up = leaf_at(DVec3::Y, 3);
    let kids = children(up);
    let asked = Changes {
        merges: vec![up],
        ..default()
    };
    let mut chunks = Chunks::default();
    for (kid, morph) in kids
        .into_iter()
        .zip([Some(1.0), Some(0.6), None, Some(1.0)])
    {
        chunks.nodes.live.insert(kid, node(morph));
    }
    let mut changes = asked.clone();
    assert!(chunks.hold(&mut changes, 0.0));
    assert_eq!(changes, Changes::default());
    chunks.nodes.live.insert(kids[1], node(Some(1.0)));
    let mut changes = asked.clone();
    assert!(!chunks.hold(&mut changes, 0.1));
    assert_eq!(changes, asked);
    let hidden = Node {
        visible: false,
        ..node(Some(0.2))
    };
    chunks.nodes.live.insert(kids[3], hidden);
    chunks.nodes.live.remove(&kids[0]);
    let mut changes = asked.clone();
    assert!(!chunks.hold(&mut changes, 0.2));
    assert_eq!(changes, asked);
}

/// A focus that flies fast holds a merge back too, so nothing jumps however fast it goes, but never
/// longer than the children need to take the shape of their parent: the room the merge frees goes to
/// the ground ahead a moment later. A merge asked again later waits again.
///
/// Rewritten on purpose: a fast focus used to hold no merge back, which popped every merge of a dive.
#[test]
fn a_fast_focus_holds_a_merge_back_for_a_morph_at_most() {
    let up = leaf_at(DVec3::Y, 3);
    let asked = Changes {
        merges: vec![up],
        ..default()
    };
    for pace in [Pace::Calm, Pace::Fast, Pace::Rush] {
        let mut chunks = Chunks::default();
        chunks.motion.pace = pace;
        chunks.nodes.live.insert(children(up)[0], node(Some(0.3)));
        let start = 5.0;
        assert!(chunks.hold(&mut asked.clone(), start), "{pace:?}");
        let late = start + f64::from(MORPH_SECONDS) * 0.9;
        assert!(chunks.hold(&mut asked.clone(), late), "{pace:?}");
        let mut changes = asked.clone();
        assert!(!chunks.hold(&mut changes, start + f64::from(MORPH_SECONDS) + 0.2));
        assert_eq!(changes, asked);
        assert!(!chunks.hold(&mut Changes::default(), 9.0));
        assert!(
            chunks.hold(&mut asked.clone(), 10.0),
            "{pace:?} asked again"
        );
    }
}

/// The colour the ground shader works out from the second uv set of a morphing mesh is the texel
/// the colour lookup holds there.
#[test]
fn the_shader_colour_is_the_texel_of_the_lookup() {
    let image = colormap::image();
    let data = image.data.as_ref().expect("the lookup has texels");
    let shades = [0.0, 0.04, 0.2, 0.33, 0.5, 0.71, 0.9, 1.0];
    for (r, g, b) in shades
        .iter()
        .flat_map(|r| shades.iter().map(move |g| (*r, *g, (r + g) * 0.5)))
    {
        let uv = colormap::uv(srgb(r, g, b));
        let (x, y) = ((uv[0] * 1024.0) as usize, (uv[1] * 32.0) as usize);
        let texel = &data[(y * 1024 + x) * 4..][..3];
        let held = LinearRgba::from(Srgba::rgb_u8(texel[0], texel[1], texel[2]));
        let worked = lookup(uv);
        for (got, want) in worked.into_iter().zip([held.red, held.green, held.blue]) {
            assert!((got - want).abs() < 1e-4, "{got} for {want} at {uv:?}");
        }
    }
}
