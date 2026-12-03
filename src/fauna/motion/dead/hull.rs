//! The shape of a body for its death: the part each part hangs from, the corners of each mesh, which
//! parts hang limp and which ride rigidly on the part they hang from, as the standing body holds them.

use std::cmp::Ordering;

use bevy::math::{Quat, Vec3};

use super::super::frame::Role;
use super::super::pose::Placed;
use super::super::rest::Frame;
use super::super::rig::Motion;
use super::pill::{Pill, all};
use crate::life::body::shape::geometry;
use crate::life::body::{Body, Part};

/// What a body is made of, for its fall.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// The part each part hangs from, none for the root; a part with no parent hangs from the root.
    pub parents: Vec<Option<usize>>,
    /// Whether each part hangs limp: a bone of a leg, a link of a chain, the head or a wing.
    pub limp: Vec<bool>,
    /// The corners of the drawn mesh of each part, in its own frame, each once.
    pub own: Vec<Vec<Vec3>>,
    /// The corners of the root and of each limp part with every part that rides rigidly on it, in its
    /// own frame; empty for a part that rides on another.
    pub group: Vec<Vec<Vec3>>,
    /// Each part where it hangs from its parent as the standing body holds it, the root in the body frame.
    pub held: Vec<Placed>,
    /// The axis each part lies along in its own frame.
    pub axes: Vec<Vec3>,
    /// The role of each part.
    pub roles: Vec<Role>,
    /// The capsule of the torso and of each limb part, in its own frame.
    pub pills: Vec<Option<Pill>>,
    /// The parts each part is joined to by build, as a bit set: never pushed apart.
    pub joined: Vec<u64>,
}

/// Returns the part each part of `body` hangs from: none for the root, the root for any other part
/// with no parent before it.
fn parents(body: &Body) -> Vec<Option<usize>> {
    let parent = |(i, part): (usize, &Part)| {
        (i > 0).then(|| part.parent.map(usize::from).filter(|&p| p < i).unwrap_or(0))
    };
    body.parts.iter().enumerate().map(parent).collect()
}

/// Returns whether a part of `role` hangs limp once the body is dead.
fn loose(role: Role) -> bool {
    matches!(
        role,
        Role::Bone(..) | Role::Link(..) | Role::Head | Role::Wing(_)
    )
}

/// Returns each corner of the mesh of `part` drawn at `scale`, once.
fn corners(part: &Part, scale: Vec3) -> Vec<Vec3> {
    let soup = geometry(part);
    let mut points: Vec<Vec3> = soup
        .faces
        .iter()
        .flat_map(|face| face.corners)
        .map(|corner| corner * scale)
        .collect();
    let order = |a: &Vec3, b: &Vec3| {
        a.to_array()
            .partial_cmp(&b.to_array())
            .unwrap_or(Ordering::Equal)
    };
    points.sort_by(order);
    points.dedup();
    points
}

/// Returns the corners of each group of the body posed `standing`: each part's own corners `own` in the
/// frame of the nearest limp part or root it rides on, `parents` and `limp` telling which that is.
fn groups(
    standing: &[Placed],
    (parents, limp): (&[Option<usize>], &[bool]),
    own: &[Vec<Vec3>],
) -> Vec<Vec<Vec3>> {
    let mut owner = vec![0usize; standing.len()];
    let mut groups = vec![Vec::new(); standing.len()];
    for j in 0..standing.len() {
        owner[j] = match parents[j] {
            Some(p) if !limp[j] => owner[p],
            _ => j,
        };
        let (base, turn, _) = standing[owner[j]];
        let (at, rot, _) = standing[j];
        let back = turn.inverse();
        groups[owner[j]].extend(own[j].iter().map(|&c| back * (at + rot * c - base)));
    }
    groups
}

/// Returns each part of `pose` where it hangs from its parent of `parents`: its place and turn in the
/// frame of that parent, the root as it is.
pub fn locals(pose: &[Placed], parents: &[Option<usize>]) -> Vec<Placed> {
    let local = |(&(at, rot, scale), parent): (&Placed, &Option<usize>)| match parent
        .and_then(|p| pose.get(p))
    {
        Some(&(base, turn, _)) => {
            let back = turn.inverse();
            (back * (at - base), back * rot, scale)
        }
        None => (at, rot, scale),
    };
    pose.iter().zip(parents).map(local).collect()
}

/// Returns the height of the lowest of `points` of a part placed at `at` and turned by `rot`, or
/// infinity when there are none.
pub fn lowest(points: &[Vec3], (at, rot): (Vec3, Quat)) -> f32 {
    points
        .iter()
        .map(|&p| at.y + (rot * p).y)
        .fold(f32::INFINITY, f32::min)
}

impl Shape {
    /// Returns the shape of `body` with the frame `frame`, posed `standing` in its body frame.
    pub fn of(body: &Body, frame: &Frame, standing: &[Placed]) -> Self {
        let parents = parents(body);
        let limp: Vec<bool> = frame
            .roles
            .iter()
            .enumerate()
            .map(|(i, &role)| i > 0 && loose(role))
            .collect();
        let own: Vec<Vec<Vec3>> = body
            .parts
            .iter()
            .zip(standing)
            .map(|(part, placed)| corners(part, placed.2))
            .collect();
        let (pills, joined) = all(&frame.roles, &own, standing, &parents);
        Self {
            group: groups(standing, (&parents, &limp), &own),
            held: locals(standing, &parents),
            parents,
            limp,
            own,
            axes: frame.axes.clone(),
            roles: frame.roles.clone(),
            pills,
            joined,
        }
    }

    /// Returns the shape of `body` standing still at the origin of its body frame, facing -Z, as the
    /// individual `key` stands.
    pub fn stood(body: &Body, key: u64) -> Self {
        let motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, key);
        Self::of(body, &motion.frame, &motion.pose(body))
    }
}
