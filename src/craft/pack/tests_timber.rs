//! Tests of the toast of a felled tree: it is said once for the blow that fells, gives no count
//! beside the one of the pick-up notice, and is not said for a blow that fells nothing or a pack
//! that took nothing.

use bevy::prelude::*;

use super::timber::{down, tree_down};
use super::{Foraged, HarvestTarget, Pack};
use crate::craft::matter::{Stuff, WoodKind};
use crate::ui::{Toast, Weight};
use crate::world::rocks::Plant;
use crate::world::trees::{Felled, Tree, TreeId};

/// Returns a swing that struck the tree with the id `id`.
fn swing(id: u64) -> Foraged {
    let tree = Tree {
        id: TreeId(id),
        plant: Plant::Oak,
        scale: 1.0,
        at: Vec3::ZERO,
        top: Vec3::Y * 6.0,
        mid: Vec3::Y * 3.0,
        radius: 0.3,
        hits: 0,
    };
    Foraged {
        target: HarvestTarget::Tree(tree),
        at: Vec3::ZERO,
    }
}

/// Puts `logs` more logs in the pack of `app`, sends a swing at the tree `id` and runs a frame;
/// returns the toasts written.
fn chop(app: &mut App, logs: u16, id: u64) -> Vec<Toast> {
    let log = Stuff::Wood(WoodKind::Log);
    let mut pack = app.world_mut().resource_mut::<Pack>();
    pack.add_stack(log, WoodKind::Log.material(), logs);
    app.world_mut().write_message(swing(id));
    app.update();
    let mut toasts = app.world_mut().resource_mut::<Messages<Toast>>();
    toasts.drain().collect()
}

/// A blow that fells a tree is told once, with no count of its own: the notice of the chop gives
/// the wood. A blow on a tree still standing and a fall that gave the pack nothing are not told.
#[test]
fn a_felled_tree_is_told_with_its_logs() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Pack>()
        .init_resource::<Felled>()
        .add_message::<Foraged>()
        .add_message::<Toast>()
        .add_systems(Update, tree_down);
    assert!(chop(&mut app, 1, 1).is_empty());
    app.world_mut()
        .resource_mut::<Felled>()
        .mark_gone(TreeId(1));
    let told = chop(&mut app, 5, 1);
    assert_eq!(told, [down()]);
    assert_eq!(
        (told[0].title.as_str(), told[0].weight),
        ("Tree down", Weight::Good)
    );
    assert_eq!(told[0].detail, None);
    assert!(chop(&mut app, 0, 1).is_empty());
}
