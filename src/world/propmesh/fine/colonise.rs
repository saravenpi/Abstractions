//! Space colonisation (Runions, Lane and Prusinkiewicz 2007): branches grow towards free space. Points
//! scattered through the crown pull on the nearest node within reach; each pulled node grows one step
//! towards the mean of its pulls, and a point a node reaches is spent. Branches compete for the points, so
//! the crown fills its volume unevenly, as a grown tree does, and not by a fixed rule. Girths follow the
//! pipe model: the cross section of a branch is the sum of the cross sections of the twigs it carries.

use bevy::prelude::*;

/// Most rounds of growth: past them the few points left are not worth a step.
const ROUNDS: usize = 14;

/// One node of a grown branch network.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    /// Where it stands, in metres in the frame of the plant.
    pub at: Vec3,
    /// The node it grew from, or none for a root on a bough.
    pub parent: Option<usize>,
    /// How many nodes grew from it.
    pub kids: u32,
    /// Radius in metres of the branch that ends at it.
    pub girth: f32,
}

/// How a network grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rule {
    /// Metres of one step.
    pub step: f32,
    /// Metres within which a point pulls on a node.
    pub sense: f32,
    /// Metres within which a node spends a point.
    pub kill: f32,
    /// How much each step turns up to the light, or down where it is negative, unitless.
    pub lift: f32,
    /// Most nodes, roots included.
    pub most: usize,
    /// Radius in metres of a twig at a tip.
    pub twig: f32,
}

/// Fills `pull` with the sum of the unit pulls of `points` on each of `nodes`: each point pulls only on the
/// nearest node within `sense` metres.
fn pulls(nodes: &[Node], points: &[Vec3], sense: f32, pull: &mut Vec<Vec3>) {
    pull.clear();
    pull.resize(nodes.len(), Vec3::ZERO);
    for &p in points {
        let near = nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (i, n.at.distance_squared(p)))
            .filter(|(_, d)| *d < sense * sense)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = near {
            pull[i] += (p - nodes[i].at).normalize_or_zero();
        }
    }
}

/// Grows one round under `rule`: every pulled node grows a step, and every point a new node reaches is
/// spent. Returns whether anything grew.
fn round(nodes: &mut Vec<Node>, points: &mut Vec<Vec3>, rule: &Rule, pull: &mut Vec<Vec3>) -> bool {
    pulls(nodes, points, rule.sense, pull);
    let before = nodes.len();
    for i in 0..before {
        let Some(dir) = pull[i].try_normalize().filter(|_| nodes.len() < rule.most) else {
            continue;
        };
        let dir = (dir + Vec3::Y * rule.lift).normalize_or(dir);
        nodes[i].kids += 1;
        nodes.push(Node {
            at: nodes[i].at + dir * rule.step,
            parent: Some(i),
            kids: 0,
            girth: rule.twig,
        });
    }
    let kill = rule.kill * rule.kill;
    points.retain(|p| {
        nodes[before..]
            .iter()
            .all(|n| n.at.distance_squared(*p) > kill)
    });
    nodes.len() > before
}

/// Sets the girth of every node by the pipe model, from twigs `twig` metres in radius at the tips. A node
/// always comes after the node it grew from, so one pass from the last node back carries every twig down.
fn girths(nodes: &mut [Node], twig: f32) {
    let mut area = vec![0.0; nodes.len()];
    for i in (0..nodes.len()).rev() {
        if nodes[i].kids == 0 {
            area[i] = twig * twig;
        }
        nodes[i].girth = area[i].sqrt();
        if let Some(p) = nodes[i].parent {
            area[p] += area[i];
        }
    }
}

/// Grows a network from `roots` towards `points` under `rule`, and returns its nodes, the roots first, each
/// node after the one it grew from.
pub fn colonise(roots: &[Vec3], mut points: Vec<Vec3>, rule: &Rule) -> Vec<Node> {
    let mut nodes: Vec<Node> = roots
        .iter()
        .map(|&at| Node {
            at,
            parent: None,
            kids: 0,
            girth: rule.twig,
        })
        .collect();
    let mut pull = Vec::new();
    for _ in 0..ROUNDS {
        if !round(&mut nodes, &mut points, rule, &mut pull) {
            break;
        }
    }
    girths(&mut nodes, rule.twig);
    nodes
}

/// Returns the chains of `nodes` to draw as limbs, each a list of node numbers: it starts at a root or at a
/// fork, and runs on while each node has one kid, so every fork and every tip ends a chain and starts the
/// next ones.
pub fn chains(nodes: &[Node]) -> Vec<Vec<usize>> {
    let mut kid = vec![0; nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        if let Some(p) = n.parent {
            kid[p] = i;
        }
    }
    let starts = nodes.iter().enumerate().filter_map(|(i, n)| {
        let p = n.parent?;
        (nodes[p].parent.is_none() || nodes[p].kids != 1).then_some((p, i))
    });
    starts
        .map(|(p, i)| {
            let (mut chain, mut at) = (vec![p, i], i);
            while nodes[at].kids == 1 {
                at = kid[at];
                chain.push(at);
            }
            chain
        })
        .collect()
}
