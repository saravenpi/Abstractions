//! The recipe of a near plant: its habit, its sizes, its bark, its leaf and its colours. A grown look gives
//! one from the dials of its species and its age, with the sizes of its plain mesh, so the near plant stands
//! where the far one stood and its trunk fills the same collider.

use std::f32::consts::PI;

use bevy::math::Vec3;

use crate::life::flora::{Form, Kind};
use crate::world::propmesh::cover::{Bark, Leaf};
use crate::world::propmesh::grown::{Look, clump, girth, narrow, share, slim};
use crate::world::propmesh::tune::LEADER;

/// Height in metres a grown tree and a stalk are built at, their reference height.
const TALL: f32 = 4.0;

/// Size of a plant at each age against a grown one.
const GROW: [f32; 3] = [0.6, 1.0, 1.15];

/// How a plant holds itself: the rule its stems and branches grow by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    /// A short bole that forks into boughs under a round crown: oaks, birches, cherries.
    Spreading,
    /// A spreading tree whose twigs hang in long strands: willows.
    Weeping,
    /// One straight leader with whorls of branches, widest low down: pines and firs.
    Excurrent,
    /// A bare curved trunk under one tuft of fronds.
    Palm,
    /// A clump of thin jointed canes: bamboo.
    Cane,
    /// A ribbed column with upturned arms: saguaros.
    Column,
    /// A ribbed ball: barrel cacti.
    Barrel,
    /// Many thin stems from the ground under a low dome of leaves.
    Shrub,
    /// A spiral of straps round a heart.
    Rosette,
    /// A stalk under a cap.
    Stalk,
}

/// Everything the builders of a near plant read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    /// The rule it grows by.
    pub habit: Habit,
    /// Height of the whole plant in metres.
    pub height: f32,
    /// Radius of its trunk in metres above the root flare: the radius of its collider.
    pub girth: f32,
    /// Share of its height that is bare trunk; for a stalk, the height of its caps in metres.
    pub bole: f32,
    /// Radius of its crown in metres.
    pub reach: f32,
    /// Length in metres of the leader bough of a spreading or weeping tree, the one that carries the top of
    /// its crown.
    pub leader: f32,
    /// Unit direction of its main stem.
    pub axis: Vec3,
    /// How far its leaves and tips hang, 0 to 1.
    pub droop: f32,
    /// Boughs, shoots, canes or straps.
    pub arms: u32,
    /// How dense its crown is, 1 to 4.
    pub layers: u32,
    /// How dense its foliage is, 0 (open, the sky shows through) to 1 (a full crown with an inner mass).
    pub mass: f32,
    /// Radius in metres of one clump of leaves of its crown, the radius of a clump of its far look.
    pub clump: f32,
    /// Girth of its trunk against the stout one of a small tree, 1 down to about a third for a giant: its
    /// leaf cards are as much smaller against its crown, and it carries more of them.
    pub slim: f32,
    /// Its bark.
    pub bark: Bark,
    /// Its leaf tile.
    pub leaf: Leaf,
    /// Length of one leaf card in metres; for a rosette, the width of a strap.
    pub leaf_size: f32,
    /// Linear RGB of its wood.
    pub stem: [f32; 3],
    /// Linear RGB of its leaves, or none while it stands bare.
    pub leaves: Option<[f32; 3]>,
    /// Linear RGB of its flowers, in flower.
    pub flowers: Option<[f32; 3]>,
    /// Linear RGB of its fruit, in fruit.
    pub fruit: Option<[f32; 3]>,
    /// Snow lies on its boughs.
    pub snow: bool,
    /// Its age: 0 young, 1 grown, 2 old.
    pub age: u8,
    /// Seed of its jitter.
    pub seed: u32,
}

/// Returns a stable value in `[-1, 1]` for draw number `i` of `seed`.
pub fn jitter(seed: u32, i: u32) -> f32 {
    let h = (i ^ seed).wrapping_mul(0x85EB_CA6B);
    let h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE35);
    ((h >> 8) & 0xFFFF) as f32 / 32767.5 - 1.0
}

/// Returns the recipe every grown look starts from: its colours, its age, its seed, the lean of its species
/// and the middle of every other range.
fn plain(look: &Look) -> Recipe {
    let (d, age) = (look.dials, look.variant.min(2));
    let seed = (u32::from(look.variant) + 1).wrapping_mul(0x9E37_79B9)
        ^ u32::from(d.architecture).wrapping_mul(0x85EB_CA6B)
        ^ (u32::from(d.kind.rank) + 1).wrapping_mul(0xC2B2_AE35);
    let (turn, (sin, cos)) = (jitter(seed, 60) * PI, d.kind.lean.sin_cos());
    Recipe {
        habit: Habit::Spreading,
        height: TALL,
        girth: 0.24,
        bole: 0.5,
        reach: 1.0,
        leader: 0.525,
        axis: Vec3::new(sin * turn.cos(), cos, sin * turn.sin()),
        droop: d.kind.droop,
        arms: u32::from(d.kind.branches),
        layers: u32::from(d.form.layers.clamp(1, 4)),
        mass: 0.0,
        clump: 0.0,
        slim: 1.0,
        bark: Bark::Furrowed,
        leaf: Leaf::Spray,
        leaf_size: 0.5,
        stem: d.paint.stem,
        leaves: d.paint.leaves,
        flowers: d.paint.flowers,
        fruit: d.paint.fruit,
        snow: false,
        age,
        seed,
    }
}

