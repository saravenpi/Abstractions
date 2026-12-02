//! Tests of the drawn stack: a chip per toast on screen and none for the rest, the words and
//! sizes of each weight, the chip as a rounded fill with no border, and reduce motion.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy_persistent::StorageFormat;

use super::look::{Kind, colour, surface};
use super::stack::Stack;
use super::view::{Chip, Piece, draw, layer};
use crate::settings::{Persistent, Settings};
use crate::ui::{Icon, Role, Toast, Weight, motion, theme};

/// Returns an app that holds the chips and a stack showing `toasts`, each `age` seconds old, with
/// the reduce motion setting at `calm`.
fn app(tag: &str, toasts: &[Toast], (age, calm): (f32, bool)) -> App {
    let name = format!("abstractions-toasts-{tag}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let mut stored = Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(dir.join("settings.toml"))
        .default(Settings::default())
        .build()
        .unwrap();
    stored.gameplay.reduce_motion = calm;
    let mut stack = Stack::default();
    toasts.iter().for_each(|toast| stack.push(toast.clone()));
    stack.tick(0.0, true);
    stack.tick(age, true);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(stored)
        .insert_resource(stack);
    app.world_mut().spawn(layer());
    app.world_mut().run_system_once(draw).unwrap();
    app
}

/// Returns the text, its colour, its size and whether it shows, of the `kind` words of the chip
/// at `slot`.
fn piece(app: &mut App, slot: usize, kind: Kind) -> (String, Color, FontSize, bool) {
    let world = app.world_mut();
    let mut pieces = world.query::<(&Piece, &Text, &TextColor, &TextFont, &Node)>();
    let found = pieces
        .iter(world)
        .find(|(piece, ..)| piece.slot == slot && piece.kind == kind);
    let (_, text, tint, font, node) = found.expect("every chip has its three texts");
    let shown = node.display != Display::None;
    (text.0.clone(), tint.0, font.font_size, shown)
}

/// Returns the box, the fill and the slide of the chip at `slot`.
fn chip(app: &mut App, slot: usize) -> (Node, Color, UiTransform) {
    let world = app.world_mut();
    let mut chips = world.query::<(&Chip, &Node, &BackgroundColor, &UiTransform)>();
    let found = chips.iter(world).find(|(chip, ..)| chip.0 == slot);
    let (_, node, fill, shift) = found.expect("the stack has a chip per place");
    (node.clone(), fill.0, *shift)
}

/// One toast shows one chip with its icon and title, the line of detail hidden, and the other
/// chips stay hidden. The chip is a rounded translucent fill with no border.
#[test]
fn a_toast_shows_one_chip_with_its_words() {
    let toast = Toast::note(Icon::Pack, "Iron ore +3");
    let mut app = app("one", &[toast], (motion::TOAST_IN, false));
    let (node, fill, shift) = chip(&mut app, 0);
    let (panel, radius) = surface();
    assert_eq!(node.display, Display::Flex);
    assert_eq!(fill, panel);
    assert_eq!(node.border, Node::default().border);
    assert_eq!(node.border_radius, BorderRadius::all(px(radius)));
    assert!(radius > 0.0 && panel.alpha() < 1.0);
    assert_eq!(shift, UiTransform::IDENTITY);
    assert_eq!(chip(&mut app, 1).0.display, Display::None);
    assert_eq!(chip(&mut app, 2).0.display, Display::None);
    let (glyph, tint, size, _) = piece(&mut app, 0, Kind::Icon);
    assert_eq!(glyph, Icon::Pack.glyph());
    assert_eq!((tint, size), (theme::TEXT, FontSize::Px(theme::ICON_SMALL)));
    let (title, tint, size, shown) = piece(&mut app, 0, Kind::Title);
    assert_eq!(
        (title.as_str(), tint, shown),
        ("Iron ore +3", theme::TEXT, true)
    );
    assert_eq!(size, FontSize::Px(Role::Small.size()));
    assert!(!piece(&mut app, 0, Kind::Detail).3);
}

/// A rare toast has a larger icon and title than the others, and a warning is in the warning
/// colour with its detail under it.
#[test]
fn a_rare_toast_is_larger_and_a_warning_is_tinted() {
    let warn = Toast::note(Icon::Pack, "Pack full")
        .with_detail("Drop something")
        .weighing(Weight::Warn);
    let great = Toast::note(Icon::Planet, "Kepler 4 b").weighing(Weight::Great);
    let mut app = app("two", &[warn, great], (motion::TOAST_IN, false));
    let (title, tint, size, _) = piece(&mut app, 0, Kind::Title);
    assert_eq!((title.as_str(), tint), ("Pack full", theme::WARN));
    assert_eq!(size, FontSize::Px(Role::Small.size()));
    let (detail, tint, _, shown) = piece(&mut app, 0, Kind::Detail);
    assert_eq!((detail.as_str(), shown), ("Drop something", true));
    assert_eq!(tint, colour(Kind::Detail, Weight::Warn));
    assert_eq!(piece(&mut app, 0, Kind::Icon).1, theme::WARN);
    let (title, tint, size, _) = piece(&mut app, 1, Kind::Title);
    assert_eq!((title.as_str(), tint), ("Kepler 4 b", theme::TEXT));
    assert_eq!(size, FontSize::Px(Role::Body.size()));
    assert_eq!(piece(&mut app, 1, Kind::Icon).2, FontSize::Px(theme::ICON));
    assert!(Role::Body.size() > Role::Small.size() && theme::ICON > theme::ICON_SMALL);
}

/// A toast that enters is faint and slides in from the edge; with reduce motion it only fades.
#[test]
fn reduce_motion_keeps_the_fade_and_drops_the_slide() {
    let toast = Toast::note(Icon::Check, "Course set");
    let half = motion::TOAST_IN * 0.5;
    let mut moving = app("moving", std::slice::from_ref(&toast), (half, false));
    let (_, fill, shift) = chip(&mut moving, 0);
    assert!(fill.alpha() > 0.0 && fill.alpha() < surface().0.alpha());
    assert_ne!(shift, UiTransform::IDENTITY);
    let faint = piece(&mut moving, 0, Kind::Title).1.alpha();
    assert!(faint > 0.0 && faint < 1.0);
    let mut calm = app("calm", &[toast], (half, true));
    let (_, fill, shift) = chip(&mut calm, 0);
    assert_eq!(fill.alpha(), chip(&mut moving, 0).1.alpha());
    assert_eq!(shift, UiTransform::from_translation(Val2::px(0.0, 0.0)));
}
