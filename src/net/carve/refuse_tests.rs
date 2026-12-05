//! Tests of a refused cut: the server kept the cuts of another player in a region full to its cap, so
//! the cut of this machine is taken back and its ground matches the server's again.

use abstractions_net::wire::{CarveOp, CarveRefusal, REGION_OPS_MAX, ServerMsg};

use super::tests::{app, carves, site, sphere};
use super::wire::{to_cut, to_region};
use crate::net::link::{FromServer, Role, Script};
use crate::universe::BodyId;
use crate::world::digs::Digs;
use crate::world::vox::{Op, Vox};

/// Returns the carve another player made with `op` in the middle region, as the server relays it.
fn relayed(op: Op) -> FromServer {
    let (_, key) = site();
    FromServer(ServerMsg::Carve(CarveOp {
        body: BodyId::default(),
        region: to_region(key),
        op: to_cut(op),
        foot: 0,
    }))
}

/// Returns how many cuts the game sent.
fn cuts(script: &Script) -> usize {
    carves(script)
        .iter()
        .filter(|carve| carve.op.is_some())
        .count()
}

/// A host carves a region two cuts short of its cap while two cuts of another player reach the server
/// first: the server refuses its cut, and the host takes it back and sends nothing more.
#[test]
fn a_refused_cut_is_taken_back() {
    let (globe, key) = site();
    let at = (BodyId::default(), key);
    let base = vec![sphere(20, 12); REGION_OPS_MAX - 2];
    let mut had = Vox::default();
    had.push(at, base.iter().copied(), 0);
    let (mut app, script) = app(Role::Host, had);
    let mut vox = app.world_mut().resource_mut::<Vox>();
    let written = vox.carve(&globe, at, sphere(40, 12), &Digs::default());
    assert!(written.is_some());
    app.update();
    assert_eq!(cuts(&script), 1);
    let others = [sphere(64, 12), sphere(90, 12)];
    for op in others {
        app.world_mut().write_message(relayed(op));
    }
    let refused = FromServer(ServerMsg::CarveRefused(CarveRefusal::Region));
    app.world_mut().write_message(refused);
    app.update();
    app.update();
    let kept = [base, others.to_vec()].concat();
    let vox = app.world().resource::<Vox>();
    assert_eq!(
        vox.region(at.0, at.1).map(|region| &region.ops),
        Some(&kept)
    );
    assert_eq!(cuts(&script), 1);
}
