//! Every place and size the HUD sets in pixels sits on the 4 pixel grid, so its elements line up
//! with each other and with the edge. The minimap picture, the crosshair, thin rules and turned
//! nodes, such as the crack of the hurt layer, are drawings: their marks and lines centre on their
//! own half sizes or sit on an edge by a line, and are left out.

use bevy::prelude::*;

use super::read::{square, under};
use super::rig::app;
use crate::menus::hud::HudRoot;
use crate::ui::{crosshair, theme};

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

/// Tells whether `entity` is a piece of a drawing: a piece of the crosshair, a rule one
/// [`theme::LINE`] thick, or a turned line.
fn drawing(world: &World, entity: Entity) -> bool {
    let turned = world
        .get::<UiTransform>(entity)
        .is_some_and(|placed| placed.rotation.as_radians().abs() > 1e-3);
    let thin = world
        .get::<Node>(entity)
        .is_some_and(|node| [node.width, node.height].contains(&px(theme::LINE)));
    turned || thin || world.get::<crosshair::Part>(entity).is_some()
}

/// No node of the HUD off the minimap picture and off the drawings sets a place, a size, a
/// margin or a gap off the 4 pixel grid.
#[test]
fn every_hud_length_sits_on_the_grid() {
    let mut app = app("grid");
    (0..4).for_each(|_| app.update());
    let mut roots = app.world_mut().query_filtered::<Entity, With<HudRoot>>();
    let root = roots.single(app.world()).expect("one HUD");
    let picture = square(&mut app);
    let world = app.world();
    let drawn = under(world, picture);
    let nodes: Vec<(Entity, &Node)> = under(world, root)
        .into_iter()
        .filter(|e| !drawn.contains(e) && !drawing(world, *e))
        .filter_map(|e| world.get::<Node>(e).map(|node| (e, node)))
        .collect();
    let seen = nodes.len();
    let off: Vec<String> = nodes
        .into_iter()
        .map(|(e, node)| (e, off_grid(node), node))
        .filter(|(_, off, _)| !off.is_empty())
        .map(|(e, off, node)| format!("{e:?} sets {off:?} px at {:?} {:?}", node.left, node.top))
        .collect();
    assert!(off.is_empty(), "{}", off.join("\n"));
    assert!(seen > 40, "only {seen} nodes");
}
