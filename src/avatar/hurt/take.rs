//! Taking a blow: the verdict of the defence, then the contact point picks the part, the energy and
//! the edge decide the harm, and every blow that is not dodged is told as a [`combat::Hit`].

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::super::animate::Anim;
use super::super::blow::Blow;
use super::super::own::Own;
use super::super::rig::globals;
use super::super::strike::{Held, Strike};
use super::dodge::Dodging;
use super::judge::{Defence, Verdict};
use super::plates::nearest;
use crate::combat::tune::GUARD_COST;
use crate::combat::{self, Evade, Weight};
use crate::condition::{Condition, Part, Shield, Stamina};
use crate::craft::Pack;
use crate::settings::{Combat, Persistent, Settings};

/// The body of a robot as a blow finds it.
type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        &'static GlobalTransform,
        &'static Anim,
        Option<&'static Strike>,
        Option<&'static Held>,
        Option<&'static Dodging>,
    ),
>;

/// What the robot takes blows with besides its body.
#[derive(SystemParam)]
pub struct Frame<'w> {
    /// How whole each part is.
    condition: ResMut<'w, Condition>,
    /// The energy shield, when one is worn.
    shield: Option<ResMut<'w, Shield>>,
    /// The pack, which holds the armour worn.
    pack: Option<Res<'w, Pack>>,
    /// What a guard spends.
    stamina: Option<ResMut<'w, Stamina>>,
    /// The difficulty.
    settings: Option<Res<'w, Persistent<Settings>>>,
}

/// Returns the part of the body at `placed` (its transform in render space) that a blow at `at`
/// lands on, from the segments of `anim`: the one whose plate is nearest the contact point.
pub fn struck(placed: &GlobalTransform, anim: &Anim, at: Vec3) -> Part {
    let local = placed.affine().inverse().transform_point3(at);
    nearest(local, &globals(&anim.pose)).0
}

/// Returns the joules of `blow` that reach the body after `verdict`, and whether the guard broke:
/// a block takes its share for stamina, and a guard with no stamina left breaks and takes nothing.
pub(super) fn through(blow: &Blow, verdict: Verdict, stamina: Option<&mut Stamina>) -> (f32, bool) {
    match verdict {
        Verdict::Dodged | Verdict::Parried => (0.0, false),
        Verdict::Taken => (blow.joules, false),
        Verdict::Blocked(share) => {
            let paid = stamina.is_none_or(|s| s.spend(GUARD_COST * blow.joules * share));
            match paid {
                true => (blow.joules * (1.0 - share), false),
                false => (blow.joules, true),
            }
        }
    }
}

/// Lets `joules` of a blow on `part` hit the energy shield first, then the armour worn there, then
/// the part, scaled by the difficulty.
fn harm(frame: &mut Frame, part: Part, joules: f32, cut: bool) {
    if joules <= 0.0 {
        return;
    }
    let taken = frame
        .settings
        .as_deref()
        .map_or(1.0, |s| s.gameplay.combat.taken());
    let overflow = match frame.shield.as_deref_mut() {
        Some(s) => s.absorb(joules * taken),
        None => joules * taken,
    };
    if overflow <= 0.0 {
        return;
    }
    let defense = frame.pack.as_deref().map_or(0.0, |p| p.defense_for(part));
    let reduced = overflow * (1.0 - defense).clamp(0.0, 1.0);
    frame.condition.hurt(part, reduced, cut);
}

/// Returns the hit `blow` on `body` comes to: blocked or parried, and whether it broke the guard.
fn told(blow: &Blow, body: Entity, verdict: Verdict, broke: bool) -> combat::Hit {
    combat::Hit {
        by: blow.by.unwrap_or(Entity::PLACEHOLDER),
        on: body,
        at: blow.at,
        normal: -blow.dir,
        blow: blow.kind,
        weight: Weight::of(blow.joules),
        joules: blow.joules,
        guarded: matches!(verdict, Verdict::Parried | Verdict::Blocked(_)) && !broke,
        broke,
        killed: false,
    }
}

/// Judges every blow that lands on the robot by its defence, then lets what gets through hit its
/// energy shield first, then the armour worn, then the struck part. A blow with no body falls on
/// the torso. A parry is told as an [`Evade::Parry`] against the attacker.
pub fn take(
    mut blows: MessageReader<Blow>,
    mut frame: Frame,
    own: Own,
    bodies: Bodies,
    (mut hits, mut evades): (MessageWriter<combat::Hit>, MessageWriter<Evade>),
) {
    let parry = frame
        .settings
        .as_deref()
        .map_or(Combat::Normal, |s| s.gameplay.combat)
        .parry();
    let found = own
        .body()
        .and_then(|(_, body)| Some((body, bodies.get(body).ok()?)));
    for blow in blows.read() {
        let defence = found.map_or_else(Defence::default, |(_, (_, _, strike, held, dodge))| {
            Defence::of(strike, held, dodge, parry)
        });
        let local = found.map_or(blow.dir, |(_, (placed, ..))| {
            placed.rotation().inverse() * blow.dir
        });
        let verdict = defence.against(blow.parryable).verdict(local);
        let (joules, broke) = through(blow, verdict, frame.stamina.as_deref_mut());
        let part = found.map_or(Part::Torso, |(_, (placed, anim, ..))| {
            struck(placed, anim, blow.at)
        });
        harm(&mut frame, part, joules, blow.cut);
        let Some((body, _)) = found else { continue };
        if verdict == Verdict::Parried {
            let against = blow.by.unwrap_or(Entity::PLACEHOLDER);
            evades.write(Evade::Parry { by: body, against });
        }
        if verdict != Verdict::Dodged {
            hits.write(told(blow, body, verdict, broke));
        }
    }
}
