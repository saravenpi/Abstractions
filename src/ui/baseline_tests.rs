//! The shared baseline: the rig tells a row whose words stand apart from one that holds them
//! on one line, the builders of `ui` pass it, and the font still has the metrics the rig
//! counts with.

use bevy::prelude::*;

use super::baseline_rig::{ABOVE_BOTTOM, UNDER_MIDDLE, off_baseline};
use super::font::UNDEFINED_OTF;
use super::font_rig::{be16, table};
use super::{
    Icon, Tone, icon, item_with, label, lifted, page_head, page_status, page_title, theme, words,
};

/// Height of a text box over the size of its text: the default line height of Bevy.
const BOX: f32 = 1.2;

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

/// Returns what the rig says of a row laid out by `row` that holds a text of `size` and a
/// small one on the node `small`.
fn told(row: Node, size: f32, small: Node) -> Vec<String> {
    let mut world = World::new();
    let texts = children![
        label("Continue", size, Tone::Plain),
        (label("Kolva", theme::FONT_SMALL, Tone::Muted), small),
    ];
    let root = world.spawn((row, texts)).id();
    off_baseline(&world, &family(&world, root))
}

/// A row that centres a body text and a small one, or starts both at its top, leaves them on
/// two baselines. The `words` row puts them on one, and two texts of one size are on one
/// anyway.
#[test]
fn words_of_two_sizes_stand_on_one_baseline() {
    let centred = Node {
        align_items: AlignItems::Center,
        ..default()
    };
    let body = theme::FONT_BODY;
    assert_eq!(told(centred.clone(), body, Node::default()).len(), 1);
    assert_eq!(told(Node::default(), body, Node::default()).len(), 1);
    assert!(told(words(), body, Node::default()).is_empty());
    assert!(told(centred, theme::FONT_SMALL, Node::default()).is_empty());
}

/// A small text beside a heading is too far from its baseline until it is lifted, and the
/// heading zone of a page lifts the status beside its title onto one baseline.
#[test]
fn a_small_text_beside_a_heading_is_lifted_to_one_baseline() {
    let heading = theme::FONT_HEADING;
    assert_eq!(told(words(), heading, Node::default()).len(), 1);
    assert!(told(words(), heading, lifted()).is_empty());
    let mut world = World::new();
    let head = page_head(children![page_title("Worlds"), page_status("3 worlds")]);
    let root = world.spawn(head).id();
    let said = off_baseline(&world, &family(&world, root));
    assert!(said.is_empty(), "{said:#?}");
}

/// The rig follows a centred row into its boxes: an entry that holds an icon and words of two
/// sizes is found, itself and the row in it, when the words are loose, and passes when a
/// `words` row holds them on one baseline.
#[test]
fn a_centred_entry_keeps_its_words_on_one_baseline() {
    let centred = || Node {
        align_items: AlignItems::Center,
        ..default()
    };
    let texts = || {
        children![
            label("Continue", theme::FONT_BODY, Tone::Plain),
            label("Kolva", theme::FONT_SMALL, Tone::Muted),
        ]
    };
    let mut world = World::new();
    let loose = world.spawn(item_with(0, (centred(), texts()))).id();
    assert_eq!(off_baseline(&world, &family(&world, loose)).len(), 2);
    let held = children![icon(Icon::Play, Tone::Plain), (words(), texts())];
    let held = world.spawn(item_with(0, (centred(), held))).id();
    let said = off_baseline(&world, &family(&world, held));
    assert!(said.is_empty(), "{said:#?}");
}

/// The font puts its baseline where the rig and the `words` row count it: one size under the
/// top of a text box, from its ascent and its descent set in the middle of the box. This is
/// what one baseline is worked out from.
#[test]
fn the_font_keeps_the_metrics_of_one_baseline() {
    let data = UNDEFINED_OTF;
    let units = be16(data, table(data, b"head") + 18) as f32;
    let metrics = table(data, b"hhea");
    let ascent = f32::from(be16(data, metrics + 4) as u16 as i16) / units;
    let descent = -f32::from(be16(data, metrics + 6) as u16 as i16) / units;
    let baseline = ascent + (BOX - ascent - descent) / 2.0;
    assert!((baseline - 1.0).abs() < 1e-3, "{baseline}");
    assert!((baseline - BOX / 2.0 - UNDER_MIDDLE).abs() < 1e-3);
    assert!((BOX - baseline - ABOVE_BOTTOM).abs() < 1e-3);
}
