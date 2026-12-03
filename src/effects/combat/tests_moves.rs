//! Tests of the marks of what is not a blow landing: a dodge, a windup, and the shocks of the ground,
//! their dust, their shake and the chunks of a stomp.

use bevy::prelude::*;

use super::dust::{billows, chunk, raise};
use super::look::Form;
use super::moves::{dodge, glint, of_quake};
use super::tune::DEBRIS;
use super::{Quake, Shock};
use crate::effects::Look;

/// Returns a shock of `shock` of `size` metres at the origin, on level ground.
fn quake(shock: Shock, size: f32) -> Quake {
    Quake {
        at: Vec3::ZERO,
        up: Vec3::Y,
        size,
        colour: [0.4, 0.3, 0.2],
        shock,
        ground: None,
    }
}

/// A dodge draws its lines, a heavy windup a glint, a perilous one its own larger warning in a
/// ring, and every shock of the ground raises dust or mist; a stomp and a blast also lay cracks.
#[test]
fn moves_and_shocks_have_marks() {
    assert_eq!(dodge()[0].map(|s| s.form), Some(Form::Dash));
    assert_eq!(glint(false)[0].map(|s| s.form), Some(Form::Star(4)));
    let peril = glint(true);
    assert_eq!(peril[0].map(|s| s.form), Some(Form::Star(8)));
    assert_eq!(peril[1].map(|s| s.form), Some(Form::Ring));
    assert_ne!(
        peril[0].map(|s| s.colour),
        glint(false)[0].map(|s| s.colour)
    );
    for shock in [Shock::Step, Shock::Stomp, Shock::Splash, Shock::Blast] {
        assert!(billows(&quake(shock, 2.0)).count > 0, "{shock:?}");
    }
    let stomp = of_quake(&quake(Shock::Stomp, 6.0));
    assert!(stomp.iter().flatten().any(|s| s.form == Form::Cracks));
    assert_eq!(of_quake(&quake(Shock::Blast, 6.0)), stomp);
    assert!(quake(Shock::Blast, 4.0).shake(1.0) > 0.0);
}

/// A heavier footfall raises more and larger dust, and a stomp raises more again with a skirt at its
/// ring; every puff starts over its ground and rolls out from the shock.
#[test]
fn heavier_feet_raise_more_dust() {
    let [small, large] = [0.6, 2.0].map(|size| billows(&quake(Shock::Step, size)));
    assert!(small.radius < large.radius && small.count <= large.count);
    let stomp = billows(&quake(Shock::Stomp, 6.0));
    assert!(stomp.count > large.count && stomp.skirt > 0 && small.skirt == 0);
    let mut puffs = Vec::new();
    raise(&quake(Shock::Stomp, 6.0), (3, [0.5; 3], false), &mut |p| {
        puffs.push(p)
    });
    assert_eq!(puffs.len(), stomp.count + stomp.skirt);
    for p in puffs {
        assert!(p.at.y > 0.0 && p.velocity.xz().length() > 0.0 && matches!(p.look, Look::Gas));
        assert!(p.ground == (Vec3::ZERO, Vec3::Y));
    }
}

/// A stomp shakes a view near it more than one far off, and nothing past its reach; a splash never.
#[test]
fn a_stomp_shakes_less_the_farther() {
    let stomp = quake(Shock::Stomp, 4.0);
    assert!(stomp.shake(1.0) > stomp.shake(10.0) && stomp.shake(1.0) <= 1.0);
    assert_eq!(stomp.shake(100.0), 0.0);
    assert_eq!(quake(Shock::Splash, 4.0).shake(0.0), 0.0);
}

/// The chunks of a stomp fly up and out, larger for a larger stomp.
#[test]
fn a_stomp_throws_chunks_up() {
    for i in 0..DEBRIS {
        let small = chunk(&quake(Shock::Stomp, 1.0), i, 9);
        let large = chunk(&quake(Shock::Stomp, 9.0), i, 9);
        assert!(small.velocity.y > 0.0 && small.radius > 0.0);
        assert!(large.radius > small.radius && large.velocity.length() > small.velocity.length());
    }
}
