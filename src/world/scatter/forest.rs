//! The forest field: how thick the woods stand at one place and what kind they are, read from the climate,
//! the ground and the seeded noise there.
//!
//! [`forest`] is one pure function of a [`Site`], so the climate can be fed in from anywhere: the scatter
//! reads it from the annual mean climate of the chunk, and a finer climate model only has to fill a site.
//! A forest needs water, warmth, gentle ground above the shore and a planet whose plant cover holds; its
//! regions follow a slow noise cut at a level the lushness of the planet sets, eased so the edges are soft,
//! and a faster noise opens glades in it, as far as the tracts of the place let a forest stand: none on
//! tundra, a few trees on savanna. Nothing grows near the home base.

use super::tune::{
    BANDS, CHILL, CUT, DAMP, EDGE, GLADE, HOME, HOME_TREES, RAIN, SCORCH, STEEP, STRAND, THIRST,
    TREES, WET,
};

/// The kinds of forest, by climate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wood {
    /// Cold forest: needle trees, close, a little lower.
    Boreal,
    /// Mild forest of broad crowns.
    Temperate,
    /// Warm wet forest: the tallest and the closest.
    Rain,
    /// Warm dry woodland: open, low crowns apart.
    Dry,
}

impl Wood {
    /// Returns the most density a forest of this kind reaches, from 0 to 1: a dry woodland stays open.
    pub fn fill(self) -> f32 {
        match self {
            Wood::Boreal => 0.9,
            Wood::Temperate | Wood::Rain => 1.0,
            Wood::Dry => 0.5,
        }
    }

    /// Returns the height of its trees against the same trees in a mild forest, unitless.
    pub fn stature(self) -> f32 {
        match self {
            Wood::Boreal => 0.9,
            Wood::Temperate => 1.0,
            Wood::Rain => 1.15,
            Wood::Dry => 0.75,
        }
    }
}

/// What the forest field reads at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    /// Annual mean temperature of the air in kelvin.
    pub temperature: f32,
    /// Annual mean wetness of the air, 1 being the wetness of the coasts of home.
    pub moisture: f32,
    /// Metres of the ground above the sea.
    pub rise: f32,
    /// Rise over run of the ground.
    pub slope: f32,
    /// How well the ground holds plants, from 0 (barren stretch) to 1: the plant cover there.
    pub soil: f32,
    /// How lush the planet is, from 0 (its life in scattered stands) to 1 (nearly all covered).
    pub lush: f32,
    /// The seeded noises of the place, each about -1 to 1: the forest regions and the glades.
    pub noise: [f32; 2],
    /// Metres from the reserved ground of the home base, infinite where there is none.
    pub home: f32,
    /// Share of the forest density and of the lone trees of open ground the tracts of the place and its tree
    /// line let stand, each 0 to 1: none on tundra or over the tree line, a few on savanna and steppe.
    pub room: [f32; 2],
}

/// The forest at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Forest {
    /// How thick the forest stands, from 0 (open ground) to 1 (crowns that touch).
    pub density: f32,
    /// Its kind.
    pub wood: Wood,
    /// How many times the tree chance of open ground a tree gets here, 0 near the home base.
    pub trees: f32,
}

impl Forest {
    /// No forest, and trees as thick as the plant cover alone makes them: a planet without a forest field.
    pub const NONE: Forest = Forest {
        density: 0.0,
        wood: Wood::Temperate,
        trees: 1.0,
    };
}

/// Returns the share `x` has moved from `a` to `b`, eased and clamped to 0 to 1.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the kind of forest of a climate of `temperature` kelvin and `moisture`.
fn kind(temperature: f32, moisture: f32) -> Wood {
    match (temperature < BANDS.0, moisture < WET.0) {
        (true, _) => Wood::Boreal,
        (false, true) => Wood::Dry,
        _ if temperature > BANDS.1 && moisture > WET.1 => Wood::Rain,
        _ => Wood::Temperate,
    }
}

/// Returns how well the climate of `site` suits a forest, from 0 to 1: dry, frozen and scorched air holds
/// none.
fn climate(site: &Site) -> f32 {
    let water = ease(THIRST.0, THIRST.1, site.moisture);
    let warm = ease(CHILL.0, CHILL.1, site.temperature);
    let cool = 1.0 - ease(SCORCH.0, SCORCH.1, site.temperature);
    water * warm * cool
}

/// Returns how well the ground of `site` holds a forest, from 0 to 1: none on steep ground, on the shore or
/// on a barren stretch.
fn ground(site: &Site) -> f32 {
    let gentle = 1.0 - ease(STEEP.0, STEEP.1, site.slope);
    gentle * ease(STRAND.0, STRAND.1, site.rise) * site.soil.clamp(0.0, 1.0)
}

/// Returns the forest at `site`: its density from its region, its glades, its climate and its ground, its
/// kind from its climate, and the chance its trees get, as far as the tracts there let them stand.
pub fn forest(site: &Site) -> Forest {
    let level = 0.5 + 0.5 * site.noise[0] + RAIN * (site.moisture.min(1.5) - DAMP);
    let cut = CUT.0 - CUT.1 * site.lush.clamp(0.0, 1.0);
    let region = ease(cut - EDGE, cut + EDGE, level);
    let glade = ease(GLADE.0, GLADE.1, site.noise[1]);
    let wood = kind(site.temperature, site.moisture);
    let away = ease(HOME.0, HOME.1, site.home);
    let [room, lone_room] = site.room.map(|r| r.clamp(0.0, 1.0));
    let density = region * glade * climate(site) * ground(site) * away * wood.fill() * room;
    let lone = ease(HOME_TREES.0, HOME_TREES.1, site.home) * lone_room;
    Forest {
        density,
        wood,
        trees: (TREES.0 + (TREES.1 - TREES.0) * density) * lone,
    }
}
