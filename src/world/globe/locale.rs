//! The locale of a place on the globe: its climate read where the biome is read, the warm season, the rain
//! shadow of a range upwind, the slope facing the equator, the slow fields remembered on a lattice, and the
//! blend of tracts they give. Every reader that asks what a place is asks here.

use std::cell::Cell;

use bevy::math::{DVec3, Vec2};

use super::Globe;
use super::climate::frame;
use super::season::MEAN_SEASON;
use crate::climate::{self, Climate, Spot};
use crate::world::biome::tune::{
    ALPINE_BAND, ASPECT_DRY, ASPECT_HEAT, BARE_WARM, CHARACTER_SEED, CHARACTER_SIZE, CONTINENTAL,
    ICE_WARM, LATTICE, SHADOW_DEPTH, SHADOW_RISE, TREE_WARM, UPWIND,
};
use crate::world::biome::{Biome, Blend, Locale, Tract, weigh};
use crate::world::islands::{gradient, smooth, sub_seed};
use crate::world::lands::Reading;
use crate::world::surface::Lines;

/// Kelvin per metre under which the air is taken to cool no more with height, so the lines stay finite.
const FLAT_LAPSE: f32 = 1.0e-5;

/// The fields of a place that change over kilometres, read at a point of the lattice.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Slow {
    /// How deep the point lies in the rain shadow of a range upwind, from 0 to 1.
    shadow: f32,
    /// The slow character noise, from about -1 to 1.
    character: f32,
    /// Height of a volcano there as a share of the highest mountains.
    cone: f32,
    /// Depth of an impact basin there in metres, negative in a bowl.
    pit: f32,
}

/// Slow fields remembered for one planet fingerprint and one lattice point.
type Known = Option<(u64, [i64; 3], Slow)>;

thread_local! {
    /// The last slow fields each thread read: the cells of a chunk share a few lattice points.
    static KNOWN: Cell<[Known; 4]> = const { Cell::new([None; 4]) };
}

impl Globe {
    /// Returns what the place in unit direction `dir` is, read as the near ground reads it: from the region
    /// grid, at its height and slope there.
    pub fn locale(&self, dir: DVec3) -> Locale {
        let spot = self.spot(dir);
        let reading = Reading {
            height: spot.altitude,
            slope: spot.slope.length(),
        };
        self.locale_at(dir, &spot, reading)
    }

    /// Returns what the place in unit direction `dir` is, the climate reading it as `spot` and the ground
    /// there being `reading`: a reader that already glanced at the place hands both over, and one too coarse
    /// for a region grid reads none. Its biome is the one the annual mean climate at `spot` gives.
    pub fn locale_at(&self, dir: DVec3, spot: &Spot, reading: Reading) -> Locale {
        let air = climate::at(&self.setting, spot, MEAN_SEASON);
        let slow = self.slow(dir);
        let family = self
            .lands
            .biome()
            .unwrap_or_else(|| climate::biome(&air, self.blur(dir * self.radius())));
        let (temperature, warm) = self.warmth(dir, spot, &air);
        let sunward = (spot.slope.y * dir.y.signum() as f32).clamp(-1.0, 1.0);
        let dried = (1.0 - SHADOW_DEPTH * slow.shadow) * (1.0 - ASPECT_DRY * sunward);
        let mut locale = Locale {
            temperature,
            warm,
            moisture: air.moisture * dried.max(0.0),
            shadow: slow.shadow,
            inland: spot.inland,
            height: reading.height,
            slope: reading.slope,
            character: slow.character,
            lines: self.lines(spot, warm, family),
            sea: self.has_sea(),
            family,
            blend: Blend::single(Tract::CloudDeck),
        };
        let shares = match self.lands.biome() {
            Some(only) => Biome::ALL.map(|b| f32::from(u8::from(b == only))),
            None => climate::shares(&air),
        };
        locale.blend = weigh(self.record.class, &locale, shares, [slow.cone, slow.pit]);
        locale
    }

