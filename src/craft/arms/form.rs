//! Forms of the hand weapons: the sizes each melee weapon of the catalogue is built to, as a
//! build of the crafting physics. Its mass, reach, swing and blow all follow from these numbers,
//! the head material and the world, as for any tool the solver makes.
//!
//! Sizes follow real weapons: a knife of 25 cm, an arming sword of about 0.9 kg and 85 cm, a
//! two-handed sword under 2 kg and 1.2 m, a polearm head on a 1.3 m haft, a 2 kg maul head
//! (https://thearma.org/essays/weights.htm, https://hroarr.com/longswords-and-their-data/). Each
//! head is pinned in a socket of its own stone or metal, so the head joint holds 5 to 20 MPa.

use crate::craft::build::{Build, Design, Figure, Hands, Intent, Recipe, Sizes, Wear};
use crate::craft::matter::{Material, Mineral, Stuff, WoodKind};

/// One melee weapon's build: what it is for, its sizes and how many hands hold it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Form {
    /// The figure it is drawn and named as.
    pub figure: Figure,
    /// What it is for, which sets the head form.
    pub intent: Intent,
    /// Its sizes.
    pub sizes: Sizes,
    /// How many hands hold it.
    pub hands: Hands,
}

/// Returns the form of a figure: `(grip, length, bore, head, counter)` in metres and kilograms.
const fn form(figure: Figure, intent: Intent, size: [f32; 5], hands: Hands) -> Form {
    let counter = if size[4] > 0.0 { Some(size[4]) } else { None };
    let sizes = Sizes {
        grip: size[0],
        length: size[1],
        bore: size[2],
        head: size[3],
        counter,
    };
    Form {
        figure,
        intent,
        sizes,
        hands,
    }
}

/// Every melee weapon of the catalogue, lightest moveset first, then the pickaxe: a 1 kg double
/// point on a 0.6 m haft, as a miner's pick of about 1 to 1.4 kg
/// (https://en.wikipedia.org/wiki/Pickaxe).
pub const FORMS: [Form; 11] = [
    form(
        Figure::Knife,
        Intent::Cut,
        [0.10, 0.22, 0.028, 0.12, 0.0],
        Hands::One,
    ),
    form(
        Figure::Blade,
        Intent::Cut,
        [0.13, 0.78, 0.022, 0.45, 0.20],
        Hands::One,
    ),
    form(
        Figure::Greatsword,
        Intent::Cut,
        [0.15, 1.10, 0.028, 0.85, 0.40],
        Hands::Two,
    ),
    form(
        Figure::Glaive,
        Intent::Cut,
        [0.15, 1.30, 0.030, 0.70, 0.25],
        Hands::Two,
    ),
    form(
        Figure::Axe,
        Intent::Cut,
        [0.13, 0.55, 0.030, 1.10, 0.0],
        Hands::One,
    ),
    form(
        Figure::Spear,
        Intent::Pierce,
        [0.13, 1.30, 0.026, 0.30, 0.0],
        Hands::Two,
    ),
    form(
        Figure::Javelin,
        Intent::Throw,
        [0.11, 1.15, 0.020, 0.20, 0.08],
        Hands::One,
    ),
    form(
        Figure::Hammer,
        Intent::Crush,
        [0.13, 0.50, 0.030, 1.20, 0.0],
        Hands::One,
    ),
    form(
        Figure::Maul,
        Intent::Crush,
        [0.15, 0.95, 0.034, 2.00, 0.0],
        Hands::Two,
    ),
    form(
        Figure::Club,
        Intent::Crush,
        [0.13, 0.70, 0.040, 0.60, 0.0],
        Hands::One,
    ),
    form(
        Figure::Pickaxe,
        Intent::Pierce,
        [0.13, 0.60, 0.030, 1.00, 0.0],
        Hands::One,
    ),
];

/// Returns the form of the catalogue weapon of `figure`.
pub fn form_of(figure: Figure) -> Option<&'static Form> {
    FORMS.iter().find(|form| form.figure == figure)
}

impl Form {
    /// Returns the design of this form: a stick shaft (material 0) and a head, binding and
    /// counterweight of the head mineral (material 1).
    pub fn design(&self) -> Design {
        Design::sized(self.intent, self.sizes, self.hands, [0, 1, 1, 1])
    }

    /// Returns the item recipe of this form with a head of `head`, and the numbers of its
    /// materials in the order of its stuff.
    pub fn made(&self, head: Mineral) -> (Recipe, Vec<Material>) {
        let stuff = vec![Stuff::Wood(WoodKind::Stick), Stuff::Mineral(head)];
        let materials = vec![WoodKind::Stick.material(), head.material()];
        let recipe = Recipe {
            design: self.design(),
            stuff,
            wear: Wear::default(),
        };
        (recipe, materials)
    }

    /// Returns the build of this form with a head of `head`.
    pub fn build(&self, head: Mineral) -> Option<Build> {
        let (recipe, materials) = self.made(head);
        recipe.design.build(&materials)
    }
}
