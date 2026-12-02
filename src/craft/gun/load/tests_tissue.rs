//! Tests of the rules of each load against each tissue.

use super::tissue::{ailment, bite, take};
use super::{LOADS, Load};
use crate::life::TissueKind;

/// Every tissue, in [`TissueKind`] order.
const TISSUES: [TissueKind; 8] = [
    TissueKind::Bone,
    TissueKind::Hide,
    TissueKind::Shell,
    TissueKind::Gel,
    TissueKind::Crystal,
    TissueKind::Fibre,
    TissueKind::Resin,
    TissueKind::Gland,
];

/// Each load against each tissue gives the multiplier of its table, written out here once more.
#[test]
fn each_kind_against_each_tissue_gives_its_multiplier() {
    let expected: [(Load, [f32; 8]); 7] = [
        (Load::Plain, [1.0; 8]),
        (Load::Piercing, [1.2, 0.7, 1.5, 0.5, 1.3, 0.8, 1.0, 0.6]),
        (Load::Explosive, [0.6, 0.5, 0.8, 0.4, 1.0, 0.5, 0.6, 0.5]),
        (Load::Poison, [0.3, 0.5, 0.1, 0.5, 0.1, 0.5, 0.2, 0.6]),
        (Load::Fire, [0.4, 0.6, 0.3, 0.4, 0.2, 0.7, 0.8, 0.6]),
        (Load::Sleep, [0.2, 0.3, 0.05, 0.3, 0.05, 0.3, 0.1, 0.3]),
        (Load::Shock, [0.4, 0.5, 0.4, 0.6, 0.3, 0.4, 0.3, 0.5]),
    ];
    for (load, row) in expected {
        for (kind, share) in TISSUES.into_iter().zip(row) {
            assert_eq!(bite(load, kind), share, "{load:?} on {kind:?}");
        }
    }
}

/// A piercing round beats a plain one on shell, bone and crystal and loses to it on hide and gel.
#[test]
fn piercing_trades_flesh_for_armour() {
    for kind in [TissueKind::Shell, TissueKind::Bone, TissueKind::Crystal] {
        assert!(
            bite(Load::Piercing, kind) > bite(Load::Plain, kind),
            "{kind:?}"
        );
    }
    for kind in [TissueKind::Hide, TissueKind::Gel] {
        assert!(
            bite(Load::Piercing, kind) < bite(Load::Plain, kind),
            "{kind:?}"
        );
    }
}

/// Poison and sleep do nothing to crystal, shell or resin bodies, and take in hide.
#[test]
fn poison_does_nothing_to_crystal_and_shell() {
    let none = (false, false);
    for kind in [TissueKind::Crystal, TissueKind::Shell, TissueKind::Resin] {
        assert_eq!(ailment(Load::Poison, kind, none).poison, 0.0, "{kind:?}");
        assert_eq!(ailment(Load::Sleep, kind, none).sleep, 0.0, "{kind:?}");
    }
    assert!(ailment(Load::Poison, TissueKind::Hide, none).poison > 10.0);
    assert!(ailment(Load::Poison, TissueKind::Gland, none).poison > 15.0);
}

/// An animal with venom of its own shrugs off poison, and the largest animal keeps half of it.
#[test]
fn venomous_and_large_animals_resist() {
    let hide = TissueKind::Hide;
    assert_eq!(ailment(Load::Poison, hide, (false, true)).poison, 0.0);
    let plain = ailment(Load::Shock, hide, (false, false)).stun;
    let boss = ailment(Load::Shock, hide, (true, false)).stun;
    assert!((boss - plain * 0.5).abs() < 1e-6);
}

/// Plain, piercing and explosive rounds leave no ailment, the other loads leave one in hide.
#[test]
fn only_status_loads_leave_an_ailment() {
    for load in LOADS {
        let ail = ailment(load, TissueKind::Hide, (false, false));
        assert_eq!(!ail.over(), load.ails(), "{load:?}");
        assert_eq!(TISSUES.iter().any(|k| take(load, *k) > 0.0), load.ails());
    }
}

/// Fire takes best in resin, a shock never in resin and best in wet gel.
#[test]
fn fire_and_shock_follow_the_matter() {
    let most = |load| {
        TISSUES
            .into_iter()
            .max_by(|a, b| take(load, *a).total_cmp(&take(load, *b)))
    };
    assert_eq!(most(Load::Fire), Some(TissueKind::Resin));
    assert_eq!(most(Load::Shock), Some(TissueKind::Gel));
    assert_eq!(take(Load::Shock, TissueKind::Resin), 0.0);
}
