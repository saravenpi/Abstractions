//! The HUD keeps one edge line per side: every element that stands on an edge of the screen, in
//! the HUD and in the other roots over the world, stands [`theme::HUD_EDGE`] from it.

use bevy::prelude::*;

use super::rig::app;
use crate::menus::hud::HudRoot;
use crate::ui::{OverWorld, theme};

/// Returns each offset of `node` from an edge that puts it on that edge: set in pixels, above
/// zero and closer than the largest step of the spacing scale.
fn on_edges(node: &Node) -> Vec<f32> {
    let sides = [node.left, node.right, node.top, node.bottom];
    let near = sides.into_iter().filter_map(|side| match side {
        Val::Px(pixels) if pixels > 0.0 && pixels < theme::S6 => Some(pixels),
        _ => None,
    });
    near.collect()
}

/// Every element of the HUD and every other root over the world that shows and stands on an
/// edge stands on the HUD edge line. The frame rate and the debug overlay, hidden until asked
/// for, keep their own corners.
#[test]
fn every_hud_element_on_an_edge_shares_its_line() {
    let mut app = app("edges");
    (0..4).for_each(|_| app.update());
    let world = app.world_mut();
    let mut roots = world.query_filtered::<Entity, With<HudRoot>>();
    let root = roots.single(world).expect("one HUD");
    let mut placed: Vec<Entity> = world.get::<Children>(root).map_or(vec![], |c| c.to_vec());
    let mut others = world.query_filtered::<Entity, (With<OverWorld>, Without<HudRoot>)>();
    placed.extend(others.iter(world));
    let mut seen = 0;
    for entity in placed {
        let hidden = world.get::<Visibility>(entity) == Some(&Visibility::Hidden);
        let Some(node) = world.get::<Node>(entity).filter(|_| !hidden) else {
            continue;
        };
        for offset in on_edges(node) {
            assert_eq!(
                offset,
                theme::HUD_EDGE,
                "{entity:?} stands {offset} px in: {node:?}"
            );
            seen += 1;
        }
    }
    assert!(seen >= 6, "only {seen} edges");
}
