//! The hand tools and weapons: one fixed design for each figure, a table of parts in metres. The
//! hand holds a tool at the origin, its shaft runs up +Y and its edge faces +X. Each table is
//! drawn at the reach its figure has with a basalt head; a tool with another reach is stretched
//! along its shaft, so its drawn tip is where its blow lands.

mod blades;
mod hafted;
mod poles;
mod rough;

use bevy::prelude::*;

use super::{Fit, Ink, Part, Skin, Tri, lay};
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;

/// The head: its stone, metal or bone.
const HEAD: Ink = Ink::Own(0);

/// The fittings: guards, pommels, sockets and bands, a darker tone of the head.
const TRIM: Ink = Ink::Own(1);

/// The wood of hafts and handles.
const HAFT: Ink = Ink::Fixed(Skin::matte([0.30, 0.19, 0.09]));

/// The dark leather of grips.
const LEATHER: Ink = Ink::Fixed(Skin::matte([0.065, 0.04, 0.028]));

/// The pale cord of lashings.
const CORD: Ink = Ink::Fixed(Skin::matte([0.52, 0.43, 0.28]));

/// The plane a blade lies in: across +X, along +Y.
const FLAT: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];

/// The axis of a shaft that starts `y` metres along it.
const fn up(y: f32) -> [[f32; 3]; 2] {
    [[0.0, y, 0.0], [0.0, 1.0, 0.0]]
}

/// Returns the table of `figure` and the reach it is drawn at, in metres.
fn design(figure: Figure) -> (&'static [Part], f32) {
    match figure {
        Figure::Knife => (blades::KNIFE, 0.254),
        Figure::Blade => (blades::SWORD, 0.833),
        Figure::Greatsword => (blades::GREATSWORD, 1.166),
        Figure::Glaive => (poles::GLAIVE, 1.362),
        Figure::Spear => (poles::SPEAR, 1.384),
        Figure::Javelin => (poles::JAVELIN, 1.224),
        Figure::Axe => (hafted::AXE, 0.622),
        Figure::Hammer => (hafted::HAMMER, 0.537),
        Figure::Maul => (hafted::MAUL, 0.994),
        Figure::Club => (rough::CLUB, 0.729),
        Figure::Pickaxe => (rough::PICKAXE, 0.726),
    }
}

/// Returns the triangles of a tool of `figure` with a head of `head`, stretched along its shaft to
/// `reach` metres from the hand to the tip, or drawn as designed for no reach.
pub fn tool(figure: Figure, head: Skin, reach: Option<f32>) -> Vec<Tri> {
    let (parts, drawn) = design(figure);
    let stretch = reach.map_or(1.0, |reach| (reach / drawn).clamp(0.6, 1.6));
    let palette = [
        head,
        Skin {
            rgb: head.rgb.map(|c| c * 0.5 + 0.02),
            ..head
        },
    ];
    let mut out = Vec::with_capacity(1200);
    lay(
        &mut out,
        parts,
        &palette,
        &Fit::sized(Vec3::new(1.0, stretch, 1.0), Vec3::ZERO),
    );
    out
}

/// The skin of a head that is of no stone: bone, horn or wood.
const BONE: Skin = Skin::matte([0.6, 0.54, 0.4]);

/// Returns the skin of a head of `stone`, or of bone for a head of no stone.
pub fn head(stone: Option<Mineral>) -> Skin {
    stone.map_or(BONE, super::stones::skin)
}

/// Returns every table of the tools.
#[cfg(test)]
pub(super) fn tables() -> Vec<&'static [Part]> {
    [
        &blades::TABLES[..],
        &poles::TABLES[..],
        &hafted::TABLES[..],
        &rough::TABLES[..],
    ]
    .concat()
}

/// Returns the reach `figure` is drawn at, in metres.
#[cfg(test)]
pub(super) fn drawn(figure: Figure) -> f32 {
    design(figure).1
}
