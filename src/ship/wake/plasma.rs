//! The wake of an entry, around the glowing sheath of `crate::render::heat`: a glowing trail laid
//! from the nose along the path of the ship, tapering and cooling from the colour of the shock to a
//! dim red behind it; puffs of hot gas peeling off the nose, swelling and cooling as the ship leaves
//! them; and embers of the heat shield, short glowing streaks stretched along their flight. All of them
//! are soft sprites of `crate::effects`, placed from the pose of the hull on this frame, so nothing
//! lags the ship or detaches from it as a card.
//!
//! The look follows what an entry shows: a thin bright cap at the nose and a long ionised wake that
//! fades slowly, with ablation shedding embers (<https://en.wikipedia.org/wiki/Atmospheric_entry>);
//! white-yellow where it is hottest, orange then red as it cools
//! (<https://www.physicsforums.com/threads/hypersonic-aircraft-shock-layer-color.977307/post-6232676>).

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::condition::luck;
use crate::effects::{Look, Puff, Trail};
use crate::render::Heat;
use crate::screens::Screen;
use crate::settings::{Persistent, Settings};
use crate::ship::Ship;
use crate::space::{Anchor, Frame, Placed, up};

/// Radius in metres of the nose the wake leaves from, about the hull.
const NOSE: f32 = 4.5;

/// Nose point of `ship.glb` in hull axes where the glowing entry trail and gas puffs originate.
const NOSE_AT: DVec3 = DVec3::new(0.0, -0.38, -3.96);

/// Heat of the plasma, 0 to 1, under which the wake sheds nothing and lets its trail go.
const FROM: f32 = 0.04;

/// Embers and puffs of hot gas a second at the full heat of an entry. Calmed motion keeps a third.
const RATES: (f32, f32) = (30.0, 24.0);

/// Width of the glowing trail at the nose, as a share of the radius of the nose, at full heat.
const WIDE: f32 = 1.1;

/// Marks the glowing trail of the wake, with the anchor frame its places are kept in.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Plasma {
    /// The anchor frame the places of its trail are in.
    frame: Frame,
}

/// Embers and puffs owed, carried between frames, and a counter that seeds them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Owed {
    /// Embers owed.
    embers: f32,
    /// Puffs of hot gas owed.
    puffs: f32,
    /// Sprites shed so far.
    serial: u32,
}

/// Run condition: the plasma glows, or its trail still shows.
pub fn hot(heat: Option<Res<Heat>>, wakes: Query<(), With<Plasma>>) -> bool {
    heat.is_some_and(|heat| heat.glow.heat > FROM) || !wakes.is_empty()
}

/// Returns the linear RGB colour the wake starts at for a shock glowing in `gas`: half white, the
/// hottest of it.
pub fn start(gas: Vec3) -> [f32; 3] {
    (Vec3::ONE.lerp(gas.max(Vec3::ZERO), 0.5)).to_array()
}

/// Lays the place `nose` in `frame` on the glowing trail at `heat`, coloured `colour`: starts a trail
/// when the shock glows and none flies, starts it over when the anchor changed frame, and lets it go
/// once the glow is gone.
fn lay(
    commands: &mut Commands,
    wakes: &mut Query<(Entity, &mut Trail, &mut Plasma)>,
    (heat, colour): (f32, [f32; 3]),
    (frame, nose): (Frame, DVec3),
) {
    let Ok((entity, mut trail, mut plasma)) = wakes.single_mut() else {
        if heat > FROM {
            let trail = Trail::glowing(WIDE * NOSE * heat, colour);
            let wake = (Name::new("Entry wake"), trail, Plasma { frame });
            commands.spawn((wake, DespawnOnEnter(Screen::Title)));
        }
        return;
    };
    if heat <= 0.25 * FROM {
        commands.entity(entity).despawn();
        return;
    }
    if plasma.frame != frame {
        (plasma.frame, trail.count) = (frame, 0);
    }
    (trail.width, trail.colour) = (WIDE * NOSE * heat, colour);
    trail.push(nose);
}

/// How one kind of sprite the nose sheds looks: the share of the velocity of the ship it keeps, its
/// radius and growth in metres and metres per second, its seconds of life, its opacity at full heat and
/// its family.
pub type Shed = (f32, f32, f32, f32, f32, Look);

