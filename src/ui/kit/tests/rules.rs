//! The design rules, held on every component of the kit: spacing on the scale, sizes on the 4
//! pixel grid, corners rounded by a radius token, buttons pill-shaped, no border, outline or
//! shadow, three type sizes at most and every colour a token.

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui::{BoxShadow, Outline};

use super::{app, family};
use crate::ui::{
    BadgeTone, Icon, Question, Radius, Skin, Slider, Stepper, TextField, badge, busy, button,
    button_large, choice, dialog, glass_card, icon_button, key_button, list_row, on_scale,
    pill_colours, progress, round, search_field, slider, stat_card, stepper, tabs, text_field,
    theme, toggle,
};

/// The spacing scale, with nothing.
const SCALE: [f32; 7] = [0.0, 4.0, 8.0, 16.0, 24.0, 32.0, 48.0];

/// Spawns the buttons and the controls under `parent`.
fn controls(parent: &mut ChildSpawner) {
    let faces = || vec![(Some(Icon::Sun), "One".to_string()), (None, "Two".into())];
    for skin in [Skin::Primary, Skin::Glass, Skin::Ghost, Skin::Danger] {
        parent.spawn(button(0, Icon::Play, "Do", skin));
        parent.spawn(key_button(Icon::Play, "Do", "Enter", skin));
        parent.spawn(icon_button(Icon::Close, "Close", skin));
    }
    parent.spawn(button_large(0, None, "Play", Skin::Primary));
    parent.spawn(toggle(0, Icon::Eye, "Show", true));
    parent.spawn(stepper(0, None, "Quality", Stepper::range(2, 0, 4)));
    parent.spawn(slider(0, Icon::Volume, "Volume", Slider::at(0.4)));
    parent.spawn(choice(0, 1, faces()));
    parent.spawn(tabs(0, 0, faces()));
    parent.spawn(text_field(0, TextField::new("Name", 16)));
    parent.spawn(search_field(0, TextField::new("Search", 16)));
}

/// Spawns every component of the kit under one root and returns it with everything under it.
fn everything(app: &mut App) -> Vec<Entity> {
    let question = Question {
        title: "Delete?",
        reason: "It is lost.",
        confirm: "Delete",
        danger: true,
    };
    let root = app
        .world_mut()
        .spawn(Node::default())
        .with_children(|parent| {
            controls(parent);
            parent.spawn(list_row(0, Icon::Planet, ("World", "2 hours"), "Play"));
            parent.spawn(glass_card());
            parent.spawn(stat_card("Worlds", "12", "3 this week"));
            parent.spawn(progress(0.5));
            parent.spawn(busy());
            for tone in [BadgeTone::Neutral, BadgeTone::Accent, BadgeTone::Warn] {
                parent.spawn(badge("New", tone));
            }
            parent.spawn(badge("Lost", BadgeTone::Danger));
            parent.spawn(dialog(question, None));
        })
        .id();
    app.update();
    family(app.world(), root)
}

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

/// Every node of every component is on the spacing scale and the 4 pixel grid, its corners are
/// square or a radius token, and it has no border, no outline and no shadow.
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
        let sides = |rect: UiRect| [rect.left, rect.right, rect.top, rect.bottom];
        let spaces = [sides(node.padding), sides(node.margin)].concat();
        assert!(spaces.into_iter().all(spaced), "{node:?}");
        assert!(spaced(node.row_gap) && spaced(node.column_gap), "{node:?}");
        let places = [node.left, node.right, node.top, node.bottom];
        let sizes = [node.width, node.height, node.min_width, node.min_height];
        assert!(places.into_iter().all(on_grid), "{node:?}");
        assert!(sizes.into_iter().all(on_grid), "{node:?}");
        assert!(on_scale(node.border_radius), "{node:?}");
        assert_eq!(node.border, UiRect::DEFAULT, "{node:?}");
        assert!(world.get::<Outline>(entity).is_none());
        assert!(world.get::<BoxShadow>(entity).is_none());
    }
}

/// Every button is a pill at least as high as a control, and every one the keyboard reaches or
/// the pointer presses has a fill.
#[test]
fn every_button_is_a_pill() {
    let mut app = app();
    let found = everything(&mut app);
    let mut pills = 0;
    for entity in found {
        let world = app.world();
        if world.get::<Skin>(entity).is_none() {
            continue;
        }
        let node = world.get::<Node>(entity).expect("a pill is a node");
        assert_eq!(node.border_radius, round(Radius::Pill));
        assert!(matches!(node.height, Val::Px(high) if high >= theme::ROW_HEIGHT));
        assert!(world.get::<BackgroundColor>(entity).is_some());
        pills += 1;
    }
    assert_eq!(pills, 15, "twelve skins, the large one and the two answers");
}

/// The kit prints three sizes of text at most, each on the type scale, and every fill and text
/// colour is a token of the theme or a step of a pill.
#[test]
fn every_size_and_colour_is_a_token() {
    let mut app = app();
    let found = everything(&mut app);
    let mut tokens = [
        [Color::NONE, theme::TEXT, theme::TEXT_2, theme::TEXT_OFF],
        [theme::INK, theme::ACCENT, theme::WARN, theme::DANGER],
        [
            theme::GLASS,
            theme::GLASS_RAISED,
            theme::HOVER,
            theme::SELECT,
        ],
        [
            theme::HAIRLINE,
            theme::PANEL,
            theme::SCRIM,
            BadgeTone::Warn.colours().0,
        ],
    ]
    .concat();
    tokens.extend(pill_colours());
    let known = |colour: Color| {
        tokens
            .iter()
            .any(|token| token.to_srgba() == colour.to_srgba())
    };
    let mut sizes: Vec<f32> = Vec::new();
    for entity in found {
        let world = app.world();
        let fill = world.get::<BackgroundColor>(entity).map(|fill| fill.0);
        let tone = world.get::<TextColor>(entity).map(|tone| tone.0);
        assert!(fill.is_none_or(known), "fill {fill:?}");
        assert!(tone.is_none_or(known), "text {tone:?}");
        if let Some(FontSize::Px(size)) = world.get::<TextFont>(entity).map(|f| f.font_size) {
            sizes.push(size);
        }
    }
    sizes.sort_by(f32::total_cmp);
    sizes.dedup();
    let allowed = [theme::FONT_SMALL, theme::FONT_BODY, theme::ICON, 32.0];
    assert!(sizes.iter().all(|size| allowed.contains(size)), "{sizes:?}");
    assert!(
        sizes.len() <= 4,
        "three type sizes and the icon size: {sizes:?}"
    );
}

/// Every control the keyboard walks to is a focus stop, and a pointer button with a key is not.
#[test]
fn the_keyboard_reaches_every_control() {
    let mut app = app();
    let found = everything(&mut app);
    let world = app.world();
    let stops = found
        .iter()
        .filter(|entity| world.get::<TabIndex>(**entity).is_some())
        .count();
    assert_eq!(
        stops, 17,
        "5 buttons, 3 rows, 2 options, 2 tabs, 2 fields, 1 list row, 2 answers"
    );
}
