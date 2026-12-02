//! What ailments do while they last: poison and fire drain the health of the animal every frame on
//! every machine, as a blow told by the hunt does. The machine that steers it also breaks off its
//! attack while it is stunned or asleep, and a boss its combo and its special, with the whole rest
//! after; it calms its anger while it sleeps and lays it dead when the drain kills it. The ailment
//! goes once every timer has run out.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::combat::Ailing;
use crate::combat::ail::size;
use crate::craft::matter::Grade;
use crate::fauna::attack::{break_off, stagger, steered};
use crate::fauna::senses::Health;
use crate::fauna::{Attacking, Beast, BossMind, Dead, Grit, Herds, RemoteFauna, slay};
use crate::space::Clock;
use crate::world::Terrain;

/// What the ailments read besides the animals.
#[derive(SystemParam)]
pub struct Sick<'w> {
    /// The frame time.
    time: Res<'w, Time>,
    /// Universe time, for the death of an animal the drain kills.
    clock: Res<'w, Clock>,
    /// The planet underfoot.
    terrain: Res<'w, Terrain>,
    /// The kill ledger and the carcasses.
    herds: ResMut<'w, Herds>,
    /// The animals another machine steers, in a session.
    remote: Option<Res<'w, RemoteFauna>>,
    /// How long the rest of a boss lasts, from the "Combat" setting.
    grit: Option<Res<'w, Grit>>,
}

/// The living animals with an ailment, and the attack each may be in.
type Ill<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Beast,
        &'static mut Ailing,
        Option<&'static mut Attacking>,
        Option<&'static mut BossMind>,
    ),
    Without<Dead>,
>;

/// Holds `beast` that `ail` ails, on the machine that steers it: a stunned or sleeping animal breaks
/// off its `attack`, a boss its combo and its special with the whole rest stretched by `grit` from
/// the moment it wakes, and a sleeping one forgets its anger.
fn calm(
    beast: &mut Beast,
    ail: &Ailing,
    (attack, mind): (Option<Mut<Attacking>>, Option<Mut<BossMind>>),
    grit: f32,
) {
    if ail.sleep > 0.0 {
        beast.wits.provoked = 0.0;
    }
    if let Some(mut attack) = attack.filter(|_| ail.held()) {
        stagger(&mut attack);
    }
    if let Some(mut mind) = mind.filter(|_| ail.held()) {
        break_off(&mut mind, grit);
    }
}

/// Returns the joules a second `ail` drains from an animal of `mass` kilograms: its share of the
/// health of an ordinary body of that mass, without the extra health of a boss, cut by its size.
pub fn loss(ail: &Ailing, mass: f32) -> f32 {
    ail.drain() * size(mass) * Health::of(mass).max
}

/// Returns the mass of `beast` in kilograms, from its species on the planet of `terrain`.
fn mass_of(terrain: &Terrain, beast: &Beast) -> Option<f32> {
    let life = terrain.globe().life()?;
    life.species
        .get(usize::from(beast.index))
        .map(|s| s.history.mass)
}

/// Drains the health of every ailing animal by its poison and fire, less for a larger body, holds the ones this machine
/// steers, lays dead the ones the drain kills here, and runs the timers down.
pub fn tick(mut commands: Commands, mut sick: Sick, mut ill: Ill) {
    let dt = sick.time.delta_secs();
    let grit = sick.grit.as_deref().map_or(1.0, |grit| grit.0);
    for (entity, mut beast, mut ail, attack, mind) in &mut ill {
        let steers = steered(&beast, sick.remote.as_deref());
        let full = ail.drain() * beast.wits.health.max;
        let lost = mass_of(&sick.terrain, &beast).map_or(full, |kg| loss(&ail, kg));
        let killed = beast.wits.health.hurt(lost * dt);
        if steers {
            calm(&mut beast, &ail, (attack, mind), grit);
        }
        ail.tick(dt);
        if killed && steers {
            let (herds, now) = (&mut *sick.herds, sick.clock.seconds);
            slay(
                &mut commands,
                (entity, &mut beast),
                (herds, now),
                (&sick.terrain, Grade::Poor),
            );
        }
        if killed || ail.over() {
            commands.entity(entity).remove::<Ailing>();
        }
    }
}
