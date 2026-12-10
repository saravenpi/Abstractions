//! The chamfered carapace block: eight-cornered rings bevelled down from a flat top and bottom.

use bevy::math::Vec3;

use super::super::soup::Soup;

/// Returns a chamfered carapace block of half extents `half` centred on the origin: 64 triangles.
pub(super) fn block(half: Vec3) -> Soup {
    let mut soup = Soup::default();
    let rings = [
        bevel(half, half.y, 0.78),
        bevel(half, 0.68 * half.y, 1.0),
        bevel(half, -0.68 * half.y, 1.0),
        bevel(half, -half.y, 0.78),
    ];
    let poles = [Vec3::Y * half.y, Vec3::NEG_Y * half.y];
    for i in 0..8 {
        let j = (i + 1) % 8;
        soup.tri([poles[0], rings[0][i], rings[0][j]], poles[0]);
        for band in 0..3 {
            let quad = [
                rings[band][i],
                rings[band][j],
                rings[band + 1][j],
                rings[band + 1][i],
            ];
            soup.quad(quad, quad[0] + quad[2]);
        }
        soup.tri([poles[1], rings[3][i], rings[3][j]], poles[1]);
    }
    soup
}

/// Returns the eight corners of a bevelled ring at height `y`, scaled by `scale` on the extents `half`.
fn bevel(half: Vec3, y: f32, scale: f32) -> Vec<Vec3> {
    let c = 0.74_f32;
    [
        [c, 1.0],
        [-c, 1.0],
        [-1.0, c],
        [-1.0, -c],
        [-c, -1.0],
        [c, -1.0],
        [1.0, -c],
        [1.0, c],
    ]
    .into_iter()
    .map(|[x, z]| Vec3::new(x * half.x * scale, y, z * half.z * scale))
    .collect()
}
