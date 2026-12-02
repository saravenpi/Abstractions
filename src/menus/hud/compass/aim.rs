//! Where a marker lies around the player for the compass: its bearing from the view and its
//! distance, in the frame of the eye of this frame.
//!
//! Where a marker is comes from the one [`Resolver`] of the markers: on the planet the player
//! stands on or given in the anchor frame it is aimed at directly, on the streamed planet seen
//! from orbit it is turned with the planet, and on a body that is not streamed it is aimed at
//! through the centre of that body. This file adds only what is the compass's own: the ship has
//! no mark while seated or off its planet, the home base is aimed at on its planet and over it
//! and nowhere else, since away from it the next place on the way home stands for it, and a
//! favourite leaves past its reach.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::eye::{Eye, HudPose};
use super::super::needle::bearing;
use crate::computer::{Target, ship_position, target_position};
use crate::menus::{Marker, MarkerKind, MarkerPlace, Resolver};
use crate::space::{Clock, Frame, Location, Travel};
use crate::universe::{BodyId, Universe};
use crate::world::Planet;

/// Distance in metres under which a target is here and its mark is hidden.
const HERE: f64 = 12.0;

/// Distance in metres past which a favourite leaves the compass.
const FAVOURITE_REACH: f64 = 2000.0;

/// What the compass reads to aim at markers.
#[derive(SystemParam)]
pub struct Around<'w> {
    /// The eye of the HUD for this frame.
    pub(super) eye: Res<'w, HudPose>,
    /// Where the player is.
    location: Option<Res<'w, Location>>,
    /// The universe and its time, which say where far places are.
    pub(super) sky: Option<(Res<'w, Universe>, Res<'w, Clock>)>,
    /// The planet the player is on, whose spin turns the sky.
    pub(super) planet: Option<Res<'w, Planet>>,
}

impl Around<'_> {
    /// Returns the bearing of `marker` from the view, in radians, and its distance in metres,
    /// or nothing when it has no place the compass can aim at, is right here, or is a mark
    /// the compass leaves out: the ship while seated, a favourite past its reach.
    pub fn reading(&self, marker: &Marker) -> Option<(f32, f64)> {
        let eye = self.eye.0.as_ref()?;
        let seated = self.location.as_deref().map(|at| at.travel) == Some(Travel::InShip);
        if marker.kind == MarkerKind::Ship && seated {
            return None;
        }
        let (offset, gap) = self.target(eye, marker)?;
        let far = marker.kind == MarkerKind::Favourite && gap > FAVOURITE_REACH;
        let around = bearing(
            offset.as_vec3(),
            eye.forward.as_vec3(),
            above(eye).as_vec3(),
        )?;
        (gap > HERE && !far).then_some((around, gap))
    }

    /// Returns the direction to `marker` in the camera frame, +X right, +Y up, forward -Z, and
    /// its distance in metres, or nothing when it has no place the camera can aim at or is the
    /// ship while seated.
    pub fn seen(&self, marker: &Marker) -> Option<(Vec3, f64)> {
        let eye = self.eye.0.as_ref()?;
        let seated = self.location.as_deref().map(|at| at.travel) == Some(Travel::InShip);
        if marker.kind == MarkerKind::Ship && seated {
            return None;
        }
        let (offset, gap) = self.target(eye, marker)?;
        let right = eye.forward.cross(eye.up);
        let local = DVec3::new(
            offset.dot(right),
            offset.dot(eye.up),
            -offset.dot(eye.forward),
        );
        Some((local.normalize_or_zero().as_vec3(), gap))
    }

    /// Returns the point of `target` in the anchor frame, and its name, or nothing while the
    /// universe or the eye is missing. It is where the course marker stands.
    pub fn course(&self, target: Target) -> Option<(DVec3, String)> {
        let eye = self.eye.0.as_ref()?;
        let (universe, clock) = self.sky.as_ref()?;
        let from = ship_position(universe, eye.anchor.frame, eye.at, clock.seconds)?;
        let to = target_position(universe, target, clock.seconds)?;
        let offset = self.places(eye).turned(to - from);
        Some((eye.at + offset, target.name(universe)))
    }

    /// Returns the bearing of the north pole of the planet under the player from the view, in
    /// radians, or nothing off a planet or right at a pole. North is up the spin axis, the
    /// axis the coordinates read the latitude along.
    pub fn north(&self) -> Option<f32> {
        let eye = self.eye.0.as_ref()?;
        let Frame::Surface(_) = eye.anchor.frame else {
            return None;
        };
        let offset = DVec3::Y * eye.at.length() - eye.at;
        let around = bearing(
            offset.as_vec3(),
            eye.forward.as_vec3(),
            above(eye).as_vec3(),
        )?;
        (offset.length() > HERE).then_some(around)
    }

    /// Returns the offset in metres from the eye to `marker`, in the axes of the eye frame, and
    /// its length. The [`Resolver`] says where the place is; two kinds keep a rule of their own:
    /// the ship has no mark off the planet it stands on, and the home base is aimed at only on
    /// its planet or over it, since away from it the next place on the way home stands for it.
    fn target(&self, eye: &Eye, marker: &Marker) -> Option<(DVec3, f64)> {
        let places = self.places(eye);
        let ground = |body: BodyId| eye.anchor.frame == Frame::Surface(body);
        let away = matches!(marker.place, MarkerPlace::Body(body, _) if !ground(body));
        let at = match marker.kind {
            MarkerKind::Ship if away => None,
            MarkerKind::Home => places.near(marker.place),
            _ => places.in_anchor(marker.place),
        }?;
        let offset = at - eye.at;
        Some((offset, offset.length()))
    }

    /// Returns the resolver of the places of markers for `eye`: its anchor frame, the streamed
    /// planet, the universe and its time.
    pub(super) fn places(&self, eye: &Eye) -> Resolver<'_> {
        let sky = self.sky.as_ref();
        Resolver {
            frame: Some(eye.anchor.frame),
            planet: self.planet.as_deref(),
            sky: sky.map(|(universe, clock)| (&**universe, clock.seconds)),
        }
    }
}

/// Returns the up of the place of `eye`, around which the compass reads its bearings.
fn above(eye: &Eye) -> DVec3 {
    match eye.anchor.frame {
        Frame::Surface(_) if eye.anchor.flat => eye.anchor.rotation.inverse() * DVec3::Y,
        Frame::Surface(_) => eye.at.normalize(),
        _ => eye.up,
    }
}
