//! The lock of the body a course is aimed at, shrunk to its arrival shell, and its well index.

use super::Skies;
use crate::computer::Target;
use crate::ship::pilot::Goal;
use crate::space::Frame;

impl Skies {
    /// Sets the lock of the well of the body a course is aimed at to the radius of its arrival shell,
    /// when the ship is in the system of that body.
    pub(in crate::ship) fn shrink_target(&mut self) {
        let Some((body, lock)) = self.arrive else {
            return;
        };
        let Some((_, system)) = self.system.as_ref().filter(|(star, _)| *star == body.star) else {
            return;
        };
        let rank = system.planets.iter().position(|planet| planet.id == body);
        let well = rank.and_then(|rank| self.wells.get_mut(rank + 1));
        if let Some(well) = well {
            well.lock = lock;
        }
    }

    /// Returns the index in `self.wells` of the destination well that should not block a course
    /// aimed at `goal` from `frame`, so moving time-led targets and beacons never block themselves.
    pub(in crate::ship) fn target_well(
        &self,
        frame: Frame,
        goal: &Goal,
        berth: f64,
    ) -> Option<usize> {
        if matches!(frame, Frame::Galaxy(_)) && self.beacon.is_some() {
            return Some(0);
        }
        match (frame, goal.target) {
            (Frame::System(star), Target::Star(id)) if star == id => Some(0),
            (Frame::System(star), Target::Body(id)) if star == id.star => {
                let (_, system) = self.system.as_ref().filter(|(s, _)| *s == star)?;
                let idx = system.planets.iter().position(|p| p.id == id)? + 1;
                match goal.beyond.as_ref() {
                    Some(beyond) => self
                        .wells
                        .get(idx)
                        .is_some_and(|w| beyond.gap < w.lock * berth)
                        .then_some(idx),
                    None => Some(idx),
                }
            }
            (Frame::Galaxy(galaxy), Target::Star(id)) if galaxy == id.galaxy => {
                let (_, _, stars) = self.stars.as_ref().filter(|(g, _, _)| *g == galaxy)?;
                stars.iter().position(|s| s.id == id)
            }
            _ => None,
        }
    }
}
