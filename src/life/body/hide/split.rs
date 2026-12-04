//! A hide cut into one piece per finish, so each covering is drawn with its own material: every
//! triangle goes to the finish most of its corners have, and each piece keeps only its own points.

use super::Hide;

/// Returns the finish of the triangle `t` among `finishes`: the one two of its corners share, else
/// the finish of its first corner.
fn majority(finishes: &[u8], t: &[u32]) -> u8 {
    let [a, b, c] = [0, 1, 2].map(|k| finishes.get(t[k] as usize).copied().unwrap_or(0));
    if b == c { b } else { a }
}

/// Copies point `i` of `hide`, with everything it carries, to the end of `out`.
fn take(hide: &Hide, i: usize, out: &mut Hide) {
    out.points.push(hide.points[i]);
    out.normals.push(hide.normals[i]);
    out.joints.push(hide.joints[i]);
    out.weights.push(hide.weights[i]);
    out.colours.extend(hide.colours.get(i));
    out.finishes.extend(hide.finishes.get(i));
}

/// Returns the piece of `hide` made of the triangles whose finish in `of` is `finish`.
fn piece(hide: &Hide, of: &[u8], finish: u8) -> Hide {
    let mut index = vec![u32::MAX; hide.points.len()];
    let mut out = Hide {
        parts: hide.parts,
        cell: hide.cell,
        ..Hide::default()
    };
    let triangles = hide.corners.as_chunks::<3>().0.iter().zip(of);
    for (t, _) in triangles.filter(|(_, f)| **f == finish) {
        for &c in t {
            let slot = &mut index[c as usize];
            if *slot == u32::MAX {
                *slot = out.points.len() as u32;
                take(hide, c as usize, &mut out);
            }
            out.corners.push(*slot);
        }
    }
    out
}

/// Returns the pieces of `hide`, one per finish its triangles take, each with its finish, in the
/// order of the finishes. A hide not yet painted is one piece of finish 0.
pub fn split(hide: &Hide) -> Vec<(u8, Hide)> {
    let finishes: Vec<u8> = hide
        .corners
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| majority(&hide.finishes, t))
        .collect();
    let mut kinds = finishes.clone();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
        .into_iter()
        .map(|f| (f, piece(hide, &finishes, f)))
        .collect()
}
