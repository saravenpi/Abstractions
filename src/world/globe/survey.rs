//! The survey of a planet: how much of its land each tract covers, read from bare ground samples spread
//! evenly over the sphere, for a card that names the lands of a world and for the tests of variety.

use std::f64::consts::PI;

use bevy::math::DVec3;

use super::Globe;
use crate::world::biome::Tract;
use crate::world::lands::Reading;

impl Globe {
    /// Returns the tracts of the land of the planet with the share of the land each covers, the largest
    /// first, read at `samples` places spread evenly over the sphere: each place is read as the globe from
    /// orbit reads it, its tract named by the surface there. A planet without land gives an empty list.
    ///
    /// It costs a few bare ground samples per place: call it off the main thread, once per planet.
    pub fn survey(&self, samples: u32) -> Vec<(Tract, f32)> {
        let mut count = [0u32; Tract::ALL.len()];
        let mut land = 0u32;
        for dir in spread(samples) {
            if let Some(tract) = self.tract_seen(dir) {
                count[tract as usize] += 1;
                land += 1;
            }
        }
        let mut shares: Vec<(Tract, f32)> = Tract::ALL
            .into_iter()
            .zip(count)
            .filter(|(_, n)| *n > 0)
            .map(|(t, n)| (t, n as f32 / land as f32))
            .collect();
        shares.sort_by(|a, b| b.1.total_cmp(&a.1));
        shares
    }

    /// Returns the tract of the land in unit direction `dir` as a reader too coarse for a region grid sees
    /// it, or nothing over the sea and on a planet without ground.
    pub fn tract_seen(&self, dir: DVec3) -> Option<Tract> {
        let (height, spot) = self.glance(dir);
        let dry = self.has_ground() && height > self.sea_level();
        dry.then(|| {
            let reading = Reading::glanced(height, &spot);
            let locale = self.locale_at(dir, &spot, reading);
            let lands = self.lands;
            let surface = lands.surface_under(height, reading.slope, locale.family, locale.lines);
            locale.tract_on(surface)
        })
    }
}

/// Returns `n` unit directions spread evenly over the sphere on a golden spiral.
pub fn spread(n: u32) -> impl Iterator<Item = DVec3> {
    let golden = PI * (3.0 - 5f64.sqrt());
    (0..n).map(move |i| {
        let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n.max(1));
        let (ring, turn) = ((1.0 - y * y).sqrt(), golden * f64::from(i));
        DVec3::new(ring * turn.cos(), y, ring * turn.sin())
    })
}
