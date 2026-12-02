//! Tests of the robot condition corner: a whole body shows nothing, a hurt one names its worst
//! part in words, the shield reads as a meter and a word, and the nodes keep the owner rules:
//! no border, no box, 16 pixel text, theme tokens only.

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};

use super::frame::{View, tone};
use super::robot_hud::{Piece, Words, widget};
use crate::condition::{Condition, PARTS, Part, Shield};
use crate::ui::{ICON_FONT, Role, theme};

/// Returns the view of `body` with no shield and no armor.
fn bare(body: &Condition) -> View {
    View::read(body, Shield::default(), None)
}

/// A shield of 920 joules at half charge, hit three seconds ago: not yet recharging.
const DRAINED: Shield = Shield {
    now: 460.0,
    max: 920.0,
    delay: 3.0,
};

/// A whole body shows nothing, with no shield or behind a full one.
#[test]
fn a_whole_body_shows_nothing() {
    let whole = Condition::default();
    assert!(!bare(&whole).shown());
    let full = Shield {
        now: 920.0,
        ..DRAINED
    };
    assert!(!View::read(&whole, full, None).shown());
    assert!(bare(&whole).worst_line().is_empty());
    assert!(bare(&whole).armor_line().is_empty());
}

/// A part that is hurt but over half shows the figure and names nothing: the fill says it. The
/// line names the worst part in words with its health once it is under half, and carries the
/// danger icon under a quarter.
#[test]
fn the_worst_part_is_named_in_words() {
    let mut body = Condition::default();
    body.hurt(Part::Torso, 240.0, true);
    let light = bare(&body);
    assert!(light.shown() && !light.named() && !light.alarm());
    assert!(light.worst_line().is_empty());
    body.hurt(Part::LegR, 480.0, true);
    let view = bare(&body);
    assert_eq!(view.worst_line(), "Right leg 40 %");
    assert!(view.named() && !view.alarm());
    body.hurt(Part::ArmL, 540.0, true);
    let view = bare(&body);
    assert_eq!(view.worst_line(), "Left arm 10 %");
    assert!(view.alarm());
    body.hurt(Part::Head, 900.0, true);
    assert_eq!(bare(&body).worst_line(), "Head 0 %");
}

/// A fill has the colour of its own health: plain over half, the warning colour under half and
/// the danger colour under a quarter. The words say the same, so colour is never alone.
#[test]
fn a_fill_has_the_colour_of_its_own_health() {
    assert_eq!(tone(1.0), theme::TEXT);
    assert_eq!(tone(0.5), theme::TEXT);
    assert_eq!(tone(0.4), theme::WARN);
    assert_eq!(tone(0.25), theme::WARN);
    assert_eq!(tone(0.1), theme::DANGER);
    assert_eq!(tone(0.0), theme::DANGER);
}

/// A drained shield shows the corner on a whole body, as a share and a word while it refills.
#[test]
fn the_shield_reads_as_a_share_and_a_word() {
    let whole = Condition::default();
    let hit = View::read(&whole, DRAINED, None);
    assert!(hit.shown());
    assert_eq!(hit.shield, Some(0.5));
    assert_eq!(hit.shield_line(), "");
    let filling = View::read(
        &whole,
        Shield {
            delay: 0.0,
            ..DRAINED
        },
        None,
    );
    assert_eq!(filling.shield_line(), "Recharging");
    let full = View::read(
        &whole,
        Shield {
            now: 919.8,
            delay: 0.0,
            ..DRAINED
        },
        None,
    );
    assert_eq!(full.shield, Some(1.0));
    assert_eq!(full.shield_line(), "");
    assert_eq!(bare(&whole).shield, None);
}

