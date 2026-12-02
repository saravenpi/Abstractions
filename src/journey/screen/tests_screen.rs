//! Tests of the drawn screen: the page has its three zones, every node is drawn once and one is
//! selected, nothing has a border or a rounded corner, the texts are on the type scale, the
//! picture slides when panned, and a first visit is met with words.

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use bevy::ui::RelativeCursorPosition;

use super::canvas::Cell;
use super::page::{Close, Picture, spawn};
use super::paint::{Content, Tally, offset, redraw, slide};
use super::{Pan, View};
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::journey::tree;
use crate::ui::{EmptyState, ICON_FONT, Legend, Page, Selected, Zone, theme};

/// Returns an app with the page spawned and drawn once, for an empty journey.
fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Progress>()
        .init_resource::<View>()
        .init_resource::<Pan>()
        .add_systems(Startup, |mut commands: Commands| spawn(&mut commands))
        .add_systems(
            Update,
            (
                redraw.run_if(resource_changed::<View>.or_else(resource_changed::<Progress>)),
                slide.run_if(resource_changed::<Pan>),
            )
                .chain(),
        );
    app.update();
    app
}

/// Returns how many entities of `app` carry the component `C`.
fn count<C: Component>(app: &mut App) -> usize {
    let mut found = app.world_mut().query_filtered::<(), With<C>>();
    found.iter(app.world()).count()
}

/// The page follows the skeleton of every full screen: one page, a heading, a content and a
/// footer zone, a close action, a legend of keys, and a frame the pointer is read in.
#[test]
fn the_page_has_its_three_zones() {
    let mut app = app();
    assert_eq!(count::<Page>(&mut app), 1);
    assert_eq!(count::<Zone>(&mut app), 3);
    assert_eq!(
        (count::<Close>(&mut app), count::<Legend>(&mut app)),
        (1, 1)
    );
    let mut frames = app
        .world_mut()
        .query_filtered::<(), (With<Picture>, With<RelativeCursorPosition>)>();
    assert_eq!(frames.iter(app.world()).count(), 1);
    let mut tally = app.world_mut().query_filtered::<&Text, With<Tally>>();
    let said = tally.single(app.world()).expect("one count").0.clone();
    assert_eq!(said, format!("0 of {}", tree::len()));
}

/// Every node of the tree is drawn once, one of them is selected, and drawing again after a
/// change leaves no cell behind.
#[test]
fn every_node_is_drawn_once() {
    let mut app = app();
    for selected in [0, 7, 3] {
        app.world_mut().resource_mut::<View>().selected = selected;
        app.update();
        let mut cells = app.world_mut().query::<(&Cell, &Selected)>();
        let mut drawn: Vec<(usize, bool)> = cells
            .iter(app.world())
            .map(|(cell, chosen)| (cell.0, chosen.0))
            .collect();
        drawn.sort();
        let wanted: Vec<(usize, bool)> = (0..tree::len()).map(|at| (at, at == selected)).collect();
        assert_eq!(drawn, wanted);
    }
}

/// Nothing on the screen has a border, an outline or a rounded corner: states and selection
/// are told by fill.
#[test]
fn nothing_has_a_border() {
    let mut app = app();
    assert_eq!(count::<Outline>(&mut app), 0);
    assert_eq!(count::<BorderColor>(&mut app), 0);
    assert_eq!(count::<BoxShadow>(&mut app), 0);
    let mut nodes = app.world_mut().query::<&Node>();
    for node in nodes.iter(app.world()) {
        assert_eq!(node.border, UiRect::DEFAULT);
        assert_eq!(node.border_radius, BorderRadius::ZERO);
    }
}

/// Every text is on the type scale, and the screen shows three sizes at most: the heading, the
/// name of the selected node, and small text.
#[test]
fn every_text_is_on_the_type_scale() {
    let mut app = app();
    let mut fonts = app.world_mut().query::<&TextFont>();
    let mut sizes: Vec<f32> = Vec::new();
    for font in fonts.iter(app.world()) {
        let FontSize::Px(size) = font.font_size else {
            panic!("a text is not sized in pixels");
        };
        if font.font != FontSource::Handle(ICON_FONT) && !sizes.contains(&size) {
            sizes.push(size);
        }
    }
    let scale = [theme::FONT_SMALL, theme::FONT_BODY, theme::FONT_HEADING];
    assert!(sizes.iter().all(|size| scale.contains(size)), "{sizes:?}");
    assert!(sizes.len() <= 3, "{sizes:?}");
}

/// Panning slides the picture to where the pan puts it, without drawing it again.
#[test]
fn panning_slides_the_picture() {
    let mut app = app();
    let mut content = app
        .world_mut()
        .query_filtered::<(Entity, &Node), With<Content>>();
    let (before, _) = content.single(app.world()).expect("one picture");
    app.world_mut().resource_mut::<Pan>().0 = Vec2::new(300.0, 120.0);
    app.update();
    let (after, node) = content.single(app.world()).expect("one picture");
    let at = offset(Vec2::new(300.0, 120.0), 1.0);
    assert_eq!(after, before, "the picture was drawn again");
    assert_eq!((node.left, node.top), (px(at.x), px(at.y)));
}

/// A first visit is met with words that say where to start; once something is done the
/// counts of the four branches take their place.
#[test]
fn a_first_visit_is_met_with_words() {
    let mut app = app();
    assert_eq!(count::<EmptyState>(&mut app), 1);
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress.done.insert("hold_tool".to_string());
    progress.raise(Deed::Held, 1);
    app.update();
    assert_eq!(count::<EmptyState>(&mut app), 0);
    let mut tally = app.world_mut().query_filtered::<&Text, With<Tally>>();
    let said = tally.single(app.world()).expect("one count").0.clone();
    assert_eq!(said, format!("1 of {}", tree::len()));
}
