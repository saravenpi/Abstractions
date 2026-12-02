//! Skirts hung along chunk edges so neighbours of different detail show no cracks.

use bevy::prelude::*;

use crate::world::shapes::FlatMesh;

/// Returns a grid point, or the offset from a grid point to the bottom of its skirt.
type Point<'a> = &'a dyn Fn(usize, usize) -> Vec3;

/// What the skirts of a mesh that morphs to its parent take from that parent.
pub struct Far<'a> {
    /// The move of grid point `(i, j)` to where the parent draws it.
    pub shift: Point<'a>,
    /// The colour the parent gives triangle `half` of cell `(i, j)`.
    pub color: &'a dyn Fn(usize, usize, usize) -> [f32; 4],
}

/// Adds one wall from the edge `top` down to `bottom`, facing `out`, in `color`, lit as the
/// ground at its top is: a wall seen through a crack or at a grazing angle shows the tone of the
/// ground around it, not a dark side. Returns true when it wound its triangles the other way to
/// face out, which changes the order of its six vertices.
fn wall(
    mesh: &mut FlatMesh,
    top: [Vec3; 2],
    bottom: [Vec3; 2],
    color: [f32; 4],
    out: Vec3,
) -> bool {
    let ([a, b], [a2, b2]) = (top, bottom);
    let faces = (b - a).cross(b2 - a).dot(out) > 0.0;
    if faces {
        mesh.tri(a, b, b2, color);
        mesh.tri(a, b2, a2, color);
    } else {
        mesh.tri(a, b2, b, color);
        mesh.tri(a, a2, b2, color);
    }
    mesh.relight((a - a2).normalize_or(Vec3::Y));
    !faces
}

/// Adds the four skirts of a grid of `n` by `n` cells.
///
/// `at(i, j)` gives a grid point, `drop(i, j)` the offset from a grid point to the bottom of its
/// skirt and `color(i, j, half)` the color of a triangle. With `far`, every wall also gets the
/// shape it takes on the parent of the mesh: its top and its bottom move with the grid points it
/// hangs from, it keeps its light, and it takes the colour of the parent.
pub fn add(
    mesh: &mut FlatMesh,
    n: usize,
    (at, drop): (Point, Point),
    color: &dyn Fn(usize, usize, usize) -> [f32; 4],
    far: Option<&Far>,
) {
    for k in 0..n {
        let sides = [
            ([0, k], [0, k + 1], (0, k, 0), -Vec3::X),
            ([n, k], [n, k + 1], (n - 1, k, 1), Vec3::X),
            ([k, 0], [k + 1, 0], (k, 0, 0), -Vec3::Z),
            ([k, n], [k + 1, n], (k, n - 1, 1), Vec3::Z),
        ];
        for (a, b, (i, j, half), out) in sides {
            let top = [at(a[0], a[1]), at(b[0], b[1])];
            let bottom = [top[0] + drop(a[0], a[1]), top[1] + drop(b[0], b[1])];
            let turned = wall(mesh, top, bottom, color(i, j, half), out);
            if let Some(far) = far {
                let [da, db] = [a, b].map(|[i, j]| (far.shift)(i, j));
                let shifts = match turned {
                    true => [da, db, db, da, da, db],
                    false => [da, db, db, da, db, da],
                };
                mesh.morph(&shifts, None, (far.color)(i, j, half));
            }
        }
    }
}
