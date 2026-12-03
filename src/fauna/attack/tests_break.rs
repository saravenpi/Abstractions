//! Tests of the opening a boss gives: a poise break, a parry, a stun or a sleep ends its combo and
//! its special and starts the whole rest between two combos.

use bevy::prelude::*;

use super::boss_mind::{Beat, BossMind, BossSpecial};
use super::gesture::Flinch;
use super::poised::reel;

/// Returns a boss in the middle of a combo, charging.
fn charging() -> BossMind {
    let mut mind = BossMind::new();
    mind.plan.start(0);
    mind.plan.advance();
    mind.begin(BossSpecial::Charge, Vec3::NEG_Z, Beat::default());
    mind.special_cd = 0.0;
    mind
}

/// Returns the mind of a boss charging in a combo after a stagger with a rest stretched by `grit`,
/// and whether the stagger threw its body back.
fn staggered(grit: f32) -> (BossMind, bool) {
    let mut app = App::new();
    let boss = app.world_mut().spawn(charging()).id();
    app.add_systems(
        Update,
        move |mut commands: Commands, mut minds: Query<(Entity, &mut BossMind)>| {
            for (entity, mind) in &mut minds {
                reel(&mut commands, entity, Vec3::Z, (None, Some(mind)), grit);
            }
        },
    );
    app.update();
    let world = app.world();
    let mind = *world.get::<BossMind>(boss).expect("kept");
    (mind, world.get::<Flinch>(boss).is_some())
}

/// A poise break on a boss mid-combo ends the combo and the charge, throws it back and starts the
/// whole rest before its next combo, stretched by the grit of the "Combat" setting.
#[test]
fn a_boss_poise_break_ends_the_combo() {
    let (mind, thrown) = staggered(1.0);
    assert!(thrown);
    assert_eq!(mind.active, None);
    assert_eq!(mind.plan.combo, None);
    assert!(mind.plan.next().is_none());
    assert_eq!(mind.special_cd, mind.cooldown());
    let (relaxed, _) = staggered(1.3);
    assert!((relaxed.special_cd - 1.3 * relaxed.cooldown()).abs() < 1e-5);
}