/// Returns the habit, the bark and the leaf of a tree of `form` and `kind`: a conifer with plated bark and
/// needles in the cold, a weeping tree where its species droops, smooth bark under wax, single broad leaves
/// where leaves are large, and lobed or plain leaves by species.
fn wear(form: &Form, kind: &Kind) -> (Habit, Bark, Leaf) {
    if form.needles {
        return (Habit::Excurrent, Bark::Plated, Leaf::Needles);
    }
    let habit = [Habit::Spreading, Habit::Weeping][usize::from(kind.droop > 0.6)];
    let bark = [Bark::Furrowed, Bark::Smooth][usize::from(form.wax)];
    let leaf = match (form.leaf > 1.0, kind.rank % 2 == 1) {
        (true, _) => Leaf::Broad,
        (false, true) => Leaf::Lobed,
        (false, false) => Leaf::Spray,
    };
    (habit, bark, leaf)
}

/// Returns the recipe of the tree of `look`, with the girth, the bole, the crown and the leaf clumps of its
/// plain mesh: a tall tree is slender, spreads less for its height and wears smaller leaf cards against its
/// size, a dense one starts its crown lower, and a heavy world makes its trunk stouter. Its trunk top and its
/// leader end where the trunk top and the top clump of the plain mesh stand, so the near crown is as tall.
fn tree(look: &Look) -> Recipe {
    let (form, kind) = (look.dials.form, look.dials.kind);
    let age = usize::from(look.variant.min(2));
    let (crown, tall) = ([0.75, 1.0, 1.15][age], [0.85, 1.0, 1.1][age]);
    let slim = slim(look.dials.stature(look.variant));
    let width = (0.6 + 0.65 * kind.spread) * crown * narrow(slim);
    let mass = look.dials.crown(look.variant);
    let girth = [0.24, 0.5][usize::from(form.store)] * girth(&look.dials, look.variant);
    let (habit, bark, leaf) = wear(&form, &kind);
    let arms = u32::from(kind.branches.clamp(2, 5));
    let leafy = usize::from(!form.needles);
    Recipe {
        habit,
        height: TALL * tall,
        girth: girth * [0.55, 1.0, 1.35][age],
        bole: [
            0.22 - 0.08 * mass,
            share(&look.dials, look.variant) / tall - 0.2,
        ][leafy],
        reach: width + [0.0, 0.5][leafy],
        leader: LEADER * clump(&look.dials, look.variant) * crown,
        arms: [arms.min(3), arms, arms + 1][age],
        mass,
        clump: clump(&look.dials, look.variant) * crown,
        slim,
        bark,
        leaf,
        leaf_size: (0.45 + 0.2 * form.leaf.min(1.4)) * slim,
        ..plain(look)
    }
}

/// Returns the recipe of the rosette of `look`: as many straps, as long, as wide and as arched as its plain
/// mesh, on a short trunk when it is old and of a branching species.
fn rosette(look: &Look) -> Recipe {
    let (form, kind, age) = (look.dials.form, look.dials.kind, look.variant.min(2));
    let grow = GROW[usize::from(age)];
    let count = 4 + u32::from(kind.leaves) + u32::from(age == 2) - 2 * u32::from(age == 0);
    let trunk = age == 2 && kind.branches >= 3;
    Recipe {
        habit: Habit::Rosette,
        height: (0.75 - 0.35 * kind.droop - 0.15 * kind.spread) * grow,
        girth: if form.store { 0.25 * grow } else { 0.0 },
        bole: if trunk { 0.6 } else { 0.0 },
        reach: (0.4 + 0.25 * kind.spread) * grow,
        arms: 2 * count.min(12),
        bark: Bark::Ringed,
        leaf: Leaf::Blade,
        leaf_size: (0.06 + 0.18 * form.leaf.min(1.4)) * grow,
        ..plain(look)
    }
}

/// Returns the recipe of the stalk and cap of `look`: stalks as thick, caps as wide and as tall as its plain
/// mesh.
fn stalk(look: &Look) -> Recipe {
    let (form, kind, age) = (
        look.dials.form,
        look.dials.kind,
        usize::from(look.variant.min(2)),
    );
    let (wide, tall) = [(0.55, 1.6), (1.0, 1.0), (1.2, 0.8)][age];
    let shoots = u32::from(kind.branches.saturating_sub(2)).min(2);
    Recipe {
        habit: Habit::Stalk,
        height: 3.0,
        girth: [0.2, 0.42][usize::from(form.store)] * GROW[age],
        bole: (0.45 + 0.6 * kind.droop) * tall,
        reach: 1.3 * (0.8 + 0.2 * form.leaf.min(1.4)) * (0.6 + 0.45 * kind.spread) * wide,
        arms: 1 + shoots * u32::from(age > 0),
        bark: Bark::Smooth,
        leaf: Leaf::Plain,
        ..plain(look)
    }
}

/// Returns the recipe of the near look of `look`, or nothing for an architecture that keeps its plain mesh:
/// mats, vines, bulbs, kelp and crystals.
pub fn of_look(look: &Look) -> Option<Recipe> {
    match look.dials.architecture {
        0 => Some(tree(look)),
        1 => Some(rosette(look)),
        5 => Some(stalk(look)),
        _ => None,
    }
}
