//! The coordinates line in the top left corner: latitude, longitude and height on a planet,
//! such as `12.4° N  103.2° E  245 m`, with no panel behind it. It shows only in the ship in the
//! air of a planet.

use std::fmt::Write;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::context::{Element, Where};
use super::fade::gate;
use super::minimap::Reader;
use super::units::height;
use crate::ui::units::fixed;
use crate::ui::{Role, text, theme};

/// Marks the text of the coordinates line.
#[derive(Component)]
pub(super) struct Coords;

/// The top-left corner of the screen: the coordinates line over the climate line over who is
/// talking, as far from the edges as the minimap is in the top-right corner. Its text starts at
/// the edge margin.
pub(super) fn corner() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            top: px(theme::HUD_EDGE),
            left: px(theme::HUD_EDGE),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            ..default()
        },
        Pickable::IGNORE,
        children![line(), super::climate::line(), super::talk::list()],
    )
}

/// The coordinates line, hidden until there is something to say.
fn line() -> impl Bundle {
    (
        Coords,
        gate(Element::Coords),
        Node {
            display: Display::None,
            ..default()
        },
        text("", Role::Small, theme::TEXT),
        TextLayout::no_wrap(),
    )
}

/// Returns the latitude and the longitude in degrees of the planet-fixed direction `dir`,
/// north and east positive: the inverse of `computer::season::direction`.
pub(super) fn latlon(dir: DVec3) -> (f64, f64) {
    let dir = dir.normalize();
    let lat = dir.y.clamp(-1.0, 1.0).asin();
    let lon = (-dir.z).atan2(dir.x);
    (lat.to_degrees(), lon.to_degrees())
}

/// Writes the place `at`, in metres from the centre of a planet of `radius` metres, into
/// `out` as latitude, longitude and height above the sea.
pub(super) fn ground(out: &mut String, at: DVec3, radius: f64) {
    let (lat, lon) = latlon(at);
    let north = if lat < 0.0 { 'S' } else { 'N' };
    let east = if lon < 0.0 { 'W' } else { 'E' };
    let rise = height(at.length() - radius);
    let _ = write!(
        out,
        "{}° {north}  {}° {east}  {rise}",
        fixed(lat.abs(), 1),
        fixed(lon.abs(), 1)
    );
}

/// Writes the coordinates of the player on a planet, and takes the line out of the corner off
/// one and where `context::shown` does not show it, so the climate line under it moves up.
pub(super) fn update(
    reader: Reader,
    now: Res<Where>,
    mut words: Local<String>,
    mut lines: Query<(&mut Node, &mut Text), With<Coords>>,
) {
    words.clear();
    let place = reader.pose().zip(reader.globe());
    if let Some((pose, globe)) = place.filter(|_| now.has(Element::Coords)) {
        ground(&mut words, pose.at, globe.radius());
    }
    let display = [Display::None, Display::Flex][usize::from(!words.is_empty())];
    for (mut node, mut text) in &mut lines {
        if node.display != display {
            node.display = display;
        }
        if text.0 != *words {
            text.0.clone_from(&words);
        }
    }
}
