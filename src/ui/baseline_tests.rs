//! The shared baseline: a line seats the texts spawned in it, and the rig tells a row whose
//! words stand apart from one that holds them. The metrics are held in `role_tests.rs`.

use bevy::prelude::*;

use super::baseline_rig::off_baseline;
use super::{
    Icon, Line, Role, Tone, icon, item_with, label, line, page_head, page_status, page_title,
};

/// Returns `root` and everything under it.
fn family(world: &World, root: Entity) -> Vec<Entity> {
    let mut found = vec![root];
    let mut at = 0;
    while at < found.len() {
        if let Some(children) = world.get::<Children>(found[at]) {
            found.extend(children.into_iter().copied());
        }
        at += 1;
    }
    found
}

/// Returns what the rig says of the row `row` that holds a text of `role` and a small one.
fn told(row: impl Bundle, role: Role) -> Vec<String> {
    let mut world = World::new();
    let texts = children![
        label("Continue", role, Tone::Plain),
        label("Kolva", Role::Small, Tone::Muted),
    ];
    let root = world.spawn((row, texts)).id();
    off_baseline(&world, &family(&world, root))
}

/// A text spawned in a line of a larger role is padded to its box, one of a smaller role
/// takes margins, and a text of the role of the line or outside any line is left alone. The
/// line centres its pieces whatever its node said.
#[test]
fn a_line_seats_the_texts_spawned_in_it() {
    let mut world = World::new();
    let texts = children![
        label("Worlds", Role::Heading, Tone::Plain),
        label("3 worlds", Role::Small, Tone::Muted),
        label("Kolva", Role::Title, Tone::Plain),
    ];
    let start = Node {
        align_items: AlignItems::FlexStart,
        ..default()
    };
    let row = world.spawn((Line(Role::Heading), start, texts)).id();
    assert_eq!(
        world.get::<Node>(row).unwrap().align_items,
        AlignItems::Center
    );
    assert_eq!(world.get::<Node>(row).unwrap().min_height, px(40));
    let kids = world.get::<Children>(row).unwrap();
    let kids: Vec<Entity> = kids.into_iter().copied().collect();
    let node = |kid: Entity| world.get::<Node>(kid).unwrap();
    assert_eq!(node(kids[0]).padding, UiRect::default());
    assert_eq!(
        (node(kids[1]).padding.top, node(kids[1]).padding.bottom),
        (px(14), px(2))
    );
    assert_eq!(
        (node(kids[2]).margin.top, node(kids[2]).margin.bottom),
        (px(-36), px(-4))
    );
    let loose = world.spawn(label("Kolva", Role::Small, Tone::Muted)).id();
    assert_eq!(world.get::<Node>(loose).unwrap().padding, UiRect::default());
}

/// A row that centres a body text and a small one, or starts both at its top, leaves them on
/// two baselines. A line puts them on one, and two texts of one role are on one anyway.
#[test]
fn words_of_two_roles_stand_on_one_baseline_in_a_line() {
    let centred = || Node {
        align_items: AlignItems::Center,
        ..default()
    };
    assert_eq!(told(centred(), Role::Body).len(), 1);
    assert_eq!(told(Node::default(), Role::Body).len(), 1);
    assert!(told(centred(), Role::Small).is_empty());
    for main in Role::ALL {
        for role in Role::ALL {
            let said = told(line(main), role);
            assert!(said.is_empty(), "{role:?} in {main:?}: {said:#?}");
        }
    }
}

/// The heading zone of a page is a line of heading text: the status beside the title stands
/// on its baseline.
#[test]
fn the_status_of_a_page_stands_on_the_baseline_of_its_title() {
    let mut world = World::new();
    let head = page_head(children![page_title("Worlds"), page_status("3 worlds")]);
    let root = world.spawn(head).id();
    let said = off_baseline(&world, &family(&world, root));
    assert!(said.is_empty(), "{said:#?}");
}

/// The rig follows a centred row into its boxes: an entry that holds an icon and words of two
/// roles in a plain centred row is found, itself and the row in it, and passes when the row
/// is a line.
#[test]
fn a_centred_entry_keeps_its_words_on_one_baseline() {
    let centred = Node {
        align_items: AlignItems::Center,
        ..default()
    };
    let texts = || {
        children![
            icon(Icon::Play, Tone::Plain),
            label("Continue", Role::Body, Tone::Plain),
            label("Kolva", Role::Small, Tone::Muted),
        ]
    };
    let mut world = World::new();
    let loose = world.spawn(item_with(0, (centred, texts()))).id();
    assert_eq!(off_baseline(&world, &family(&world, loose)).len(), 2);
    let held = world.spawn(item_with(0, (line(Role::Body), texts()))).id();
    let said = off_baseline(&world, &family(&world, held));
    assert!(said.is_empty(), "{said:#?}");
}
