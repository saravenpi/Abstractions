//! Every place and size the HUD sets in pixels sits on the 4 pixel grid, so its elements line up
//! with each other and with the edge. The minimap picture is a picture: its marks centre on their
//! own half sizes and are left out.

use bevy::prelude::*;

use super::read::{square, under};
use super::rig::app;
use crate::menus::hud::HudRoot;

/// Returns every length of `node` that is set in pixels and off the 4 pixel grid.
fn off_grid(node: &Node) -> Vec<f32> {
    let margins = [
        node.margin.left,
        node.margin.right,
        node.margin.top,
        node.margin.bottom,
    ];
    let places = [
        node.left,
        node.right,
        node.top,
        node.bottom,
        node.width,
        node.height,
    ];
    let gaps = [node.row_gap, node.column_gap];
    let all = places.into_iter().chain(margins).chain(gaps);
    all.filter_map(|value| match value {
        Val::Px(pixels) if pixels % 4.0 != 0.0 => Some(pixels),
        _ => None,
    })
    .collect()
}

/// No node of the HUD off the minimap picture sets a place, a size, a margin or a gap off the
/// 4 pixel grid.
#[test]
fn every_hud_length_sits_on_the_grid() {
    let mut app = app("grid");
    (0..4).for_each(|_| app.update());
    let mut roots = app.world_mut().query_filtered::<Entity, With<HudRoot>>();
    let root = roots.single(app.world()).expect("one HUD");
    let picture = square(&mut app);
    let world = app.world();
    let drawn = under(world, picture);
    let mut seen = 0;
    for entity in under(world, root)
        .into_iter()
        .filter(|e| !drawn.contains(e))
    {
        let Some(node) = world.get::<Node>(entity) else {
            continue;
        };
        let off = off_grid(node);
        assert!(off.is_empty(), "{entity:?} sets {off:?} px: {node:?}");
        seen += 1;
    }
    assert!(seen > 40, "only {seen} nodes");
}
