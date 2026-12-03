//! The twigs and leaves of a near broadleaf crown, grown by space colonisation from its boughs into its
//! clumps. The points that pull the twigs lie inside the clumps, which stand where the clumps of the far look
//! stand, so the crown keeps its outline and its mass when the near look takes the place of the far one.
//! The crown carries as many leaf cards as the old rule of three branches per bough gave it, so it costs
//! what it did.

use bevy::prelude::*;

use super::broad::strand;
use super::colonise::{Node, Rule, chains, colonise};
use super::crown::fill;
use super::grower::Grower;
use super::recipe::Habit;
use crate::world::propmesh::tune::{ATTRACT, REACHED, SENSE, SHELL, STEP, TWIG, TWIGS};

/// Radius in metres under which a twig is drawn three sided rather than four.
const THIN: f32 = 0.02;

/// Most radius in metres of a twig where it leaves its bough, as thick as the tip of the bough and no more.
const STOUT: f32 = 0.035;

/// Most flowers or fruit of a crown.
const BLOOMS: usize = 10;

/// One clump of a crown: its middle, and its radius in metres.
pub type Clump = (Vec3, f32);

/// Returns the points that pull the twigs of `g` into its `clumps`: [`ATTRACT`] per clump, inside the
/// clump and shaped as it is, in a shell outside its inner mass, as wide as [`SHELL`] makes it, where it has
/// one, so no leaf hides in it.
fn points(g: &Grower, clumps: &[Clump]) -> Vec<Vec3> {
    let droop = g.recipe.droop;
    let hollow = fill(g).map_or(0.0, |f| (SHELL.0 + SHELL.1 * f).min(0.8));
    let shape = Vec3::new(1.0 - 0.25 * droop, 0.62 + 0.6 * droop, 1.0 - 0.25 * droop);
    let all = clumps.iter().enumerate().flat_map(|(k, &(at, radius))| {
        (0..ATTRACT).map(move |j| {
            let n = 30_000 + k as u32 * 256 + j * 4;
            let dir = Vec3::new(g.rand(n), g.rand(n + 1), g.rand(n + 2)).normalize_or(Vec3::Y);
            let reach = hollow + (0.95 - hollow) * g.unit(n + 3).cbrt();
            at + dir * shape * radius * reach
        })
    });
    all.collect()
}

/// Grows the twigs of `g` from the middle, the far end and the tip of each of its `boughs` towards its
/// `clumps`, and returns their nodes.
fn network(g: &Grower, boughs: &[[Vec3; 4]], clumps: &[Clump]) -> Vec<Node> {
    let size = clumps.iter().map(|c| c.1).sum::<f32>() / clumps.len().max(1) as f32;
    let roots: Vec<Vec3> = boughs.iter().flat_map(|b| [b[1], b[2], b[3]]).collect();
    let rule = Rule {
        step: STEP * size,
        sense: SENSE * size,
        kill: REACHED * STEP * size,
        lift: 0.25 - 0.5 * g.recipe.droop,
        most: roots.len() + TWIGS * boughs.len(),
        twig: TWIG,
    };
    colonise(&roots, points(g, clumps), &rule)
}

/// Draws every chain of `nodes` as a limb in the bark of `g`, keeping every other node of a run as a ring,
/// and returns the nodes it drew a ring at, roots left out: the only places a leaf roots on wood.
fn limbs(g: &mut Grower, nodes: &[Node]) -> Vec<usize> {
    let mut drawn = Vec::new();
    for chain in chains(nodes) {
        let last = chain.len() - 1;
        let kept: Vec<usize> = (0..=last)
            .filter(|j| j % 2 == 0 || *j == last)
            .map(|j| chain[j])
            .collect();
        let path: Vec<Vec3> = kept.iter().map(|&n| nodes[n].at).collect();
        let (foot, tip) = (nodes[chain[1]].girth.min(STOUT), nodes[chain[last]].girth);
        g.limb(
            &path,
            (foot, tip.min(foot)),
            if foot > THIN { 4 } else { 3 },
        );
        drawn.extend_from_slice(&kept[1..]);
    }
    drawn
}

/// Shares `total` leaf cards of `g` among the drawn nodes `spots` of `nodes`, each tuft fanned along the
/// twig that ends at its node.
fn leaves(g: &mut Grower, nodes: &[Node], spots: &[usize], total: u32) {
    let n = spots.len().max(1) as u32;
    for (j, &i) in (0u32..).zip(spots) {
        let count = total * (j + 1) / n - total * j / n;
        let from = nodes[i]
            .parent
            .map_or(nodes[i].at - Vec3::Y, |p| nodes[p].at);
        let dir = (nodes[i].at - from).normalize_or(Vec3::Y) + Vec3::Y * 0.3;
        g.tuft(nodes[i].at, dir, (100 + i as u32, count));
    }
}

/// Returns at most `most` of the drawn tips among `spots` of `nodes`, spread evenly over them, each with the
/// unit direction its twig grew in.
fn ends(nodes: &[Node], spots: &[usize], most: usize) -> Vec<(Vec3, Vec3)> {
    let tips: Vec<usize> = spots
        .iter()
        .copied()
        .filter(|&i| nodes[i].kids == 0)
        .collect();
    let stride = tips.len().div_ceil(most.max(1)).max(1);
    let end = |&i: &usize| {
        let from = nodes[i]
            .parent
            .map_or(nodes[i].at - Vec3::Y, |p| nodes[p].at);
        (nodes[i].at, (nodes[i].at - from).normalize_or(Vec3::Y))
    };
    tips.iter().step_by(stride).take(most).map(end).collect()
}

/// Grows the twigs and the leaves of the crown of `g` from its `boughs` into its `clumps`, hangs a strand
/// from some of its tips on a weeping tree, three per bough, and returns the spots its flowers open on.
pub fn canopy(g: &mut Grower, boughs: &[[Vec3; 4]], clumps: &[Clump]) -> Vec<(Vec3, Vec3)> {
    let nodes = network(g, boughs, clumps);
    let spots = limbs(g, &nodes);
    let count = 4 + g.recipe.layers;
    leaves(
        g,
        &nodes,
        &spots,
        boughs.len() as u32 * 3 * (2 * count + count / 2),
    );
    if g.recipe.habit == Habit::Weeping && g.recipe.leaves.is_some() {
        for (i, (tip, _)) in (0u32..).zip(ends(&nodes, &spots, 3 * boughs.len())) {
            let length = g.recipe.height * (0.35 + 0.25 * g.unit(i + 90));
            strand(g, tip, (i, length));
        }
    }
    let up = |(at, dir): (Vec3, Vec3)| (at, (dir + Vec3::Y).normalize_or(Vec3::Y));
    ends(&nodes, &spots, BLOOMS).into_iter().map(up).collect()
}
