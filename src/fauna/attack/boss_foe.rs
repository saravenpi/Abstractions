//! Who the largest animal of a planet goes for, and its growl. In a session one machine steers the
//! animal: it picks the robot nearest the animal, its own or the one of another player, and the attack
//! aims at that robot on every machine. Each machine judges only the hits on its own robot, against
//! the animal as it draws it, so a player is struck by what that player sees.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::boss::BossCtx;
use super::boss_arc::range;
use super::boss_mind::{BossMind, BossSpecial};
use super::fight::moves::tune::{POUNCE_FAR, ROAR_REACH};
use super::tune::{CHARGE_FAR, SPIT_NEAR, WAVE_REACH};
use crate::audio::spatial::tune::CALL;
use crate::audio::{AudioCue, Call, Origin, Sound};
use crate::avatar::Avatar;
use crate::fauna::beast::Beast;
use crate::fauna::signs::tune::HALF_LEVEL;
use crate::fauna::sync::RemoteFauna;
use crate::life::signs::calls::{Cry, voice};
use crate::life::{Rung, Species};
use crate::player::Player;

/// The robots of the other players standing free on the planet.
type Others<'w, 's> =
    Query<'w, 's, (Entity, &'static Transform), (With<Avatar>, Without<ChildOf>, Without<Player>)>;

/// The robots an attack can go for, and which animals another machine steers.
#[derive(SystemParam)]
pub struct Foes<'w, 's> {
    /// The local robot.
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    /// The robots of the other players.
    others: Others<'w, 's>,
    /// The animals another machine steers, in a session.
    remote: Option<Res<'w, RemoteFauna>>,
}

impl Foes<'_, '_> {
    /// Returns the middle of the local robot in render space.
    pub fn robot(&self) -> Option<Vec3> {
        self.robot.single().ok().map(|t| t.translation)
    }

    /// Returns true when this machine steers the animal `key`.
    pub fn steers(&self, key: (u64, u8)) -> bool {
        !self.remote.as_deref().is_some_and(|r| r.contains(key))
    }

    /// Returns the robot the animal of `mind` at render position `from` goes for, and where it is in
    /// render space: the one of the attack it is in, while that robot is here, else the nearest of
    /// the local `robot` and the others. Nothing stands for the local robot.
    pub fn pick(&self, mind: &BossMind, from: Vec3, robot: Vec3) -> (Option<Entity>, Vec3) {
        let held = mind.foe.and_then(|e| self.others.get(e).ok());
        match (mind.active, held) {
            (Some(_), Some((entity, at))) => (Some(entity), at.translation),
            (Some(_), None) => (None, robot),
            (None, _) => {
                let far = |p: &(Option<Entity>, Vec3)| p.1.distance_squared(from);
                let others = self.others.iter().map(|(e, t)| (Some(e), t.translation));
                let all = others.chain(std::iter::once((None, robot)));
                all.min_by(|a, b| far(a).total_cmp(&far(b)))
                    .unwrap_or((None, robot))
            }
        }
    }
}

/// Sends the growl of `beast` of `species`, in the voice life at `rung` gives it, from where it
/// stands: the sound of an animal about to attack.
pub(super) fn growl(ctx: &mut BossCtx, beast: &Beast, species: &Species, rung: Rung) {
    let head = beast.motion.root.at + Vec3::Y * species.body.height;
    let call = Call {
        voice: voice(species, rung),
        cry: Cry::Threat,
        one: (beast.index % 256) as u8,
        mass: species.history.mass,
        force: 0,
    };
    let reach = CALL * HALF_LEVEL * species.history.mass.max(1e-3).cbrt();
    ctx.calls.write(Sound {
        cue: AudioCue::Call(call),
        from: Origin::At(ctx.anchor.to_render(beast.spot.planet(head)), reach),
    });
}

/// Returns true when an animal `length` metres long reaches a robot `dist` metres off along the
/// ground with `special`: a stomp and a quake when the ring of dust gets there, a charge within a run,
/// a spit within the range of its spit, a roar within its cone and a pounce within its leap; a crush,
/// a kick and a rift within the band of their kit (see [`BossSpecial::gauge`]).
pub fn reaches(special: BossSpecial, dist: f32, length: f32) -> bool {
    match special {
        BossSpecial::Stomp | BossSpecial::Quake => dist <= WAVE_REACH * length,
        BossSpecial::Charge => dist <= CHARGE_FAR + length,
        BossSpecial::Spit => dist <= SPIT_NEAR * range(length),
        BossSpecial::Roar => dist <= ROAR_REACH.0 * length,
        BossSpecial::Pounce => dist <= POUNCE_FAR * length,
        BossSpecial::Crush | BossSpecial::Kick | BossSpecial::Rift => {
            dist <= special.gauge().band.1 * length
        }
    }
}

/// Returns the attack an animal `length` metres long starts on a robot `dist` metres off along the
/// ground, among those its body is `able` to make: a stomp, else a quake, when its ring of dust
/// reaches the robot; past it a charge within its run, or for a body that cannot charge a pounce
/// within its leap; a roar within its cone; a spit within the range of its spit; or nothing.
pub fn pick_special(
    dist: f32,
    length: f32,
    able: impl Fn(BossSpecial) -> bool,
) -> Option<BossSpecial> {
    use BossSpecial::{Charge, Pounce, Quake, Roar, Spit, Stomp};
    let near = reaches(Stomp, dist, length);
    let wanted = [
        (near, Stomp),
        (near, Quake),
        (!near && reaches(Charge, dist, length), Charge),
        (
            !near && !able(Charge) && reaches(Pounce, dist, length),
            Pounce,
        ),
        (reaches(Roar, dist, length), Roar),
        (reaches(Spit, dist, length), Spit),
    ];
    let mut fit = wanted
        .into_iter()
        .filter(|&(fits, special)| fits && able(special));
    fit.next().map(|(_, special)| special)
}
