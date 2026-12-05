//! Tests of the drawn screen, read from its nodes: the page has its three zones, only the list
//! of the shelf and the middle of the panel scroll, the panel and the goal are under no scrolled
//! node, the actions are pinned at the bottom of the panel, nothing has a border, the texts are
//! on the type scale, and the goal names the current step or says the quests are over.

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use bevy::ui::OverflowAxis;

use super::page::{Close, Holder, Tally};
use super::rig::{app, count, holder, line_up, texts};
use super::shape::SHELF;
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};
use crate::ui::{EmptyState, ICON_FONT, Legend, Page, Role, Scroller, Zone};

/// The page follows the skeleton of every full screen: one page, a heading, a content and a
/// footer zone, a close action, no legend of keys, and the count of the tree in the heading.
#[test]
fn the_page_has_its_three_zones() {
    let mut app = app(Progress::default());
    assert_eq!(count::<Page>(&mut app), 1);
    assert_eq!(count::<Zone>(&mut app), 3);
    assert_eq!(
        (count::<Close>(&mut app), count::<Legend>(&mut app)),
        (1, 0)
    );
    let mut tally = app.world_mut().query_filtered::<&Text, With<Tally>>();
    let said = tally.single(app.world()).expect("one count").0.clone();
    assert_eq!(said, format!("0 of {}", tree::len()));
}

/// The list scrolls on its own, vertically, inside a shelf of the shelf width that clips it and
/// does not scroll. The goal, the name of the entry and the actions are under no scrolling
/// column and not under the list, so they stay in view; the middle of the panel scrolls on its
/// own, beside the list and not inside it.
#[test]
fn only_the_list_and_the_middle_of_the_panel_scroll() {
    let mut app = app(Progress::default());
    let list = holder(&mut app, Holder::List);
    let world = app.world();
    assert!(world.get::<Scroller>(list).is_some());
    assert_eq!(
        world.get::<Node>(list).unwrap().overflow.y,
        OverflowAxis::Scroll
    );
    let chain = line_up(world, list);
    let wide = |e: &&Entity| world.get::<Node>(**e).is_some_and(|n| n.width == px(SHELF));
    let shelf = world
        .get::<Node>(*chain.iter().find(wide).expect("the shelf"))
        .unwrap();
    assert_eq!(
        (shelf.overflow, shelf.min_height),
        (Overflow::clip(), px(0))
    );
    let fixed = [Holder::Goal, Holder::Head, Holder::Foot].map(|which| holder(&mut app, which));
    let world = app.world();
    for held in fixed {
        let chain = line_up(world, held);
        assert!(chain.iter().all(|e| world.get::<Scroller>(*e).is_none()));
        assert!(!chain.contains(&list));
        assert_eq!(world.get::<Node>(held).unwrap().flex_shrink, 0.0);
    }
    let body = holder(&mut app, Holder::Body);
    let world = app.world();
    assert!(world.get::<Scroller>(body).is_some() && !line_up(world, body).contains(&list));
}

/// The actions are the last thing of the panel, under the part that scrolls, which takes the
/// room left; the panel clips what it holds and may shrink to the page, so they are never
/// pushed out of it.
#[test]
fn the_actions_are_pinned_at_the_bottom_of_the_panel() {
    let mut app = app(Progress::default());
    let (foot, body) = (
        holder(&mut app, Holder::Foot),
        holder(&mut app, Holder::Body),
    );
    let world = app.world();
    let panel = world.get::<ChildOf>(foot).expect("the panel").parent();
    let kids: Vec<Entity> = world.get::<Children>(panel).unwrap().to_vec();
    assert_eq!(kids.last(), Some(&foot));
    let area = world.get::<ChildOf>(body).unwrap().parent();
    assert_eq!(kids.get(1), Some(&area));
    let room = world.get::<Node>(area).unwrap();
    assert!(room.flex_grow > 0.0 && room.min_height == px(0));
    let panel = world.get::<Node>(panel).unwrap();
    assert_eq!(panel.overflow, Overflow::clip());
    assert_eq!((panel.min_width, panel.min_height), (px(0), px(0)));
}

/// Nothing on the screen has a border, an outline or a shadow: states and the choice are told
/// by fill. Every node carries a `BorderColor`, which Bevy requires, so it must stay the clear
/// default.
#[test]
fn nothing_has_a_border() {
    let mut app = app(Progress::default());
    assert_eq!(count::<Outline>(&mut app), 0);
    assert_eq!(count::<BoxShadow>(&mut app), 0);
    let mut nodes = app.world_mut().query::<(&Node, &BorderColor)>();
    for (node, border) in nodes.iter(app.world()) {
        assert_eq!(node.border, UiRect::DEFAULT);
        assert_eq!(*border, BorderColor::DEFAULT);
    }
}

/// Every text is on the type scale, and the screen shows three sizes at most: the heading, the
/// names, and small text.
#[test]
fn every_text_is_on_the_type_scale() {
    let mut app = app(Progress::default());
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
    let scale = [Role::Small.size(), Role::Body.size(), Role::Heading.size()];
    assert!(sizes.iter().all(|size| scale.contains(size)), "{sizes:?}");
    assert!(sizes.len() <= 3, "{sizes:?}");
}

/// The goal names the current step and its place in the chain; once every step is skipped it
/// says, in words, that the quests are over.
#[test]
fn the_goal_names_the_current_step_or_says_why_there_is_none() {
    let mut app = app(Progress::default());
    let goal = holder(&mut app, Holder::Goal);
    let title = quest::title(&quest::CHAIN[0], &Progress::default());
    assert!(texts(app.world(), goal).contains(&title));
    assert_eq!(count::<EmptyState>(&mut app), 0);
    let mut progress = app.world_mut().resource_mut::<Progress>();
    for step in &quest::CHAIN {
        progress.skipped.insert(step.node.to_string());
    }
    app.update();
    assert_eq!(count::<EmptyState>(&mut app), 1);
    let goal = holder(&mut app, Holder::Goal);
    assert!(
        texts(app.world(), goal)
            .iter()
            .any(|said| said == "Quests done")
    );
}
