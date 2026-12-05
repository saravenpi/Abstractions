//! Tests of the dug ground in a session: a host sends its carves and skips its own logs, what the
//! server relays is never sent back, a guest takes the logs, and a refusal shows on the HUD.

use std::sync::{Arc, Mutex};

use abstractions_net::log::PlayerId;
use abstractions_net::store::pack;
use abstractions_net::wire::{CarveOp, CarveRefusal, ClientMsg, ServerMsg};
use bevy::prelude::*;

use super::{logs, plugin};
use crate::craft::pack::Notice;
use crate::net::link::{FromServer, Link, Role, Script, Source, Wire};
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::{ChunkId, Face};
use crate::world::vox::{Op, RegionKey, Vox, worn_words};

/// Returns a small planet and the region in the middle of one of its faces, far from every edge.
pub(super) fn site() -> (Globe, RegionKey) {
    let globe = Globe::new(9, 6000.0, 22.0);
    let level = globe.leaf_level();
    let half = 1u32 << (level - 1);
    let id = ChunkId {
        face: Face::PosY,
        level,
        x: half,
        y: half,
    };
    (globe, RegionKey::of(id))
}

/// Returns a sphere of `r_q4` quarter cells, `x` cells along a region and 40 m under sea level.
pub(super) fn sphere(x: i32, r_q4: u16) -> Op {
    Op::Sphere {
        centre_q4: [x * 4, -320, 256],
        r_q4,
    }
}

/// Carves `ops` into the middle region of a new world and returns its regions.
fn carved(ops: &[Op]) -> Vox {
    let (globe, key) = site();
    let mut vox = Vox::default();
    for op in ops {
        vox.carve(&globe, (BodyId::default(), key), *op, &Digs::default())
            .expect("far from every edge");
    }
    vox
}

/// Returns an app with the sharing of the dug ground, the regions `vox` and a scripted link of `role`
/// the server welcomed, and its script.
pub(super) fn app(role: Role, vox: Vox) -> (App, Script) {
    let script: Script = Arc::new(Mutex::new(Wire::default()));
    let mut link = Link::over(Source::Script(script.clone()), role);
    link.you = Some(PlayerId(3));
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<FromServer>()
        .init_resource::<Notice>()
        .insert_resource(vox)
        .insert_resource(link)
        .add_plugins(plugin);
    app.update();
    (app, script)
}

/// Returns the carves the game sent.
pub(super) fn carves(script: &Script) -> Vec<CarveOp> {
    let sent = script.lock().unwrap().sent.clone();
    let carve = |msg| match msg {
        ClientMsg::Carve(carve) => Some(carve),
        _ => None,
    };
    sent.into_iter().filter_map(carve).collect()
}

/// A host skips the logs its own server sends it, sends nothing of what it had before it opened, and
/// sends what it carves after.
#[test]
fn a_host_skips_its_own_logs_and_sends_its_carves() {
    let had = carved(&[sphere(64, 12)]);
    let (mut app, script) = app(Role::Host, had.clone());
    let own = ServerMsg::Regions(pack(&logs(&had)).expect("a log packs"));
    app.world_mut().write_message(FromServer(own));
    app.update();
    assert!(carves(&script).is_empty());
    assert_eq!(*app.world().resource::<Vox>(), had);
    let (globe, key) = site();
    let mut vox = app.world_mut().resource_mut::<Vox>();
    let written = vox.carve(
        &globe,
        (BodyId::default(), key),
        sphere(40, 12),
        &Digs::default(),
    );
    assert!(written.is_some());
    app.update();
    app.update();
    let sent = carves(&script);
    assert_eq!(sent.iter().filter(|carve| carve.op.is_some()).count(), 1);
    assert_eq!(
        *app.world().resource::<Vox>(),
        carved(&[sphere(64, 12), sphere(40, 12)])
    );
}

/// What the server relays of another player is written into the regions and never sent back.
#[test]
fn a_relayed_carve_is_taken_and_not_echoed() {
    let (mut app, script) = app(Role::Host, carved(&[sphere(64, 12)]));
    for log in logs(&carved(&[sphere(90, 12)])) {
        let carve = CarveOp {
            body: log.body,
            region: log.region,
            op: log.ops.first().copied(),
            foot: log.foot,
        };
        let relayed = FromServer(ServerMsg::Carve(carve));
        app.world_mut().write_message(relayed);
    }
    app.update();
    app.update();
    assert!(carves(&script).is_empty());
    let all = carved(&[sphere(64, 12), sphere(90, 12)]);
    assert_eq!(*app.world().resource::<Vox>(), all);
}

/// A player who joins starts with no dug ground, takes the logs the server sends, and reads on the
/// HUD why the server refused a cut.
#[test]
fn a_guest_takes_the_logs_and_reads_a_refusal() {
    let role = Role::Join {
        address: "friends.example:24650".to_string(),
        expected: None,
    };
    let (mut app, script) = app(role, carved(&[sphere(20, 12)]));
    assert_eq!(*app.world().resource::<Vox>(), Vox::default());
    let served = carved(&[sphere(64, 12), sphere(2, 24)]);
    let batch = ServerMsg::Regions(pack(&logs(&served)).expect("a log packs"));
    app.world_mut().write_message(FromServer(batch));
    let refused = ServerMsg::CarveRefused(CarveRefusal::Region);
    app.world_mut().write_message(FromServer(refused));
    app.update();
    app.update();
    assert_eq!(*app.world().resource::<Vox>(), served);
    assert!(carves(&script).is_empty());
    let notice = app.world().resource::<Notice>();
    assert_eq!(notice.shown(), Some(worn_words(CarveRefusal::Region)));
}
