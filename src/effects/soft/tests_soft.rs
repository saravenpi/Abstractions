//! Tests of the soft sprites: round and soft, faded where they meet their ground, rolling over it and
//! never under it, and a pool that never grows: four stomps and six splashes at once fit in it and in
//! its one mesh.

use bevy::pbr::MaterialExtension;
use bevy::prelude::*;

use super::material::Softness;
use super::pool::{Soft, Sprite};
use super::quad::{View, billboard, faded, radial};
use super::sim::advance;
use super::strip::{Strip, VERTICES};
use super::tune::{SPRITES, SUNK};
use super::{Look, Puff};
use crate::effects::combat::raise;
use crate::effects::{Quake, Shock};

/// The eye five metres in front of the origin, looking at it.
const VIEW: View = View {
    eye: Vec3::new(0.0, 0.0, 5.0),
    right: Vec3::X,
    up: Vec3::Y,
};

/// Returns a puff of `radius` metres at `at` over level ground at the origin, moving at `velocity`.
fn puff(at: Vec3, velocity: Vec3, radius: f32) -> Puff {
    Puff {
        at,
        velocity,
        radius,
        grow: 0.5,
        life: 2.0,
        colour: [0.5, 0.4, 0.3],
        alpha: 0.6,
        ground: (Vec3::ZERO, Vec3::Y),
        look: Look::Gas,
    }
}

/// Returns the sprite `puff` starts as, a tenth of the way through its life.
fn sprite(puff: &Puff) -> Sprite {
    let mut soft = Soft::default();
    soft.start(puff, Vec3::ZERO);
    let mut sprite = soft.sprites.into_iter().flatten().next().expect("a sprite");
    sprite.age = 0.2;
    sprite
}

/// A sprite is opaque at its middle and clear at its rim and its corners, and fades steadily between.
#[test]
fn alpha_is_highest_at_the_centre_and_zero_at_the_edge() {
    assert_eq!(radial(Vec2::ZERO), 1.0);
    assert_eq!(radial(Vec2::X), 0.0);
    assert_eq!(radial(Vec2::ONE), 0.0);
    let ring = |r: f32| radial(Vec2::new(r * 0.6, r * 0.8));
    assert!(ring(0.2) > ring(0.5) && ring(0.5) > ring(0.9) && ring(0.9) > 0.0);
}

/// A puff whose middle sits on its ground is clear where it meets the ground and under it, and
/// shows over it; each corner carries its height over the ground.
#[test]
fn a_sprite_on_the_ground_is_clear_where_it_meets_it() {
    let quad = billboard(&sprite(&puff(Vec3::ZERO, Vec3::ZERO, 0.5)), &VIEW);
    let (low, high) = (quad[0].fade[0], quad[2].fade[0]);
    assert!((low + 0.5).abs() < 1e-5 && (high - 0.5).abs() < 1e-5);
    let fade = quad[0].fade[1];
    assert_eq!(faded(Vec2::ZERO, 0.0, fade), 0.0);
    assert_eq!(faded(Vec2::new(0.0, -0.5), -0.25, fade), 0.0);
    assert!(faded(Vec2::new(0.0, 0.5), 0.25, fade) > 0.0);
    assert!(
        quad.iter().all(|c| c.at.z > 0.0),
        "the quad is pushed toward the eye"
    );
}

/// A puff thrown into its ground rolls out over it, slowed by the air, never sinking more than its
/// share under, and is gone at the end of its life.
#[test]
fn a_puff_rolls_over_its_ground_and_never_under_it() {
    let mut now = Some(sprite(&puff(Vec3::Y * 0.3, Vec3::new(4.0, -3.0, 0.0), 0.5)));
    let pull = Vec3::new(0.0, -9.81, 0.0);
    for _ in 0..60 {
        let Some(s) = now else { break };
        assert!(
            s.at.y >= SUNK * s.radius - 1e-4,
            "under its ground at {}",
            s.at
        );
        now = advance(s, (pull, 1.0), 1.0 / 60.0);
    }
    let s = now.expect("alive after a second");
    assert!(s.at.x > 0.5 && s.velocity.x < 4.0 * 0.5, "{s:?}");
    let ended = (0..200).try_fold(s, |s, _| advance(s, (pull, 1.0), 1.0 / 60.0));
    assert!(ended.is_none());
}

/// However many sprites start, no more than the slots live.
#[test]
fn the_pool_never_grows() {
    let mut soft = Soft::default();
    for n in 0..SPRITES * 3 {
        soft.start(&puff(Vec3::X * n as f32, Vec3::ZERO, 0.3), Vec3::ZERO);
    }
    assert_eq!(soft.sprites.len(), SPRITES);
    assert_eq!(soft.live(), SPRITES);
}

/// Four stomps of the largest animal and six splashes of spit at once all fit in the pool, none taking
/// the slot of another, and every sprite is a quad of the one mesh: one draw call.
#[test]
fn four_stomps_and_six_spits_cost_one_draw_call() {
    let quake = |shock, size, x: f32| Quake {
        at: Vec3::X * x,
        up: Vec3::Y,
        size,
        colour: [0.4, 0.3, 0.2],
        shock,
        ground: None,
    };
    let mut soft = Soft::default();
    let (mut puffs, mut marks) = (0, 0);
    let shocks = (0..4).map(|i| quake(Shock::Stomp, 19.0, i as f32));
    let splashes = (0..6).map(|i| quake(Shock::Splash, 1.5, 10.0 + i as f32));
    for (k, shock) in shocks.chain(splashes).enumerate() {
        raise(&shock, (k as u32, shock.colour, false), &mut |p| {
            soft.start(&p, Vec3::ZERO);
            puffs += 1;
        });
        marks += usize::from(shock.shock == Shock::Splash);
    }
    assert_eq!(soft.live(), puffs, "a sprite took the slot of another");
    assert!(
        puffs + marks <= SPRITES,
        "{puffs} puffs and {marks} marks for {SPRITES} slots"
    );
    let mut strip = Strip::default();
    strip.clear();
    for (i, s) in soft.sprites.iter().flatten().enumerate() {
        strip.lay(i, &billboard(s, &VIEW));
    }
    assert_eq!(strip.positions.len(), VERTICES);
}

/// The sprites stay out of the prepasses, and their pipeline strips the reads of the prepasses through the
/// shared [`crate::render::own_shading`], so a puff is lit by its own normal, not by the surface behind it.
#[test]
fn a_sprite_reads_nothing_of_the_prepasses() {
    assert!(!Softness::enable_prepass());
    assert!(include_str!("material.rs").contains("own_shading(descriptor);"));
}
