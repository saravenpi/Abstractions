//! Test rig: finds the rows whose words do not stand on one baseline.
//!
//! The model is the one of `ui::role`: a text box is one line of its role high and its
//! baseline is where the text engine puts it, from the rise and the fall of the font. A text
//! made without a role is counted the same way from its own size and line height. Padding
//! moves the words of a text inside its box and a margin moves the box. A row that centres its
//! pieces puts the middles of their boxes on one line, and a box in it passes the line on to
//! what it centres in turn.

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, LineHeight};

use super::icon::ICON_FONT;
use super::role::baseline;
use super::style::Look;

/// Pixels the baselines of two texts of one line may be apart.
pub const APART: f32 = 0.5;

/// Returns the pixels of `value`, nothing when it is not set in pixels.
fn pixels(value: Val) -> f32 {
    match value {
        Val::Px(pixels) => pixels,
        _ => 0.0,
    }
}

/// Returns where the baseline of the text `entity` is in its outer box, margins included: how
/// far under its top, and how far over its bottom. Nothing for an icon, which is a picture.
fn stand(world: &World, entity: Entity) -> Option<(f32, f32)> {
    world.get::<Text>(entity)?;
    let font = world.get::<TextFont>(entity)?;
    let FontSize::Px(size) = font.font_size else {
        return None;
    };
    if font.font == FontSource::Handle(ICON_FONT) {
        return None;
    }
    let line = match world.get::<LineHeight>(entity).copied().unwrap_or_default() {
        LineHeight::Px(line) => line,
        LineHeight::RelativeToFont(share) => share * size,
    };
    let under_top = baseline(size, line, 1.0);
    let node = world.get::<Node>(entity).cloned().unwrap_or_default();
    let above = pixels(node.margin.top) + pixels(node.padding.top) + under_top;
    let under = line - under_top + pixels(node.padding.bottom) + pixels(node.margin.bottom);
    Some((above, under))
}

/// Returns the children of `entity` that the layout places one after the other.
fn flow(world: &World, entity: Entity) -> Vec<Entity> {
    let placed = |child: &Entity| {
        world.get::<Node>(*child).is_some_and(|node| {
            node.position_type != PositionType::Absolute && node.display != Display::None
        })
    };
    world
        .get::<Children>(entity)
        .map(|children| children.into_iter().copied().filter(placed).collect())
        .unwrap_or_default()
}

/// Returns how far under the middle of a centred row the baseline of each text `entity` puts
/// on its line is. A plain box passes its line on, leaning by its own padding; a control is a
/// box of its own, and a column of several things is several lines.
fn under_middle(world: &World, entity: Entity) -> Vec<f32> {
    let Some(node) = world.get::<Node>(entity) else {
        return Vec::new();
    };
    if let Some((above, under)) = stand(world, entity) {
        return vec![(above - under) / 2.0];
    }
    let kids = flow(world, entity);
    let column = matches!(
        node.flex_direction,
        FlexDirection::Column | FlexDirection::ColumnReverse
    );
    let stacked = column && kids.len() > 1;
    if stacked || world.get::<Look>(entity).is_some() {
        return Vec::new();
    }
    let lean = pixels(node.padding.top) - pixels(node.padding.bottom);
    let passed = kids.iter().flat_map(|kid| under_middle(world, *kid));
    passed.map(|under| under + lean / 2.0).collect()
}

/// Returns where the baseline of each text among `kids` is, from the bottom of the row when
/// `bottoms`, from its top otherwise.
fn from_edge(world: &World, kids: &[Entity], bottoms: bool) -> Vec<f32> {
    let texts = kids.iter().filter_map(|kid| stand(world, *kid));
    texts
        .map(|(above, under)| if bottoms { -under } else { above })
        .collect()
}

/// Returns where the baseline of each text on the line of the row `row` is, all from one
/// mark of the row: its middle when it centres its children, their bottoms when it puts them
/// at its end, their tops otherwise. Only a centred row is followed into its boxes.
fn stands(world: &World, row: Entity) -> Vec<f32> {
    let Some(node) = world.get::<Node>(row) else {
        return Vec::new();
    };
    let column = matches!(
        node.flex_direction,
        FlexDirection::Column | FlexDirection::ColumnReverse
    );
    if column || node.display != Display::Flex {
        return Vec::new();
    }
    let kids = flow(world, row);
    if node.align_items == AlignItems::Center {
        let passed = kids.iter().flat_map(|kid| under_middle(world, *kid));
        return passed.collect();
    }
    let bottoms = matches!(node.align_items, AlignItems::FlexEnd | AlignItems::End);
    from_edge(world, &kids, bottoms)
}

/// Returns the words under `entity`, for the message of a failed test.
fn said(world: &World, entity: Entity) -> String {
    let own = world.get::<Text>(entity).map(|text| text.0.clone());
    let kids = world.get::<Children>(entity);
    let under = kids
        .into_iter()
        .flat_map(|kids| kids.into_iter())
        .map(|kid| said(world, *kid));
    let all: Vec<String> = own.into_iter().chain(under).collect();
    all.join(" | ")
}

/// Returns one line for each row of `nodes` whose words stand more than [`APART`] pixels from
/// one baseline: texts of different roles in a row that is not a `ui::line`, or a text that a
/// box holds off the middle of its line.
pub fn off_baseline(world: &World, nodes: &[Entity]) -> Vec<String> {
    let mut found = Vec::new();
    for row in nodes {
        let stands = stands(world, *row);
        let low = stands.iter().copied().fold(f32::INFINITY, f32::min);
        let high = stands.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if high - low > APART {
            let words = said(world, *row);
            found.push(format!(
                "{row}: baselines {:.1} px apart in [{words}]",
                high - low
            ));
        }
    }
    found
}
