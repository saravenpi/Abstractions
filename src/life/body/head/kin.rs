//! The kin of a head: every skeletal archetype is read as two real donor animals (`feature::donor`),
//! and its head takes the skull of that pair.

use super::super::skeletal::COUNT;
use super::shape::Nose::{Bare, Bill, Pad};
use super::shape::Shape;
use crate::life::Plan;

/// The donor pair a head is read as, in the order of the skeletal archetypes, then the flightless
/// strider and every body that is not a vertebrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kin {
    /// Big cat and wolf.
    Cat,
    /// Bovid and camel.
    Bovid,
    /// Cheetah and greyhound.
    Hound,
    /// Bat and pterosaur.
    Bat,
    /// Rhino and bison.
    Rhino,
    /// Cassowary with the head of a crocodile.
    Theropod,
    /// Crocodile and monitor lizard.
    Crocodile,
    /// Elephant and ankylosaur.
    Elephant,
    /// Monitor lizard and salamander.
    Lizard,
    /// Mustelid and otter.
    Weasel,
    /// Gorilla and bear.
    Bear,
    /// Tortoise and armadillo.
    Tortoise,
    /// Cervid and antelope.
    Deer,
    /// Ostrich and heron.
    Bird,
    /// Spiders, centipedes and every body without a vertebrate skull.
    Bug,
}

impl Kin {
    /// Every kin, in the order of their numbers.
    pub const ALL: [Kin; 15] = [
        Kin::Cat,
        Kin::Bovid,
        Kin::Hound,
        Kin::Bat,
        Kin::Rhino,
        Kin::Theropod,
        Kin::Crocodile,
        Kin::Elephant,
        Kin::Lizard,
        Kin::Weasel,
        Kin::Bear,
        Kin::Tortoise,
        Kin::Deer,
        Kin::Bird,
        Kin::Bug,
    ];

    /// Returns the kin of the head of a body of `form`, its plan and archetype. Skeletal archetype 3
    /// is the bat when the species flies, `flies`, and the bird when it strides.
    pub fn of((plan, archetype): (Plan, u8), flies: bool) -> Self {
        match (plan, archetype % COUNT) {
            (Plan::Skeletal, 3) if !flies => Kin::Bird,
            (Plan::Skeletal, a) if a < 13 => Kin::ALL[usize::from(a)],
            _ => Kin::Bug,
        }
    }

    /// Returns the plain skull of this kin.
    pub fn shape(self) -> Shape {
        SHAPES[self as usize]
    }
}

/// The plain skull of each kin, in the order of [`Kin::ALL`]. Carnivores are broad across the
/// cheekbones with a marked stop and a boxy snout (<https://en.wikipedia.org/wiki/Snout>); plant
/// eaters have a long, deep muzzle on a head that hangs sloped from the neck (Cuyer,
/// <https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>, gives 45 degrees for a horse; here
/// the head also pitches with the end of its neck, `neck::spine`, so its carry is less); reptiles are flat and long
/// with no stop and no ear.
const SHAPES: [Shape; 15] = [
    Shape::of(
        [1.0, 0.56, 0.52],
        [0.46, 0.42, 0.36],
        [0.7, 0.8, 2.4],
        [0.42, 1.0, 0.1],
        Pad,
    ),
    Shape::of(
        [1.15, 0.44, 0.5],
        [0.55, 0.5, 0.42],
        [-0.15, 0.3, 2.9],
        [0.4, 0.45, 0.25],
        Pad,
    ),
    Shape::of(
        [1.05, 0.46, 0.44],
        [0.52, 0.36, 0.34],
        [0.25, 0.5, 2.4],
        [0.35, 0.95, 0.1],
        Pad,
    ),
    Shape::of(
        [0.95, 0.52, 0.5],
        [0.42, 0.34, 0.32],
        [0.6, 0.5, 2.3],
        [0.75, 1.05, 0.1],
        Pad,
    ),
    Shape::of(
        [1.15, 0.48, 0.56],
        [0.55, 0.62, 0.5],
        [0.3, 0.35, 3.0],
        [0.3, 0.7, 0.25],
        Pad,
    ),
    Shape::of(
        [1.2, 0.42, 0.5],
        [0.58, 0.45, 0.5],
        [0.1, 0.3, 2.8],
        [0.0, 0.0, 0.1],
        Bare,
    ),
    Shape::of(
        [1.3, 0.5, 0.36],
        [0.6, 0.5, 0.4],
        [0.2, 0.6, 3.2],
        [0.0, 0.0, 0.0],
        Bare,
    ),
    Shape::of(
        [0.9, 0.66, 0.7],
        [0.42, 0.5, 0.42],
        [0.5, 0.3, 2.6],
        [0.7, 0.35, 0.2],
        Bare,
    ),
    Shape::of(
        [1.1, 0.52, 0.4],
        [0.52, 0.55, 0.42],
        [0.1, 0.4, 2.8],
        [0.0, 0.0, 0.0],
        Bare,
    ),
    Shape::of(
        [0.95, 0.56, 0.44],
        [0.4, 0.5, 0.42],
        [0.35, 0.7, 2.4],
        [0.22, 0.85, 0.05],
        Pad,
    ),
    Shape::of(
        [1.0, 0.62, 0.6],
        [0.44, 0.46, 0.42],
        [0.6, 0.7, 2.5],
        [0.26, 0.95, 0.15],
        Pad,
    ),
    Shape::of(
        [0.9, 0.6, 0.56],
        [0.4, 0.5, 0.5],
        [0.2, 0.2, 2.6],
        [0.0, 0.0, 0.05],
        Bill,
    ),
    Shape::of(
        [1.15, 0.42, 0.46],
        [0.55, 0.4, 0.36],
        [0.15, 0.3, 2.5],
        [0.6, 0.6, 0.2],
        Pad,
    ),
    Shape::of(
        [1.1, 0.46, 0.46],
        [0.55, 0.22, 0.2],
        [0.5, 0.2, 2.2],
        [0.0, 0.0, 0.1],
        Bill,
    ),
    Shape::of(
        [0.85, 0.72, 0.72],
        [0.35, 0.7, 0.7],
        [0.0, 0.0, 2.0],
        [0.0, 0.0, 0.0],
        Bare,
    ),
];
