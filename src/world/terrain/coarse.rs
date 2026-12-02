//! Coarse views: the terrain as a reader with wide gaps between its samples sees it, which leaves out what
//! such a reader cannot show and what it would cost to find.

use bevy::prelude::*;

use super::Terrain;
use crate::climate::Spot;
use crate::world::biome::Locale;
use crate::world::globe::{Chart, Grain};
use crate::world::lands::Reading;
use crate::world::{Biome, Lines, Surface};

impl Terrain {
    /// Returns how closely this view reads the globe.
    pub fn grain(&self) -> Grain {
        self.grain
    }

    /// Returns this view for a reader whose samples lie `spacing` metres apart: it reads the heights, the
    /// biomes and the channel beds without what such a reader is too coarse to show, and without its cost.
    pub fn spaced(&self, spacing: f32) -> Terrain {
        Terrain {
            grain: Grain::of(spacing),
            ..self.clone()
        }
    }

    /// Returns the biomes at three chart positions close together, as this view reads them.
    pub fn biomes(&self, at: [Vec2; 3]) -> [Biome; 3] {
        match self.chart {
            Chart::Flat => at.map(|p| self.globe.biome_flat(p.x, p.y)),
            chart => {
                let dirs = at.map(|p| chart.dir(p.x, p.y));
                self.globe.biomes_seen(dirs, self.grain)
            }
        }
    }

    /// Returns the biomes at three chart positions close together as [`Terrain::biomes`] does, with the
    /// place at the first already read as `spot`, so that a coarse reader samples the ground there once.
    pub fn biomes_glanced(&self, at: [Vec2; 3], spot: Spot) -> [Biome; 3] {
        match self.chart {
            Chart::Flat => self.biomes(at),
            chart => {
                let dirs = at.map(|p| chart.dir(p.x, p.y));
                self.globe.biomes_glanced(dirs, self.grain, || spot)
            }
        }
    }

    /// Returns what the place at chart position `(x, z)` is: its climate fields, its biome, its tracts and
    /// its tree, rock and snow heights, read from the region grid. Nothing on the legacy plane, which has no
    /// climate. Scatter, creatures, grass and the interface read a place here.
    pub fn locale(&self, x: f32, z: f32) -> Option<Locale> {
        (self.chart != Chart::Flat).then(|| self.globe.locale(self.chart.dir(x, z)))
    }

    /// Returns what the place at chart position `at` is, as [`Terrain::locale`] does, from the bare height and
    /// the place `seen` that [`crate::world::Globe::glance`] gave there, for a reader too coarse for a grid.
    pub fn locale_glanced(&self, at: Vec2, (height, spot): (f32, Spot)) -> Option<Locale> {
        let dir = self.chart.dir(at.x, at.y);
        let reading = Reading::glanced(height, &spot);
        (self.chart != Chart::Flat).then(|| self.globe.locale_at(dir, &spot, reading))
    }

    /// Returns the plain name of the tract at chart position `(x, z)`, such as "Boreal forest", as the
    /// surface there names it: water, rock, snow and beach before the climate. Nothing on the legacy plane.
    pub fn tract_name(&self, x: f32, z: f32) -> Option<&'static str> {
        let surface: Surface = self.surface(x, z);
        self.locale(x, z).map(|l| l.tract_on(surface).name())
    }

    /// Returns the heights at chart position `(x, z)` at which trees stop, rock lies bare and snow lasts, as
    /// the climate gives them on a planet large enough for plates. Nothing on a small world and on the legacy
    /// plane, whose heights are the tuned metres of [`Lines::of`] each biome. The scatter reads them once per
    /// chunk, so its plants follow the painted ground.
    pub fn climate_lines(&self, x: f32, z: f32) -> Option<Lines> {
        match self.chart {
            Chart::Flat => None,
            chart => self.globe.lines_in(chart.dir(x, z)),
        }
    }
}
