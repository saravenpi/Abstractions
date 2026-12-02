//! Keeping the sea under the focus: its seat on the planet, its floor map and its shader values.

use bevy::prelude::*;

use super::floor::SeaFloor;
use super::height::Sight;
use super::liquid::Liquid;
use super::material::WaterMaterial;
use super::seat::Seat;
use super::uniform::WaterUniform;
use super::wide::WideFloor;
use super::{Sea, SeaInputs, depth, mesh};
use crate::render::PlaceLight;
use crate::universe::PlanetRecord;
use crate::wind::Wind;
use crate::world::focus::Focus;
use crate::world::lands::Lands;
use crate::world::{Planet, Sited};

/// Distance from the camera in meters at which the near sea has faded out completely, leaving
/// the flat sea of the coarse planet mesh. It is also the altitude above which the near sea is
/// not drawn at all.
///
/// The fade starts at 83 percent of it (`HAND_SOFT` in `water.wesl`) and ends just inside the rim of
/// the sea mesh. Only the chunks around the focus draw the bare sea bed, far inside it: every other
/// terrain mesh brings its own flat sea, drawn with the look the near sea ends in.
pub const HANDOVER: f32 = 1550.0;

/// What the follow system reads from the sea entity.
type SeaItem = (
    &'static Transform,
    &'static MeshMaterial3d<WaterMaterial>,
    (&'static SeaFloor, &'static WideFloor),
    &'static Seat,
    &'static mut Visibility,
);

/// Returns the wind as the sea sees it: its direction in the chart of a seat whose axes are
/// turned by `pose` in render space.
pub fn wind_in_seat(wind: &Wind, pose: Quat) -> Wind {
    let blown = pose.inverse() * Vec3::new(wind.direction.x, 0.0, wind.direction.y);
    Wind {
        direction: Vec2::new(blown.x, blown.z).normalize_or(wind.direction),
        ..*wind
    }
}

/// Returns `water` with the values that place the sea: the floor map center `map` and the mesh
/// center under sea coordinates `at`, and the planet of `radius` meters and the seat axes read
/// from the render pose of the seat.
pub fn placing(
    water: WaterUniform,
    pose: &Transform,
    radius: f32,
    map: Vec2,
    at: Vec2,
) -> WaterUniform {
    let centre = mesh::snap(Vec3::new(at.x, 0.0, at.y));
    WaterUniform {
        map: map.extend(centre.x).extend(centre.y),
        globe: (pose.translation - pose.rotation * Vec3::Y * radius).extend(radius),
        frame: (pose.rotation * Vec3::X).extend(HANDOVER),
        ..water
    }
}

/// Keeps the seat of the sea on the streamed planet near the focus, and the fine and the wide floor
/// map centered on the focus with the texels that scrolled in sampled.
///
/// A new seat restarts the map. An anchor rebase or a change of cube face changes nothing here,
/// and a planet without ground leaves the map as it is.
pub fn refresh(
    focus: Focus,
    planet: Option<Res<Planet>>,
    mut images: ResMut<Assets<Image>>,
    mut seas: Query<(&mut SeaFloor, &mut WideFloor, &mut Seat, &mut Sited)>,
) {
    let planet = planet.filter(|planet| planet.globe.has_ground());
    let (Some(planet), Some(at)) = (planet, focus.planet()) else {
        return;
    };
    for (mut floor, mut wide, mut seat, mut sited) in &mut seas {
        if !seat.holds(&planet.globe) || seat.strayed(seat.coords(at)) {
            *seat = Seat::at(&planet.globe, at);
            *sited = seat.sited();
            floor.restart();
            wide.restart();
        }
        let p = seat.coords(at);
        let centre = depth::centre_texel(Vec3::new(p.x, 0.0, p.y));
        floor.follow(centre, &*seat, &mut images);
        wide.follow(p, &*seat, &mut images);
    }
}

/// Refreshes the shader values of the sea with the liquid of the planet it sits on, and hides it once the
/// focus is above the hand-over altitude, where the coarse planet mesh draws the sea, and on a planet
/// without a sea, which a planet without ground never has.
pub fn follow_focus(
    focus: Focus,
    inputs: SeaInputs,
    planet: Option<Res<Planet>>,
    mut sea: Query<SeaItem, With<Sea>>,
    mut materials: ResMut<Assets<WaterMaterial>>,
) {
    let sea_here = planet.as_ref().is_none_or(|p| p.globe.has_sea());
    let at = focus.planet().zip(focus.position()).filter(|_| sea_here);
    let liquid = planet
        .as_ref()
        .map_or(Liquid::WATER, |planet| Liquid::of(&planet.globe));
    let home = Lands::of(&PlanetRecord::TEMPERATE);
    for (pose, handle, (floor, wide), seat, mut visibility) in &mut sea {
        let top = seat.radius() + f64::from(HANDOVER);
        let near = at.filter(|(at, _)| liquid.shown && at.length() < top);
        visibility.set_if_neq(match near {
            Some(_) => Visibility::Inherited,
            None => Visibility::Hidden,
        });
        let Some((at, eye)) = near else {
            continue;
        };
        if let Some(mut material) = materials.get_mut(&handle.0) {
            let (map, radius) = (floor.origin().truncate().truncate(), seat.radius());
            let lands = planet.as_ref().map_or(home, |planet| planet.globe.lands());
            let water = inputs.uniform(pose.rotation).of(&liquid).over(lands);
            let water = water.stirred(inputs.stirred(seat)).sounded(wide.origin());
            let water = Sight::of(pose, &seat.sited(), (eye, at)).onto(water, radius);
            material.water = placing(water, pose, radius as f32, map, seat.coords(at));
        }
    }
}

/// Hands the sea the light of the planet under the camera whenever it changed, so that water
/// seen from far is lit by the star as it stands there and not as it stands for the camera.
pub fn light(
    place: Res<PlaceLight>,
    seas: Query<&MeshMaterial3d<WaterMaterial>, With<Sea>>,
    mut materials: ResMut<Assets<WaterMaterial>>,
) {
    for handle in &seas {
        let same = |material: &WaterMaterial| material.place == place.0;
        if materials.get(&handle.0).is_none_or(same) {
            continue;
        }
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.place = place.0;
        }
    }
}
