//! What ailments do while they last: poison and fire drain the health of the animal every frame on
//! every machine, as a blow told by the hunt does. The machine that steers it also breaks off its
//! attack while it is stunned or asleep, calms its anger while it sleeps and lays it dead when the
//! drain kills it. The ailment goes once every timer has run out.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::combat::Ailing;
use crate::craft::matter::Grade;
use crate::fauna::attack::{stagger, steered};
use crate::fauna::{Attacking, Beast, Dead, Herds, RemoteFauna, slay};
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
    ),
    Without<Dead>,
>;

/// Holds `beast` that `ail` ails, on the machine that steers it: a stunned or sleeping animal breaks
/// off its `attack`, and a sleeping one forgets its anger.
fn calm(beast: &mut Beast, ail: &Ailing, attack: Option<Mut<Attacking>>) {
    if ail.sleep > 0.0 {
        beast.wits.provoked = 0.0;
    }
    if let Some(mut attack) = attack.filter(|_| ail.held()) {
        stagger(&mut attack);
    }
}

/// Drains the health of every ailing animal by its poison and fire, holds the ones this machine
/// steers, lays dead the ones the drain kills here, and runs the timers down.
pub fn tick(mut commands: Commands, mut sick: Sick, mut ill: Ill) {
    let dt = sick.time.delta_secs();
    for (entity, mut beast, mut ail, attack) in &mut ill {
        let steers = steered(&beast, sick.remote.as_deref());
        let full = beast.wits.health.max;
        let killed = beast.wits.health.hurt(ail.drain() * full * dt);
        if steers {
            calm(&mut beast, &ail, attack);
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
