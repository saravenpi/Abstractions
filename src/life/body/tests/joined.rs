//! Tests that nothing hangs in the air on the near skins, read on their triangles: every near skin is
//! one whole, so no tooth, tine, lid, lip, nostril or tongue is apart from the part that carries it,
//! and the socket of every part lies inside the near skin of the part it grows from or on it.

use std::collections::HashMap;

use bevy::math::Vec3;

use super::every;
use super::fine::species;
use crate::life::body::fine::{Skin, skin};
use crate::life::{Plan, Species};

/// One body in this many is checked, to keep the test short.
const EVERY: u16 = 16;

/// Gap, as a share of the body length, under which two pieces count as touching.
const GAP: f32 = 0.005;

/// One triangle.
type Tri = [Vec3; 3];

/// Returns the triangles of `skin`.
fn triangles(skin: &Skin) -> Vec<Tri> {
    let corner = |i: u32| skin.points[i as usize];
    let three = skin.corners.as_chunks::<3>().0.iter();
    three
        .map(|t| [corner(t[0]), corner(t[1]), corner(t[2])])
        .collect()
}

/// Splits `tris` into pieces of triangles that share a corner, the largest first.
fn pieces(tris: &[Tri]) -> Vec<Vec<Tri>> {
    let mut root: Vec<usize> = (0..tris.len()).collect();
    let find = |root: &mut Vec<usize>, mut i: usize| {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    };
    let mut seen: HashMap<[i32; 3], usize> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        for p in t {
            let key = (*p * 1e4).round().as_ivec3().to_array();
            let first = *seen.entry(key).or_insert(i);
            let (a, b) = (find(&mut root, first), find(&mut root, i));
            root[a] = b;
        }
    }
    let mut out: HashMap<usize, Vec<Tri>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        out.entry(find(&mut root, i)).or_default().push(*t);
    }
    let mut out: Vec<Vec<Tri>> = out.into_values().collect();
    out.sort_by_key(|piece| std::cmp::Reverse(piece.len()));
    out
}

/// Returns the distance from `p` to triangle `t`.
fn distance(p: Vec3, [a, b, c]: Tri) -> f32 {
    let n = (b - a).cross(c - a);
    let edge = |u: Vec3, v: Vec3| {
        let d = v - u;
        let s = ((p - u).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0);
        p.distance(u + d * s)
    };
    let side = |u: Vec3, v: Vec3| (v - u).cross(p - u).dot(n) >= 0.0;
    let inside = n.length_squared() > 1e-12 && side(a, b) && side(b, c) && side(c, a);
    match inside {
        true => (p - a).dot(n).abs() / n.length(),
        false => edge(a, b).min(edge(b, c)).min(edge(c, a)),
    }
}

/// Returns the winding number of `tris` round `p`: about 1 inside a closed skin, 0 outside it.
fn winding(p: Vec3, tris: &[Tri]) -> f32 {
    let angle = |t: &Tri| {
        let [a, b, c] = t.map(|v| v - p);
        let (la, lb, lc) = (a.length(), b.length(), c.length());
        let below = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        2.0 * a.dot(b.cross(c)).atan2(below)
    };
    tris.iter().map(angle).sum::<f32>() / (4.0 * std::f32::consts::PI)
}

/// Returns true when `p` lies inside `tris` or within `gap` metres of them.
fn holds(p: Vec3, tris: &[Tri], gap: f32) -> bool {
    winding(p, tris).abs() > 0.5 || tris.iter().any(|&t| distance(p, t) < gap)
}

/// Returns how many pieces of `tris` do not reach its largest piece through pieces that touch: a
/// corner of one inside the other or within `gap` metres of it.
fn loose(tris: &[Tri], gap: f32) -> usize {
    let pieces = pieces(tris);
    let touch = |a: &[Tri], b: &[Tri]| a.iter().flatten().any(|&p| holds(p, b, gap));
    let mut held = vec![false; pieces.len()];
    if let Some(first) = held.first_mut() {
        *first = true;
    }
    let mut grew = true;
    while grew {
        grew = false;
        for i in 0..pieces.len() {
            let (a, b) = (pieces[i].as_slice(), |j: usize| pieces[j].as_slice());
            let meets = |j: usize| touch(a, b(j)) || touch(b(j), a);
            let joins = (0..pieces.len()).any(|j| held[j] && meets(j));
            if !held[i] && joins {
                (held[i], grew) = (true, true);
            }
        }
    }
    held.iter().filter(|h| !**h).count()
}

/// Checks the near skins of `species` of `form`: each is one whole, and the socket of each part lies
/// in or on the near skin of its parent. Returns how many sockets it checked.
fn whole(species: &Species, form: (Plan, u8)) -> usize {
    let body = &species.body;
    let gap = GAP * body.length.max(0.02);
    let near = |i: usize| skin(species, i).map(|s| triangles(&s)).unwrap_or_default();
    let skins: Vec<Vec<Tri>> = (0..body.parts.len()).map(near).collect();
    let mut checked = 0;
    for (i, part) in body.parts.iter().enumerate() {
        let apart = loose(&skins[i], gap);
        let name = format!(
            "{form:?} {:?} part {i}, a {:?}",
            species.role.guild, part.kind
        );
        assert_eq!(
            apart, 0,
            "{name}: {apart} pieces of its near skin are apart"
        );
        let Some(host) = part.parent.map(usize::from) else {
            continue;
        };
        assert!(
            holds(part.socket, &skins[host], gap),
            "{name}: its socket is off the near skin of its {:?}, body {} m",
            body.parts[host].kind,
            body.length
        );
        checked += 1;
    }
    checked
}

/// On the near skins of one body in sixteen of every plan and archetype, nothing is apart: each skin
/// is one whole with its teeth, tines, lids and tongue, and each part is rooted in or on its parent.
#[test]
fn near_skins_are_whole_and_rooted_in_their_parents() {
    let (mut index, mut checked) = (0u16, 0);
    every(|body, form, role| {
        index += 1;
        if index % EVERY == 0 {
            checked += whole(&species(body, role, index % 97), form);
        }
    });
    assert!(checked > 1_500, "only {checked} near sockets checked");
}
