//! Tests of picking the giant fungi of a cave: a cluster goes into the pack whole as glowcaps and is noted
//! taken, a pack without room for all of it takes none, and a glowcap binds a joint.

use super::fungus::{pick, room};
use super::{Burden, Pack};
use crate::craft::matter::{GLOWCAP, Stuff};
use crate::craft::mend::supply;
use crate::world::caves::CaveFungus;
use crate::world::rocks::{RockId, Taken};

/// A cluster of three fungi.
const CLUSTER: CaveFungus = CaveFungus {
    id: RockId(7),
    caps: 3,
};

/// A cluster goes into an empty pack as a glowcap for each fungus, is noted taken, and cannot be
/// picked twice.
#[test]
fn a_cluster_is_picked_into_the_pack() {
    let (mut pack, mut taken) = (Pack::default(), Taken::default());
    let room = room(&pack, &Burden::default());
    assert!(room >= CLUSTER.caps, "{room}");
    let kilograms = pick(&CLUSTER, &mut pack, room, &mut taken).expect("picked");
    assert_eq!(pack.count_of(&Stuff::Glowcap), 3);
    assert!((kilograms - 3.0 * Stuff::Glowcap.unit_mass()).abs() < 1e-6);
    assert_eq!(taken.left(CLUSTER.id), 0.0);
    assert!(pick(&CLUSTER, &mut pack, room, &mut taken).is_none());
    assert_eq!(pack.count_of(&Stuff::Glowcap), 3);
}

/// A pack with room for fewer glowcaps than the cluster holds takes none, and the cluster stays.
#[test]
fn a_full_pack_leaves_the_cluster() {
    let (mut pack, mut taken) = (Pack::default(), Taken::default());
    assert!(pick(&CLUSTER, &mut pack, 2, &mut taken).is_none());
    assert_eq!(pack.count_of(&Stuff::Glowcap), 0);
    assert_eq!(taken.left(CLUSTER.id), 1.0);
}

/// A glowcap binds a joint when nothing stronger is carried.
#[test]
fn a_glowcap_binds_a_joint() {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Glowcap, GLOWCAP, 2);
    let (bind, _) = supply(&pack, true).expect("a glowcap binds");
    assert_eq!(bind, Stuff::Glowcap);
    assert!(supply(&pack, false).is_none());
}
