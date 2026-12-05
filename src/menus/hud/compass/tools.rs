//! The tool markers: every tool of the pack that is out in the world where it came to rest, a
//! thrown spear in the ground or in an animal, named for the tool, on the compass, the minimap, the
//! map and over the world, until it is back in the pack. The cache a destroyed robot left is marked
//! the same way, as "Your gear", until the robot has taken all of it back.

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::craft::fall::{Cache, Left};
use crate::craft::{Out, Pack};
use crate::menus::{Marker, MarkerKind, MarkerPlace, Markers};
use crate::ui::theme;

/// Owner of the markers of the game itself.
const GAME: u32 = 0;

/// Returns the marker of the tool of `out`, where it last came to rest, or nothing while it has not
/// come to rest anywhere yet.
pub fn mark(out: &Out) -> Option<Marker> {
    let body = out.body?;
    Some(Marker {
        kind: MarkerKind::Tool,
        place: MarkerPlace::Body(body, DVec3::from(out.at)),
        color: theme::TEXT,
        label: format!("Your {}", out.item.name()),
        owner: GAME,
    })
}

/// Returns the marker of the `cache` a destroyed robot left, where it lies.
pub fn gear(cache: &Cache) -> Marker {
    Marker {
        kind: MarkerKind::Tool,
        place: MarkerPlace::Body(cache.body, DVec3::from(cache.at)),
        color: theme::TEXT,
        label: "Your gear".to_string(),
        owner: GAME,
    }
}

/// Writes a marker for every tool of the pack that is out in the world, and one for the cache of
/// a destroyed robot.
pub fn tools(pack: Option<Res<Pack>>, left: Option<Res<Left>>, mut markers: ResMut<Markers>) {
    markers.clear(MarkerKind::Tool, GAME);
    let out = pack
        .iter()
        .flat_map(|pack| pack.out.iter().filter_map(mark));
    markers.0.extend(out);
    let cache = left.as_deref().and_then(|left| left.0.as_ref());
    markers.0.extend(cache.map(gear));
}
