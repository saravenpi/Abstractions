//! The line of the card on life, one row with the leaf icon: the chance of life on a planet or a
//! moon the player has not flown down to, and what lives there on one they have, each followed
//! by one word on what it means. Both come from the life model, on the same world it builds
//! when the planet is entered.

use super::detail::Row;
use super::groups::stat;
use crate::life::{Rung, World, odds};
use crate::ui::Icon;
use crate::universe::{BodyId, PlanetSpec, Universe};

/// Returns what lives on a planet whose life reached `rung`, in a word or two, short enough to
/// share the row with its label.
pub fn lives(rung: Option<Rung>) -> &'static str {
    match rung {
        None => "none",
        Some(Rung::Mats) => "microbial mats",
        Some(Rung::Soft) => "soft-bodied",
        Some(Rung::Shelled) => "shelled",
        Some(Rung::Skeletal) => "skeletons",
        Some(Rung::Old) => "ancient",
    }
}

/// Returns one word on a `chance` of life from 0 to 1, for the end of the row.
pub fn likely(chance: f32) -> &'static str {
    match chance {
        c if c < 0.05 => "Very unlikely",
        c if c < 0.3 => "Unlikely",
        c if c < 0.6 => "Possible",
        _ => "Likely",
    }
}

/// Returns a chance from 0 to 1 in whole percent. Only a sure thing says 0 or 100.
pub fn percent(chance: f32) -> String {
    let shown = match chance {
        c if c <= 0.0 => 0,
        c if c >= 1.0 => 100,
        c => ((c * 100.0).round() as u32).clamp(1, 99),
    };
    format!("{shown} %")
}

/// Returns the world of `body` as the life model sees it, around the star of its system.
pub fn world(universe: &Universe, body: &PlanetSpec) -> World {
    let id = body.id.star;
    let star = universe
        .star(id)
        .unwrap_or_else(|| universe.system(id).star);
    World::of(body, &star)
}

/// Returns the line on life of `body`, always one row named Life: what lives there once
/// `landed`, then whether the world is alive or barren, and before a landing the chance of
/// life, then how likely that is in a word.
pub fn row(universe: &Universe, body: &PlanetSpec, landed: bool) -> Row {
    let world = world(universe, body);
    let (value, note) = match landed {
        true => {
            let rung = odds::rung(&world, body.seed);
            let state = ["Barren", "Alive"][usize::from(rung.is_some())];
            (lives(rung).to_string(), state)
        }
        false => {
            let chance = odds::chance(&world);
            (percent(chance), likely(chance))
        }
    };
    stat(Icon::Life, "Life", value, note.to_string())
}

/// The line on life of the last body shown, kept while the same body stays selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Odds {
    /// The body, its seed and whether it was landed on, when the line was worked out.
    key: Option<(BodyId, u64, bool)>,
    /// The line worked out for it.
    kept: Option<Row>,
    /// How many times the line was worked out, for the cost tests.
    pub worked: usize,
}

impl Odds {
    /// Returns the line on life of `body`, working it out again only for another body or
    /// after a landing.
    pub fn row(&mut self, universe: &Universe, body: &PlanetSpec, landed: bool) -> Row {
        let key = Some((body.id, body.seed, landed));
        match (&self.kept, self.key == key) {
            (Some(row), true) => row.clone(),
            _ => {
                let row = row(universe, body, landed);
                (self.key, self.kept, self.worked) = (key, Some(row.clone()), self.worked + 1);
                row
            }
        }
    }
}