    /// Returns the annual mean air temperature of the place in unit direction `dir`, read as `spot` with the
    /// climate `air`, warmed or cooled by the slope facing the equator or the pole, and the mean of its warm
    /// season: the swing of the year grows with the tilt, the latitude and the distance from the sea.
    fn warmth(&self, dir: DVec3, spot: &Spot, air: &Climate) -> (f32, f32) {
        let sunward = (spot.slope.y * dir.y.signum() as f32).clamp(-1.0, 1.0);
        let temperature = air.temperature + ASPECT_HEAT * sunward;
        let swing = climate::terms(&self.setting, 0.0).swing.abs() * dir.y.abs() as f32;
        let wide = 1.0 + CONTINENTAL * spot.inland.clamp(0.0, 1.0);
        (temperature, temperature + swing * wide)
    }

    /// Returns the heights at which trees stop, rock lies bare and snow lasts at the place `spot`, whose warm
    /// season is `warm` kelvin, in `biome`. On a planet large enough for plates the heights are where the warm
    /// season, cooling with height, crosses the limits of the Köppen classes; a small world shaped by its
    /// local ground keeps the heights it was tuned with.
    pub(in crate::world) fn lines(&self, spot: &Spot, warm: f32, biome: Biome) -> Lines {
        if self.relief.high().is_none() {
            return Lines::of(biome);
        }
        let lapse = climate::terms(&self.setting, MEAN_SEASON)
            .lapse
            .max(FLAT_LAPSE);
        let at = |limit: f32| spot.altitude + (warm - limit) / lapse;
        Lines {
            tree: at(TREE_WARM),
            rock: at(BARE_WARM),
            snow: at(ICE_WARM),
            band: ALPINE_BAND,
        }
    }

    /// Returns the tree, rock and snow heights in unit direction `dir`, read from the region grid as the
    /// locale reads them, for the surface of the near ground and for the plants on it. Nothing on a small
    /// world shaped by its local ground, whose heights are the tuned metres of [`Lines::of`] its biome.
    pub(in crate::world) fn lines_in(&self, dir: DVec3) -> Option<Lines> {
        self.relief.high()?;
        let spot = self.spot(dir);
        let air = climate::at(&self.setting, &spot, MEAN_SEASON);
        Some(self.lines(&spot, self.warmth(dir, &spot, &air).1, Biome::Meadow))
    }

    /// Returns the slow fields at the lattice point nearest unit direction `dir`, remembered per thread.
    fn slow(&self, dir: DVec3) -> Slow {
        let key = (dir * self.radius() / LATTICE).round();
        let key = (self.atlas.print, key.to_array().map(|c| c as i64));
        let mut known = KNOWN.get();
        if let Some((_, _, slow)) = known.iter().flatten().find(|k| (k.0, k.1) == key) {
            return *slow;
        }
        let point = DVec3::from_array(key.1.map(|c| c as f64)) * LATTICE;
        let slow = self.slow_found(point.normalize());
        known.rotate_right(1);
        known[0] = Some((key.0, key.1, slow));
        KNOWN.set(known);
        slow
    }

    /// Returns the slow fields in unit direction `dir`, found anew.
    fn slow_found(&self, dir: DVec3) -> Slow {
        let still = Spot {
            dir,
            altitude: 0.0,
            inland: 0.0,
            slope: Vec2::ZERO,
        };
        let wind = climate::at(&self.setting, &still, MEAN_SEASON).wind;
        let noise = gradient(
            sub_seed(self.seed, CHARACTER_SEED),
            (dir * self.radius() / CHARACTER_SIZE).to_array(),
        );
        let (cone, pit) = self.plate(dir).map_or((0.0, 0.0), |s| (s.cone, s.pit));
        Slow {
            shadow: self.shadow(dir, wind),
            character: noise as f32,
            cone,
            pit,
        }
    }

    /// Returns how deep unit direction `dir` lies in the rain shadow of a range under the wind `wind`, from 0
    /// to 1: how far the large ground [`UPWIND`] radians upwind stands over the ground here, over
    /// [`SHADOW_RISE`]. The air that crossed it rained out on its far side,
    /// <https://en.wikipedia.org/wiki/Rain_shadow>.
    fn shadow(&self, dir: DVec3, wind: Vec2) -> f32 {
        let (east, north) = frame(dir);
        let toward = east * f64::from(wind.x) + north * f64::from(wind.y);
        let up = (-toward).try_normalize();
        self.relief.high().zip(up).map_or(0.0, |(high, up)| {
            let rise = high.large((dir + up * UPWIND).normalize()) - high.large(dir).max(0.0);
            smooth(0.0, SHADOW_RISE, rise)
        })
    }
}