/// The corner and the instrument block are children of one column in the bottom-left corner,
/// laid out one under the other, with all ten body parts present.
#[test]
fn the_corner_sits_under_the_instruments() {
    use super::panel::Instruments;
    let mut world = World::new();
    let stack = world.spawn(super::stack()).id();
    let mut blocks = world.query_filtered::<(&ChildOf, &Node), With<Instruments>>();
    let (block_parent, block) = blocks.single(&world).expect("one instrument block");
    assert_eq!(block_parent.parent(), stack);
    assert_ne!(block.position_type, PositionType::Absolute);
    let mut pieces = world.query::<(&Piece, &ChildOf, &Node)>();
    let roots: Vec<_> = pieces
        .iter(&world)
        .filter(|(piece, ..)| **piece == Piece::Root)
        .collect();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].1.parent(), stack);
    assert_ne!(roots[0].2.position_type, PositionType::Absolute);
    let parts = pieces
        .iter(&world)
        .filter(|(piece, ..)| matches!(piece, Piece::Part(_)))
        .count();
    assert_eq!(parts, PARTS);
    let column = world.get::<Node>(stack).expect("the stack node");
    assert_eq!(world.get::<Children>(stack).map(|kids| kids.len()), Some(2));
    assert_eq!(column.flex_direction, FlexDirection::Column);
    assert_eq!(column.left, px(theme::EDGE));
    assert_eq!(column.bottom, px(theme::EDGE));
}

/// No node of the corner has a border, a padding or a rounded corner, every position and size
/// in pixels is on the 4 pixel grid, and every fill is a token: the faint track of a slot, the
/// hairline track of a meter, or `TEXT`. Nothing sits on a box.
#[test]
fn the_corner_has_no_border_and_no_box() {
    let mut world = World::new();
    world.spawn(widget());
    let on_grid = |value: Val| !matches!(value, Val::Px(pixels) if pixels % 4.0 != 0.0);
    let fills = [Color::NONE, theme::SLOT_FULL, theme::HAIRLINE, theme::TEXT];
    let mut nodes = world.query::<(&Node, &BackgroundColor, &BorderColor)>();
    for (node, fill, border) in nodes.iter(&world) {
        assert_eq!(node.border, UiRect::DEFAULT);
        assert_eq!(*border, BorderColor::DEFAULT);
        assert_eq!(node.padding, UiRect::DEFAULT);
        assert_eq!(node.border_radius, BorderRadius::ZERO);
        let places = [node.left, node.top, node.width, node.height];
        assert!(places.into_iter().all(on_grid), "{node:?}");
        assert!(fills.contains(&fill.0), "{:?}", fill.0);
    }
    let mut roots = world.query::<(&Piece, &BackgroundColor)>();
    let root = roots.iter(&world).find(|(piece, _)| **piece == Piece::Root);
    assert_eq!(root.map(|(_, fill)| fill.0), Some(Color::NONE));
}

/// Every text and icon of the corner is 16 pixels, every text is in `TEXT`, and the four lines that change are there:
/// the worst part, the shield, the stamina and the armor, in words.
#[test]
fn the_corner_writes_16_pixel_text_in_words() {
    let mut world = World::new();
    world.spawn(widget());
    let mut texts = world.query::<(&Text, &TextFont, &TextColor)>();
    let mut seen = 0;
    for (text, font, colour) in texts.iter(&world) {
        let FontSize::Px(size) = font.font_size else {
            panic!("{text:?} is not sized in pixels");
        };
        assert_eq!(size, Role::Small.size(), "{text:?}");
        if font.font != FontSource::Handle(ICON_FONT) {
            assert_eq!(colour.0, theme::TEXT, "{text:?}");
            seen += 1;
        }
    }
    assert_eq!(seen, 6);
    let mut words = world.query::<&Words>();
    let kinds: Vec<Words> = words.iter(&world).copied().collect();
    for kind in [Words::Worst, Words::Shield, Words::Stamina, Words::Armor] {
        assert!(kinds.contains(&kind), "{kind:?}");
    }
    let mut names = world.query::<&Text>();
    for name in ["Shield", "Stamina"] {
        assert!(names.iter(&world).any(|text| text.0 == name), "{name}");
    }
}