/// An ember of the heat shield: a small glowing streak, braked a little by the air.
pub const EMBER: Shed = (0.85, 0.06, -0.05, 0.45, 1.0, Look::Spark);

/// A puff of the hot gas of the shock: wide, swelling fast, braked more, cooling as it goes.
pub const GAS: Shed = (0.7, NOSE * 0.3, NOSE * 1.5, 0.35, 0.6, Look::Hot);

/// Returns sprite `serial` the hot nose at render `at` sheds, the ship flying at `velocity` in render
/// axes over ground whose up is `up`, the shock at `heat` in `colour`, of the kind `shape`. Each leaves
/// from a roll of the cap of the nose.
pub fn shed(
    serial: u32,
    (at, velocity, up): (Vec3, Vec3, Vec3),
    (heat, colour): (f32, [f32; 3]),
    shape: Shed,
) -> Puff {
    let (keep, radius, grow, life, alpha, look) = shape;
    let roll = |salt: u32| luck(serial.wrapping_mul(0x9e37_79b9) ^ salt) * 2.0 - 1.0;
    let (u, v) = velocity.normalize_or(up).any_orthonormal_pair();
    let cap = at + (u * roll(1) + v * roll(2)) * NOSE * 0.4;
    let scatter = (u * roll(3) + v * roll(4)) * 0.03 * velocity.length();
    let fade = if look == Look::Hot { heat } else { 1.0 };
    Puff {
        at: cap,
        velocity: velocity * keep + scatter,
        radius,
        grow,
        life: life * (1.0 + 0.3 * roll(5)),
        colour,
        alpha: alpha * fade,
        ground: (cap - up * 1.0e4, up),
        look,
    }
}

/// Adds what a shock at `heat` owes over `dt` seconds to `owed`, a third of it when `calm`, and returns
/// the kinds of the sprites now due, one at a time, embers first.
fn owe(
    owed: &mut Owed,
    heat: f32,
    (calm, dt): (bool, f32),
) -> impl Iterator<Item = (u32, Shed)> + '_ {
    let share = heat * (if calm { 1.0 / 3.0 } else { 1.0 }) * dt;
    owed.embers = (owed.embers + RATES.0 * share).min(4.0);
    owed.puffs = (owed.puffs + RATES.1 * share).min(4.0);
    std::iter::from_fn(move || {
        let shape = match (owed.embers >= 1.0, owed.puffs >= 1.0) {
            (true, _) => (&mut owed.embers, EMBER),
            (false, true) => (&mut owed.puffs, GAS),
            _ => return None,
        };
        *shape.0 -= 1.0;
        owed.serial = owed.serial.wrapping_add(1);
        Some((owed.serial, shape.1))
    })
}

/// The inputs of the wake: the time, the heat of the shock, the anchor and the settings.
type Inputs<'w> = (
    Res<'w, Time>,
    Res<'w, Heat>,
    Res<'w, Anchor>,
    Option<Res<'w, Persistent<Settings>>>,
);

/// Lays the trail of the wake at the nose of the player's ship and sheds what its heat owes this frame.
pub fn wake(
    mut commands: Commands,
    (time, heat, anchor, settings): Inputs,
    hull: Single<(&Ship, &Placed)>,
    mut wakes: Query<(Entity, &mut Trail, &mut Plasma)>,
    (mut owed, mut puffs): (Local<Owed>, MessageWriter<Puff>),
) {
    let (ship, placed) = *hull;
    let (glow, colour) = (heat.glow.heat, start(heat.glow.color));
    let nose = placed.pos + placed.rot * NOSE_AT;
    lay(
        &mut commands,
        &mut wakes,
        (glow, colour),
        (anchor.frame, nose),
    );
    let flying = ship.frame == anchor.frame;
    let velocity = if flying {
        (anchor.rotation * ship.vel).as_vec3()
    } else {
        Vec3::ZERO
    };
    let calm = settings.is_some_and(|s| s.gameplay.reduce_motion);
    let at = anchor.to_render(nose);
    let place = (at, velocity, up(&anchor, at));
    for (serial, shape) in owe(&mut owed, glow, (calm, time.delta_secs())) {
        puffs.write(shed(serial, place, (glow, colour), shape));
    }
}
