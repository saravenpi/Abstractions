//! The trees the checks of the near crowns grow: broadleaf trees of a chosen height, dense or open.

use bevy::prelude::*;

use super::recipe::of_look;
use super::sheet::Sheet;
use super::{Fine, grow};
use crate::life::flora::{Dials, Form, Kind, Paint};
use crate::world::propmesh::grown::Look;

/// The form of an open broadleaf tree of a world like Earth, before its height.
const OPEN: Form = Form {
    height: 4.0,
    stout: 1.0,
    layers: 1,
    leaf: 0.3,
    needles: false,
    wax: false,
    spines: false,
    store: false,
    thorns: false,
    resin: false,
    deciduous: false,
};

/// Colours of every test tree: green leaves on brown wood, out of flower.
const PAINT: Paint = Paint {
    leaves: Some([0.05, 0.3, 0.04]),
    blush: None,
    stem: [0.06, 0.035, 0.02],
    flowers: None,
    fruit: None,
};

/// Returns the look of a grown broadleaf tree `height` metres tall, with the densest foliage when `dense`
/// and the openest otherwise, at age `age`.
pub fn tree(height: f32, dense: bool, age: u8) -> Look {
    let form = match dense {
        true => Form {
            height,
            layers: 4,
            leaf: 1.0,
            ..OPEN
        },
        false => Form { height, ..OPEN },
    };
    let kind = Kind {
        leaves: if dense { 9 } else { 3 },
        ..Kind::PLAIN
    };
    let dials = Dials {
        architecture: 0,
        form,
        paint: PAINT,
        kind,
    };
    Look::first(dials, age)
}

/// Returns the triangles of `sheet`.
pub fn tris(sheet: &Sheet) -> Vec<[Vec3; 3]> {
    let corner = |i: u32| Vec3::from(sheet.points[i as usize]);
    let all = sheet.corners.as_chunks::<3>().0.iter();
    all.map(|c| [corner(c[0]), corner(c[1]), corner(c[2])])
        .collect()
}

/// Returns the near look of `look`.
pub fn near(look: &Look) -> Fine {
    grow(of_look(look).expect("a tree has a near look"))
}
