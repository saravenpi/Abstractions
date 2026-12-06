//! Cries of pain and of attack. An animal struck by a blow cries once for it, a yelp, a scream or a
//! roar by the weight of the blow; a burst of blows in [`SORE`] seconds, the pellets of one shot,
//! makes one cry. An animal that winds up an attack barks or roars, which tells the attack is coming:
//! every attack barks, and the chained blows of one combo bark once.
//! A blow that kills makes no cry here: the death cry is the hearing's. Both are local, as the blows
//! and the swings they come from are; each cry moves the mouth of the animal that makes it.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::hear::heard;
use super::sing::Sung;
use super::tune::{HALF_LEVEL, SORE};
use crate::audio::spatial::tune::CALL;
use crate::audio::{AudioCue, Call, Origin, Sound};
use crate::combat::{Hit, Phase, Swing, Weight};
use crate::fauna::Dead;
use crate::fauna::beast::Beast;
use crate::life::Species;
use crate::life::signs::calls::{Calling, Cry, rhythm, voice};
use crate::space::{Anchor, Clock};
use crate::world::Terrain;

/// What the cries read and write.
#[derive(SystemParam)]
pub struct Cries<'w, 's> {
    clock: Res<'w, Clock>,
    terrain: Res<'w, Terrain>,
    anchor: Res<'w, Anchor>,
    sung: ResMut<'w, Sung>,
    beasts: Query<'w, 's, &'static Beast, Without<Dead>>,
    parents: Query<'w, 's, &'static ChildOf>,
    sounds: MessageWriter<'w, Sound>,
}

/// The animals that cried lately, in pain or in attack, and the universe time they did.
#[derive(Default)]
pub struct Sore(Vec<(Entity, f64)>);

/// Returns how hard a blow of `weight` pushes a cry of pain.
pub fn force(weight: Weight) -> u8 {
    match weight {
        Weight::Light => 1,
        Weight::Heavy => 2,
        Weight::Crushing => 3,
    }
}

impl Cries<'_, '_> {
    /// Returns the living animal `on` is, or the one it is a part of.
    fn struck(&self, on: Entity) -> Option<Entity> {
        if self.beasts.contains(on) {
            return Some(on);
        }
        let root = self.parents.get(on).ok()?.parent();
        self.beasts.contains(root).then_some(root)
    }

    /// Returns where the voice of `beast` of `species` comes from: its head, with the reach its size
    /// gives it.
    fn mouth(&self, beast: &Beast, species: &Species) -> Origin {
        let head = beast.motion.root.at + Vec3::Y * species.body.height;
        let reach = CALL * HALF_LEVEL * species.history.mass.max(1e-3).cbrt();
        Origin::At(self.anchor.to_render(beast.spot.planet(head)), reach)
    }

    /// Sends the cry `cry` of the animal `who`, pushed by `force`, from its head, and keeps it for
    /// the singing.
    fn cry(&mut self, who: Entity, cry: Cry, force: u8) {
        let globe = self.terrain.globe().clone();
        let (Some(life), Ok(beast)) = (globe.life(), self.beasts.get(who)) else {
            return;
        };
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            return;
        };
        let (herd, slot) = beast.lead.key();
        let now = self.clock.seconds;
        let calling = Calling {
            herd,
            species: beast.index,
            slot,
            cry,
            at: now,
        };
        let sound = voice(species, life.rung);
        let from = self.mouth(beast, species);
        let call = Call {
            force,
            ..heard(&calling, sound, species.history.mass)
        };
        self.sounds.write(Sound {
            cue: AudioCue::Call(call),
            from,
        });
        let tempo = rhythm(&sound, cry);
        self.sung
            .remember(now, std::iter::once(calling), |_| Some(tempo));
    }
}

/// Makes each animal struck by a blow that neither killed it nor met a guard cry in pain, once per
/// [`SORE`] seconds, by the weight of the blow.
pub fn pain(mut cries: Cries, mut hits: MessageReader<Hit>, mut sore: Local<Sore>) {
    let now = cries.clock.seconds;
    sore.0.retain(|(_, at)| now - at < f64::from(SORE));
    for hit in hits.read() {
        if hit.killed || hit.guarded {
            continue;
        }
        let Some(who) = cries.struck(hit.on) else {
            continue;
        };
        if sore.0.iter().any(|(e, _)| *e == who) {
            continue;
        }
        sore.0.push((who, now));
        cries.cry(who, Cry::Pain, force(hit.weight));
    }
}

/// The animals in the middle of an attack: told its wind-up or its blow and not yet its recovery.
#[derive(Default)]
pub struct Midway(Vec<Entity>);

impl Midway {
    /// Takes in `swing` and returns whether it is the wind-up of a new attack: one its animal
    /// begins after a recovery or from rest, not a chained blow winding up straight after a blow.
    fn begins(&mut self, swing: &Swing) -> bool {
        let chained = self.0.contains(&swing.by);
        match swing.phase {
            Phase::Recover => self.0.retain(|&e| e != swing.by),
            _ if !chained => self.0.push(swing.by),
            _ => {}
        }
        swing.phase == Phase::Windup && !chained
    }
}

/// Makes each animal that winds up an attack bark it, or roar it when the attack is heavy: every new
/// attack barks, however soon after the last, and the chained blows of one combo, which wind up
/// again straight after a blow with no recovery between, bark once.
pub fn bark(mut cries: Cries, mut swings: MessageReader<Swing>, mut midway: Local<Midway>) {
    midway.0.retain(|&e| cries.beasts.contains(e));
    for swing in swings.read() {
        if midway.begins(swing) && cries.beasts.contains(swing.by) {
            cries.cry(swing.by, Cry::Attack, if swing.heavy { 3 } else { 2 });
        }
    }
}
