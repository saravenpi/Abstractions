//! The scale and north of the 3D view and of the flat map of a planet. The flat chart writes
//! its own scale; these views write theirs into the same words over the map, so every view
//! says how far a length of the map is and where north is.

use std::f64::consts::TAU;

use bevy::prelude::*;

use super::known::Known;
use super::level::Level;
use super::space::Orbit;
use super::surface::Surface;
use crate::computer::{MapView, NorthArrow, SIZE, ScaleBar, ScaleText, scale_bar};
use crate::ui::units::distance;
use crate::universe::Universe;

/// Returns the metres one pixel of the map stands for: at the focus of the 3D view, or along
/// the equator of a planet `radius` metres in radius shown at `zoom`, on a map `side` pixels
/// high. Nothing while the map has no size.
pub fn per_pixel(
    level: Level,
    (orbit, zoom): (&Orbit, f32),
    side: f32,
    radius: f64,
) -> Option<f64> {
    if side <= 0.0 {
        return None;
    }
    let side = f64::from(side);
    match level {
        Level::Chart => Some(orbit.eye.metres() * f64::from(SIZE) / side),
        Level::Planet(_) => Some(TAU * radius / (f64::from(zoom) * side)),
    }
}

/// Turns the arrow to north with the 3D view, and keeps it up on every flat map.
pub(super) fn north(
    (level, orbit): (Res<Level>, Res<Orbit>),
    mut arrows: Query<&mut UiTransform, With<NorthArrow>>,
) {
    let space = *level == Level::Chart && orbit.on;
    let angle = [0.0, orbit.eye.north()][usize::from(space)];
    let turn = UiTransform::from_rotation(Rot2::radians(angle));
    for mut arrow in &mut arrows {
        arrow.set_if_neq(turn);
    }
}

/// The words and the bar of the scale.
type Scale<'w, 's> = (
    Query<'w, 's, &'static mut Node, With<ScaleBar>>,
    Query<'w, 's, &'static mut Text, With<ScaleText>>,
);

/// What the scale is read from: the level, the camera of the 3D view, the map and the planet.
type Read<'w> = (
    Res<'w, Level>,
    Res<'w, Orbit>,
    Res<'w, MapView>,
    Res<'w, Surface>,
);

/// Writes the scale of the 3D view and of a planet when it changed. The flat chart keeps its
/// own scale.
pub(super) fn ruler(
    (level, orbit, view, surface): Read,
    universe: Option<Res<Universe>>,
    (mut bars, mut texts): Scale,
    mut known: Local<Known>,
    mut last: Local<Option<f64>>,
) {
    let radius = match (*level, universe.as_ref()) {
        (Level::Planet(body), Some(universe)) => {
            known.keep(universe);
            known.of(universe, body).1
        }
        _ => 0.0,
    };
    let shown = (*level == Level::Chart && orbit.on) || radius > 0.0;
    let per = per_pixel(*level, (&orbit, surface.lens.zoom), view.side, radius).filter(|_| shown);
    if per == *last {
        return;
    }
    *last = per;
    let Some((pixels, metres)) = per.map(scale_bar) else {
        return;
    };
    for mut bar in &mut bars {
        bar.width = px(pixels);
    }
    let words = distance(metres);
    for mut text in &mut texts {
        if text.0 != words {
            text.0.clone_from(&words);
        }
    }
}

#[cfg(test)]
#[path = "ruler_tests.rs"]
mod tests;
