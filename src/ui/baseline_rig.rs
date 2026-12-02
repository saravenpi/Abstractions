//! Test rig: finds the rows whose words do not stand on one baseline.
//!
//! The model comes from the font file and from how Bevy lays a text out. A text box is 1.2
//! sizes high. Undefined Medium rises 1.1 sizes and falls 0.3, more than the box, so the
//! layout puts its baseline one size under the top of the box: 0.4 of the size under the
//! middle and 0.2 of the size above the bottom. Padding on a text moves its words inside its
//! box. A row that aligns on the baseline aligns the bottoms of its text boxes, because the
//! layout knows no other baseline of a text.

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};

use super::icon::ICON_FONT;
use super::style::Look;

/// Pixels the baselines of two texts of one line may be apart.
pub const APART: f32 = 1.0;

/// Share of its size the baseline of a text is under the middle of its box.
pub const UNDER_MIDDLE: f32 = 0.4;

/// Share of its size the baseline of a text is above the bottom of its box.
pub const ABOVE_BOTTOM: f32 = 0.2;

/// Returns the pixels of `value`, nothing when it is not set in pixels.
fn pixels(value: Val) -> f32 {
    match value {
        Val::Px(pixels) => pixels,
        _ => 0.0,
    }
}

/// Returns the size of `entity` when it is a text in words: an icon is a picture.
fn size(world: &World, entity: Entity) -> Option<f32> {
    world.get::<Text>(entity)?;
    let font = world.get::<TextFont>(entity)?;
    let FontSize::Px(size) = font.font_size else {
        return None;
    };
    (font.font != FontSource::Handle(ICON_FONT)).then_some(size)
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
/// on its line is. A plain box passes its line on; a control is a box of its own, a column of
/// several things is several lines, and a row on the baseline stands as its largest text does.
fn under_middle(world: &World, entity: Entity) -> Vec<f32> {
    let Some(node) = world.get::<Node>(entity) else {
        return Vec::new();
    };
    if let Some(size) = size(world, entity) {
        let lean = pixels(node.padding.top) - pixels(node.padding.bottom);
        return vec![UNDER_MIDDLE * size + lean / 2.0];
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
    if node.align_items == AlignItems::Baseline {
        let sizes = kids.iter().filter_map(|kid| size(world, *kid));
        let largest = sizes.reduce(f32::max);
        return largest
            .map(|size| UNDER_MIDDLE * size)
            .into_iter()
            .collect();
    }
    let passed = kids.iter().flat_map(|kid| under_middle(world, *kid));
    passed.collect()
}

/// Returns where the baseline of each text among `kids` is, from the bottom of its box when
/// `bottoms`, from its top otherwise.
fn from_edge(world: &World, kids: &[Entity], bottoms: bool) -> Vec<f32> {
    let texts = kids
        .iter()
        .filter_map(|kid| Some((*kid, size(world, *kid)?)));
    texts
        .map(|(kid, size)| {
            let padding = world.get::<Node>(kid).map(|node| node.padding);
            let padding = padding.unwrap_or_default();
            if bottoms {
                -ABOVE_BOTTOM * size - pixels(padding.bottom)
            } else {
                size + pixels(padding.top)
            }
        })
        .collect()
}

/// Returns where the baseline of each text on the line of the row `row` is, all from one
/// mark of the row: its middle when it centres its children, their bottoms when it aligns
/// them on the baseline or at its end, their tops otherwise. Only a centred row is followed
/// into its boxes.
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
    let bottoms = matches!(
        node.align_items,
        AlignItems::Baseline | AlignItems::FlexEnd | AlignItems::End
    );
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
/// one baseline: texts of different sizes that the row centres, or a small text beside a
/// heading that nothing lifts.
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
