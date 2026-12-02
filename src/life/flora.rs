//! Plants that belong to their planet: the dials the climate and the world turn on each producer group.
//!
//! A producer species stands for one plant group, drawn by its growth architecture (its `archetype`):
//! 0 trunk and branches, 1 rosette, 2 mat, 3 vine, 4 bulb, 5 stalk and cap, 6 kelp, 7 crystal lattice.

mod colour;
#[cfg(test)]
pub(crate) mod fixture;
mod kind;
mod light;
mod shape;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_crown;
#[cfg(test)]
mod tests_kind;

pub use colour::Paint;
pub use kind::{Kind, MOST, kinds};
pub use shape::{Form, productivity};

use super::{Guild, Life, Rung, Species, World};

/// Number of growth architectures.
pub const ARCHITECTURES: u8 = 8;

/// The architecture every producer of a planet of mats and films is drawn as.
pub const MAT: u8 = 2;

/// The kelp architecture, the one that grows under the liquid.
pub const KELP: u8 = 6;

/// Axial tilt in radians under which a planet has no seasons its plants follow.
const SEASONAL_TILT: f32 = 0.15;

/// Latitude in radians under which the year stays the same: the tropics.
const TROPICS: f32 = 0.3;

/// Where a plant group is in its year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    /// No seasons: leaves, flowers and fruit all year.
    Ever,
    /// Spring: in flower.
    Bloom,
    /// Summer: in full leaf.
    Green,
    /// Autumn: in fruit, and the leaves of the deciduous turn.
    Fruit,
    /// Winter: the deciduous stand bare.
    Dormant,
}

/// The look of one producer group on its planet at one stage of its year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dials {
    /// Growth architecture, 0 to 7.
    pub architecture: u8,
    /// Size, leaves and defences.
    pub form: Form,
    /// Colours of the moment.
    pub paint: Paint,
    /// The species of the group it draws, which sets its size, proportions and tint.
    pub kind: Kind,
}

/// Size of a plant at each age against the typical height of its species: young, grown and old.
const STATURE: [f32; 3] = [0.68, 0.96, 1.2];

/// How much of its full crown a plant carries at each age: young, grown and old.
const CROWNED: [f32; 3] = [0.75, 1.0, 0.92];

impl Dials {
    /// Returns how dense the foliage of the species is, from 0 (an open crown the sky shows through) to 1 (a
    /// full crown that reads as one mass). It follows the biology of the group: the canopy layers its
    /// productivity gives it, which is light times water times warmth, and the size of its leaves, which
    /// follows the water; wax and spines, the marks of dry ground, open it. The leaves per cluster of the
    /// species move it either way, so kin of one group differ.
    pub fn foliage(&self) -> f32 {
        let (form, kind) = (&self.form, &self.kind);
        let rich = (f32::from(form.layers.clamp(1, 4)) - 1.0) / 3.0;
        let leafy = (f32::from(kind.leaves.clamp(3, 9)) - 3.0) / 6.0;
        let broad = form.leaf.clamp(0.15, 1.4) / 1.4;
        let dry = 0.25 * f32::from(u8::from(form.wax)) + 0.2 * f32::from(u8::from(form.spines));
        (0.55 * rich + 0.3 * leafy + 0.25 * broad - dry).clamp(0.0, 1.0)
    }

    /// Returns how dense the crown of one plant of the species is at `age` (0 young, 1 grown, 2 old), from 0
    /// to 1: a young plant has not filled its crown yet and an old one has lost a little of it.
    pub fn crown(&self, age: u8) -> f32 {
        self.foliage() * CROWNED[usize::from(age.min(2))]
    }

    /// Returns the height in metres a plant of the species typically stands at `age`: 0 young, 1 grown, 2
    /// old.
    pub fn stature(&self, age: u8) -> f32 {
        self.form.height * STATURE[usize::from(age.min(2))]
    }
}

/// Returns the stage of the year at `latitude` radians when the planet is `season` of the way round its
/// orbit (0 is the summer of the north) and its axis is tilted by `tilt` radians.
pub fn stage(season: f32, latitude: f32, tilt: f32) -> Stage {
    if tilt < SEASONAL_TILT || latitude.abs() < TROPICS {
        return Stage::Ever;
    }
    let south = if latitude < 0.0 { 0.5 } else { 0.0 };
    let local = (season + south).rem_euclid(1.0);
    let quarters = [Stage::Green, Stage::Fruit, Stage::Dormant, Stage::Bloom];
    quarters[(local * 4.0 + 0.5) as usize % 4]
}

/// Returns the producer species of `life`, the plant groups.
pub fn producers(life: &Life) -> impl Iterator<Item = &Species> {
    life.species
        .iter()
        .filter(|s| s.role.guild == Guild::Producer)
}

/// Returns the architecture `species` is drawn as on `life`: its own, or a mat on a planet of mats.
pub fn architecture(life: &Life, species: &Species) -> u8 {
    match life.rung {
        Rung::Mats => MAT,
        _ => species.archetype.min(ARCHITECTURES - 1),
    }
}

/// Returns the dials of producer `species` of `life` on `world`, in a wind of `wind` metres per second
/// and at `stage` of its year, drawn as one plain species.
pub fn dials(life: &Life, species: &Species, world: &World, wind: f32, stage: Stage) -> Dials {
    of_kind(life, species, (world, wind), stage, Kind::PLAIN)
}

/// Returns the dials of species `kind` of producer `species` of `life` on a `world` with its wind in metres
/// per second, at `stage` of its year: the form of its group scaled by the size of the species.
pub fn of_kind(
    life: &Life,
    species: &Species,
    (world, wind): (&World, f32),
    stage: Stage,
    kind: Kind,
) -> Dials {
    let mut form = shape::form(life, species, world, wind);
    form.height *= kind.size;
    Dials {
        architecture: architecture(life, species),
        paint: colour::paint(life, species, (&form, &kind), stage),
        form,
        kind,
    }
}
