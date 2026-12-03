//! Tests of the marks of what is not a blow landing: a dodge, a windup, and the shocks of the ground,
//! their shake and the chunks of a stomp.

use bevy::prelude::*;

use super::draw::chunk;
use super::look::Form;
use super::moves::{dodge, glint, of_quake};
use super::tune::DEBRIS;
use super::{Quake, Shock};

/// Returns a shock of `shock` of `size` metres at the origin, on level ground.
fn quake(shock: Shock, size: f32) -> Quake {
    Quake {
        at: Vec3::ZERO,
        up: Vec3::Y,
        size,
        colour: [0.4, 0.3, 0.2],
        shock,
    }
}

/// A dodge draws its lines, a heavy windup a glint, a perilous one its own larger warning in a
/// ring, and every shock of the ground a mark.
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
        assert!(of_quake(&quake(shock, 2.0))[0].is_some());
    }
    let stomp = of_quake(&quake(Shock::Stomp, 6.0));
    assert!(stomp.iter().flatten().any(|s| s.form == Form::Cracks));
    assert_eq!(of_quake(&quake(Shock::Blast, 6.0)), stomp);
    assert!(quake(Shock::Blast, 4.0).shake(1.0) > 0.0);
}

/// A heavier footfall raises more and larger dust.
#[test]
fn heavier_feet_raise_more_dust() {
    let [small, large] = [0.6, 2.0].map(|size| of_quake(&quake(Shock::Step, size))[0]);
    let (small, large) = (small.expect("dust"), large.expect("dust"));
    assert!(small.size < large.size);
    match (small.form, large.form) {
        (Form::Puffs(a), Form::Puffs(b)) => assert!(a < b),
        other => panic!("puffs expected, got {other:?}"),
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
