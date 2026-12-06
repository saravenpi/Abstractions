//! The toasts as the player sees them: a column of chips at the right edge, above the line of the
//! hotbar and its prompt, oldest on top and newest at the foot. A chip is a rounded translucent
//! fill with no border, an icon, a title and at most one line of detail. A rare toast has a larger
//! icon and title. Its words carry the HUD shadow like every text of the HUD, since the fill lets
//! the world through. The chips are spawned once; a frame only moves opacities, and words are
//! rewritten only when they change.

use bevy::prelude::*;
use bevy::text::FontSize;

use super::hidden::Column;
use super::look::{Kind, colour, size, surface};
use super::stack::{Entry, Stack};
use super::time::{opacity, slide};
use super::tune::{BOTTOM, GAP, HEIGHT, PAD, TALLEST, VISIBLE, WIDTH};
use crate::settings::{Persistent, Settings};
use crate::ui::{ICON_FONT, Toast, Weight, theme};

/// Marks the chip of the stack at this place, counted from the top.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chip(pub usize);

/// Marks one text of a chip.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// The place of its chip, counted from the top.
    pub slot: usize,
    /// Which words it holds.
    pub kind: Kind,
    /// The stamp of the toast it was written for last.
    pub stamp: u32,
}

/// One text of the chip at `slot`, empty until a toast takes the chip. The icon is set in the
/// icon font and keeps its width.
fn piece(slot: usize, kind: Kind) -> impl Bundle {
    let font = TextFont::from_font_size(size(kind, Weight::Note));
    let (font, shrink) = match kind {
        Kind::Icon => (font.with_font(ICON_FONT), 0.0),
        _ => (font, 1.0),
    };
    (
        Piece {
            slot,
            kind,
            stamp: 0,
        },
        Text::new(""),
        font,
        TextColor(Color::NONE),
        Node {
            flex_shrink: shrink,
            ..default()
        },
    )
}

/// The box of a chip, hidden: a row that grows with its words up to the widest and the tallest
/// a toast gets, and is never squeezed by its neighbours.
fn shell(radius: BorderRadius) -> Node {
    Node {
        display: Display::None,
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::axes(px(PAD.0), px(PAD.1)),
        max_width: px(WIDTH),
        max_height: px(TALLEST),
        flex_shrink: 0.0,
        overflow: Overflow::clip(),
        border_radius: radius,
        ..default()
    }
}

/// The hidden chip at `slot`: its icon, then its title over its detail.
fn chip(slot: usize) -> impl Bundle {
    let (fill, radius) = surface();
    let words = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 1.0,
        min_width: px(0),
        ..default()
    };
    let lines = children![piece(slot, Kind::Title), piece(slot, Kind::Detail)];
    (
        Chip(slot),
        shell(radius),
        BackgroundColor(fill.with_alpha(0.0)),
        UiTransform::IDENTITY,
        children![piece(slot, Kind::Icon), (words, lines)],
    )
}

/// The stack of chips at the right edge, its foot above the hotbar and the prompt line. It is
/// never taller than `HEIGHT`: should three long toasts need more, the oldest is cut at the top.
pub fn layer() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            right: px(theme::HUD_EDGE),
            bottom: px(BOTTOM),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::FlexEnd,
            row_gap: px(GAP),
            max_height: px(HEIGHT),
            overflow: Overflow::clip_y(),
            ..default()
        },
        Column,
        Pickable::IGNORE,
        Children::spawn(SpawnIter((0..VISIBLE).map(chip))),
    )
}

/// The chips: their place, their box, their fill and how far they still slide.
type Chips<'w, 's> = Query<
    'w,
    's,
    (
        &'static Chip,
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut UiTransform,
    ),
    Without<Piece>,
>;

/// The texts of the chips: their words, their colour, their size and their box.
type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Piece,
        &'static mut Text,
        &'static mut TextColor,
        &'static mut TextFont,
        &'static mut Node,
    ),
    Without<Chip>,
>;

/// Writes the `kind` words of `toast` into its text, at the size of its weight. A toast without a
/// detail hides the line.
fn write(kind: Kind, toast: &Toast, (words, font, node): (&mut Text, &mut TextFont, &mut Node)) {
    font.font_size = FontSize::Px(size(kind, toast.weight));
    match kind {
        Kind::Icon => words.0 = toast.icon.glyph(),
        Kind::Title => words.0.clone_from(&toast.title),
        Kind::Detail => {
            node.display = [Display::None, Display::Flex][usize::from(toast.detail.is_some())];
            words.0.clear();
            words
                .0
                .push_str(toast.detail.as_deref().unwrap_or_default());
        }
    }
}

/// Shows a chip for each toast on screen, at its opacity and its slide, and hides the others.
fn frame(shown: &[Entry], calm: bool, chips: &mut Chips) {
    let (fill, _) = surface();
    for (chip, mut node, mut paint, mut shift) in chips {
        let entry = shown.get(chip.0);
        let display = [Display::None, Display::Flex][usize::from(entry.is_some())];
        if node.display != display {
            node.display = display;
        }
        let Some(entry) = entry else {
            continue;
        };
        let alpha = opacity(entry.age, entry.toast.weight);
        paint.set_if_neq(BackgroundColor(fill.with_alpha(fill.alpha() * alpha)));
        let moved = Val2::px(slide(entry.age, calm), 0.0);
        shift.set_if_neq(UiTransform::from_translation(moved));
    }
}

/// Draws the stack: each chip at the opacity of its toast, and the words of a toast when they
/// changed since the chip last wrote them. Reduce motion takes the slide away.
pub fn draw(
    stack: Res<Stack>,
    settings: Res<Persistent<Settings>>,
    mut chips: Chips,
    mut pieces: Pieces,
) {
    let shown = stack.shown();
    frame(shown, settings.gameplay.reduce_motion, &mut chips);
    for (mut piece, mut words, mut tint, mut font, mut node) in &mut pieces {
        let Some(entry) = shown.get(piece.slot) else {
            continue;
        };
        let tone = colour(piece.kind, entry.toast.weight);
        let alpha = tone.alpha() * opacity(entry.age, entry.toast.weight);
        tint.set_if_neq(TextColor(tone.with_alpha(alpha)));
        if piece.stamp != entry.stamp {
            piece.stamp = entry.stamp;
            write(
                piece.kind,
                &entry.toast,
                (&mut *words, &mut *font, &mut *node),
            );
        }
    }
}
