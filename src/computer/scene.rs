//! What the computer reads from the world to fill its screen.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::atlas::Atlas;
use super::course::course;
use super::detail::worlds;
use super::locate::{here, ship_position, target_position};
use super::route::Target;
use super::rows::{Line, View};
use super::tab::Tab;
use super::track::Known;
use super::trip::{pace, same_galaxy};
use crate::render::GameCamera;
use crate::ship::ShipTelemetry;
use crate::space::{Anchor, Clock, Location, UniPos};
use crate::universe::{PlanetSpec, Universe};

/// The world as the computer sees it. Only valid while a world is loaded.
#[derive(SystemParam)]
pub struct Scene<'w, 's> {
    /// The universe.
    pub universe: Res<'w, Universe>,
    atlas: Res<'w, Atlas>,
    known: Res<'w, Known>,
    location: Res<'w, Location>,
    anchor: Res<'w, Anchor>,
    /// The time of the universe.
    pub clock: Res<'w, Clock>,
    telemetry: Option<Res<'w, ShipTelemetry>>,
    camera: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
}

impl Scene<'_, '_> {
    /// Returns where the ship is, taken from the camera that rides in it.
    pub fn ship(&self) -> UniPos {
        let eye = self
            .camera
            .iter()
            .next()
            .map_or(Vec3::ZERO, |at| at.translation());
        let at = self.anchor.to_frame(eye);
        ship_position(&self.universe, self.anchor.frame, at, self.clock.seconds).unwrap_or_default()
    }

    /// Returns true on the frame the atlas changed or the chart of known systems finished.
    pub fn charted(&self) -> bool {
        self.atlas.is_changed() || (self.known.is_changed() && self.known.complete(&self.atlas))
    }

    /// Returns the heading and the rows of `tab`, on the chart of the star or the galaxy
    /// `inside`, or of the place of the ship.
    pub fn table(&self, tab: Tab, inside: Option<Target>) -> (String, Vec<Line>) {
        let view = View {
            universe: &self.universe,
            atlas: &self.atlas,
            ship: self.ship(),
            time: self.clock.seconds,
        };
        let ship = self.location.body.star;
        let star = match inside {
            Some(Target::Star(star)) => star,
            _ => ship,
        };
        let galaxy = match inside {
            Some(Target::Galaxy(galaxy)) => galaxy,
            _ => star.galaxy,
        };
        match tab {
            Tab::System => (
                format!("{} system", Target::Star(star).name(&self.universe)),
                view.system(star),
            ),
            Tab::Galaxy => {
                let name = Target::Galaxy(galaxy).name(&self.universe);
                (
                    format!("{name} galaxy"),
                    view.galaxy(galaxy, self.known.stars()),
                )
            }
            Tab::Universe => ("Known universe".to_string(), view.universe()),
        }
    }

    /// Returns, for each of `lines`, the planet whose record the computer knows.
    pub fn worlds(&self, lines: &[Line]) -> Vec<Option<PlanetSpec>> {
        worlds(&self.universe, &self.atlas, lines)
    }

    /// Returns the planet, the system and the galaxy the ship is inside.
    pub fn here(&self) -> [Option<Target>; 3] {
        here(&self.universe, self.anchor.frame, self.anchor.origin)
    }

    /// Returns the course line: the destination, its distance and a rough time to get there: the
    /// trip of the warp drive from where the ship is, or at the speed of the ship when that is
    /// faster, as in warp.
    pub fn route(&self, destination: Option<Target>) -> String {
        let name = destination.map(|target| target.name(&self.universe));
        let at = destination
            .and_then(|target| target_position(&self.universe, target, self.clock.seconds));
        let gap = at.map_or(0.0, |at| at.distance(self.ship()));
        let own = self
            .telemetry
            .as_ref()
            .map_or(0.0, |ship| ship.orbital_speed);
        let tier = destination.map_or(0.0, |target| pace(gap, same_galaxy(self.here(), target)));
        course(name.as_deref().map(|name| (name, gap)), own.max(tier))
    }
}
