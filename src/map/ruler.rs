//! The scale of the flat map of a planet: a bar and the length it stands for, on the line under
//! the map. A chart of far things has its distance rings instead, and the diagram of a system
//! is not to scale. Every level is drawn with north up.

use std::f64::consts::TAU;

use bevy::prelude::*;

use super::known::Known;
use super::level::Level;
use super::screen::Scope;
use super::surface::Surface;
use crate::computer::scale_bar;
use crate::ui::units::distance;
use crate::ui::{Role, label, theme};
use crate::universe::Universe;

/// Marks the bar of the scale.
#[derive(Component)]
pub struct ScaleBar;

/// Marks the length the bar of the scale stands for.
#[derive(Component)]
pub struct ScaleText;

/// What the scale says where a level has none.
pub const NO_SCALE: &str = "Not to scale";

/// The scale: a bar and its length in words, on one line.
pub fn scale() -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        flex_shrink: 0.0,
        ..default()
    };
    let bar = Node {
        width: px(0),
        height: px(theme::S1),
        ..default()
    };
    (
        row,
        children![
            (ScaleBar, bar, BackgroundColor(theme::TEXT)),
            (ScaleText, label(NO_SCALE, Role::Small, theme::TEXT)),
        ],
    )
}

/// Returns the metres one pixel of the map stands for along the equator of a planet `radius`
/// metres in radius shown at `zoom`, on a map `side` pixels high. Nothing while the map has
/// no size.
pub fn per_pixel(zoom: f32, side: f32, radius: f64) -> Option<f64> {
    (side > 0.0 && radius > 0.0).then(|| TAU * radius / (f64::from(zoom) * f64::from(side)))
}

/// The words and the bar of the scale.
type Scale<'w, 's> = (
    Query<'w, 's, &'static mut Node, With<ScaleBar>>,
    Query<'w, 's, &'static mut Text, With<ScaleText>>,
    Query<'w, 's, (), Added<ScaleText>>,
);

/// Writes the scale of the planet shown when it changed or the screen was just spawned, and
/// says a chart has none. A screen opened again starts from the words it is spawned with, so
/// an unchanged scale is written again.
pub(super) fn ruler(
    (level, scope, surface): (Res<Level>, Res<Scope>, Res<Surface>),
    universe: Option<Res<Universe>>,
    (mut bars, mut texts, fresh): Scale,
    (mut known, mut last): (Local<Known>, Local<Option<Option<f64>>>),
) {
    let radius = match (*level, universe.as_ref()) {
        (Level::Planet(body), Some(universe)) => {
            known.keep(universe);
            known.of(universe, body).1
        }
        _ => 0.0,
    };
    let per = per_pixel(surface.lens.zoom, scope.view.y, radius);
    if *last == Some(per) && fresh.is_empty() {
        return;
    }
    *last = Some(per);
    let (pixels, words) = match per.map(scale_bar) {
        Some((pixels, metres)) => (pixels, distance(metres)),
        None => (0.0, NO_SCALE.to_string()),
    };
    for mut bar in &mut bars {
        bar.width = px(pixels);
    }
    for mut text in &mut texts {
        text.set_if_neq(Text(words.clone()));
    }
}

#[cfg(test)]
#[path = "ruler_tests.rs"]
mod tests;
