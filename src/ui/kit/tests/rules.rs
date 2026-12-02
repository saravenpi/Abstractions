//! The design rules, held on every component of the kit: spacing on the scale, sizes on the 4
//! pixel grid, corners rounded by a radius token, buttons pill-shaped, and no border, outline
//! or shadow, and the words of one line on one baseline. The colours and the type sizes are held
//! in `tokens.rs`.

use bevy::prelude::*;
use bevy::ui::{BoxShadow, Outline};

use super::all::everything;
use super::app;
use crate::ui::{Filled, Look, Primary, Role, Skin, off_baseline, theme};

/// The corner radii a node may have: none for what stays square, and the four tokens.
const RADII: [f32; 5] = [
    0.0,
    theme::RADIUS_S,
    theme::RADIUS_M,
    theme::RADIUS_L,
    theme::RADIUS_PILL,
];

/// The spacing scale, with nothing.
const SCALE: [f32; 7] = [0.0, 4.0, 8.0, 16.0, 24.0, 32.0, 48.0];

/// Whether a padding, a margin or a gap is nothing or a step of the spacing scale.
fn spaced(value: Val) -> bool {
    match value {
        Val::Auto => true,
        Val::Px(pixels) => SCALE.contains(&pixels),
        _ => false,
    }
}

/// Whether a position or a size is left to the layout, a share, or a whole number of 4 pixels.
fn on_grid(value: Val) -> bool {
    match value {
        Val::Auto | Val::Percent(_) | Val::Vw(_) | Val::Vh(_) => true,
        Val::Px(pixels) => pixels % 4.0 == 0.0,
        _ => false,
    }
}

/// Returns the one circular radius the four corners of `node` share, if they share one. A
/// corner made from one length, as `BorderRadius::all(px(r))` makes it, is circular with its
/// vertical radius left `Auto`.
fn even(node: &Node) -> Option<Val> {
    let radius = node.border_radius;
    let corners = [radius.top_right, radius.bottom_right, radius.bottom_left];
    let first = radius.top_left;
    let same = corners.into_iter().all(|corner| corner == first);
    let circular = first.y == Val::Auto || first.y == first.x;
    (same && circular).then_some(first.x)
}

/// Every node of every component is on the spacing scale and the 4 pixel grid, its corners are
/// square or a radius token, and it has no border, no outline and no shadow. The space above
/// and under a text is its seat on the baseline of its line, which the font sets.
#[test]
fn every_component_is_on_the_scale_and_has_no_border() {
    let mut app = app();
    let found = everything(&mut app);
    assert!(found.len() > 120, "only {} nodes", found.len());
    for entity in found {
        let world = app.world();
        let Some(node) = world.get::<Node>(entity) else {
            continue;
        };
        let seated = world.get::<Role>(entity).is_some();
        let sides = |rect: UiRect| match seated {
            true => vec![rect.left, rect.right],
            false => vec![rect.left, rect.right, rect.top, rect.bottom],
        };
        let spaces = [sides(node.padding), sides(node.margin)].concat();
        assert!(spaces.into_iter().all(spaced), "{node:?}");
        assert!(spaced(node.row_gap) && spaced(node.column_gap), "{node:?}");
        let places = [node.left, node.right, node.top, node.bottom];
        let sizes = [node.width, node.height, node.min_width, node.min_height];
        assert!(places.into_iter().all(on_grid), "{node:?}");
        assert!(sizes.into_iter().all(on_grid), "{node:?}");
        let token = |radius: Val| RADII.iter().any(|token| radius == Val::Px(*token));
        assert!(even(node).is_some_and(token), "{node:?}");
        assert_eq!(node.border, UiRect::DEFAULT, "{node:?}");
        assert!(world.get::<Outline>(entity).is_none());
        assert!(world.get::<BoxShadow>(entity).is_none());
    }
}

/// Every button is a pill at least as high as a control, with a look and a fill, and only the
/// main action is primary.
#[test]
fn every_button_is_a_pill() {
    let mut app = app();
    let found = everything(&mut app);
    let (mut pills, mut primary) = (0, 0);
    for entity in found {
        let world = app.world();
        let Some(skin) = world.get::<Skin>(entity) else {
            continue;
        };
        let node = world.get::<Node>(entity).expect("a pill is a node");
        assert_eq!(even(node), Some(Val::Px(theme::RADIUS_PILL)));
        assert!(matches!(node.height, Val::Px(high) if high >= theme::ROW_HEIGHT));
        assert!(world.get::<BackgroundColor>(entity).is_some());
        assert!(world.get::<Look>(entity).is_some());
        let marked = world
            .get::<Primary>(entity)
            .is_some_and(|primary| primary.0);
        assert_eq!(marked, *skin == Skin::Primary);
        assert_eq!(world.get::<Filled>(entity).is_some(), skin.rests_on_glass());
        pills += 1;
        primary += usize::from(marked);
    }
    assert_eq!(pills, 15, "twelve skins, the large one and the two answers");
    assert_eq!(primary, 4, "three primary skins and the large one");
}

/// Every component holds the words of one line on one baseline: none centres texts of
/// different sizes side by side. The root of the rig is left out: it is a plain row of all the
/// components.
#[test]
fn every_component_keeps_its_words_on_one_baseline() {
    let mut app = app();
    let found = everything(&mut app);
    let said = off_baseline(app.world(), &found[1..]);
    assert!(said.is_empty(), "{said:#?}");
}
