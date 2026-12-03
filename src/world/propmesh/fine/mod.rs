//! The near look of the plants: smooth meshes that take the place of the plain ones close to the camera.
//!
//! A near plant is grown from a [`Recipe`] by the rule of its habit: round tapering trunks with a root
//! flare, boughs that leave by the golden angle with twigs grown by space colonisation, whorled conifers,
//! palms, canes, ribbed succulents, shrubs, rosettes and capped stalks. Its wood is tubes that wear a bark
//! of the atlas; its leaves are cards that each show a twig of leaves, a bough of needles, a frond, a strap
//! or a petal, shaded as one crown. Every draw is seeded by the species, so the same plant grows the same on
//! every machine.
//!
//! A near look is built once per look and shared by every chunk that shows it; each placed plant gets its
//! own tint and bend as the chunk merges. Far plants keep the plain meshes of [`super::grown`] and cost what
//! they did.

mod bloom;
mod broad;
mod canopy;
mod colonise;
mod conifer;
mod crown;
mod grower;
mod home;
mod near;
mod own;
mod palm;
mod pipe;
mod recipe;
#[cfg(test)]
mod rig;
mod sheet;
mod shrub;
mod stalk;
mod succulent;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_colonise;
#[cfg(test)]
mod tests_crown;
#[cfg(test)]
mod tests_joined;
#[cfg(test)]
mod tests_opaque;
#[cfg(test)]
mod tests_own;
#[cfg(test)]
mod tests_sway;
#[cfg(test)]
mod tests_tint;
mod trunk;

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

pub use near::{Near, near_props_on};

use super::grown::{self, Look};
use super::{Plant, VARIANTS};
use grower::Grower;
use recipe::{Habit, Recipe};
use sheet::Sheet;

/// The near look of one plant, base at the origin, +Y up, in the metres of its plain mesh.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Fine {
    /// Its trunk, branches, bodies and fruit, drawn with the wood material.
    pub wood: Sheet,
    /// Its leaves and petals, drawn with the leaf material.
    pub leaf: Sheet,
}

/// The near looks made so far.
#[derive(Default)]
struct Shelf {
    /// Looks of the plants of home, by plant and variant: nothing for a plant that keeps its plain mesh.
    home: HashMap<(usize, usize), Option<Arc<Fine>>>,
    /// Looks of grown plants by the page of their book, each with the look it was made for.
    looks: HashMap<u16, (Look, Option<Arc<Fine>>)>,
}

/// The one shelf of the process.
static SHELF: LazyLock<RwLock<Shelf>> = LazyLock::new(Default::default);

/// Grows the near look of `recipe`.
pub fn grow(recipe: Recipe) -> Fine {
    let mut g = Grower::new(recipe);
    match recipe.habit {
        Habit::Spreading | Habit::Weeping => broad::broad(&mut g),
        Habit::Excurrent => conifer::conifer(&mut g),
        Habit::Palm => palm::palm(&mut g),
        Habit::Cane => palm::canes(&mut g),
        Habit::Column => succulent::column(&mut g),
        Habit::Barrel => succulent::barrel(&mut g),
        Habit::Shrub => shrub::shrub(&mut g),
        Habit::Rosette => shrub::rosette(&mut g),
        Habit::Stalk => stalk::stalk(&mut g),
    }
    Fine {
        wood: g.wood,
        leaf: g.leaf,
    }
}

/// Returns the near look of the grown look `look` of page `variant`, made the first time and again when the
/// book wrote another look over the page.
fn of_look(variant: u16, look: Look) -> Option<Arc<Fine>> {
    let shelf = SHELF.read().unwrap_or_else(PoisonError::into_inner);
    if let Some((held, fine)) = shelf.looks.get(&variant)
        && *held == look
    {
        return fine.clone();
    }
    drop(shelf);
    let fine = recipe::of_look(&look).map(|recipe| Arc::new(grow(recipe)));
    let mut shelf = SHELF.write().unwrap_or_else(PoisonError::into_inner);
    shelf.looks.insert(variant, (look, fine.clone()));
    fine
}

/// Returns the near look of `plant` of home in its variant `variant`, made the first time.
fn of_home(plant: Plant, variant: usize) -> Option<Arc<Fine>> {
    let key = (plant as usize, variant);
    let shelf = SHELF.read().unwrap_or_else(PoisonError::into_inner);
    if let Some(fine) = shelf.home.get(&key) {
        return fine.clone();
    }
    drop(shelf);
    let fine = home::of_home(plant, variant).map(|recipe| Arc::new(grow(recipe)));
    let mut shelf = SHELF.write().unwrap_or_else(PoisonError::into_inner);
    shelf.home.insert(key, fine.clone());
    fine
}

/// Returns the near look of a placed `plant` whose placement variant is `variant`: the look of the page the
/// variant names, or of the plant of home, or nothing for a prop that keeps its plain mesh near the camera.
pub fn fine_of(plant: Plant, variant: u16) -> Option<Arc<Fine>> {
    match grown::look(variant) {
        Some(look) => of_look(variant, look),
        None => of_home(plant, usize::from(variant) % VARIANTS),
    }
}
