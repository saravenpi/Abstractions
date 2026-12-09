//! Outgoing creature pose broadcasting for creatures authored by this client.

use abstractions_net::host::DATAGRAM_BUDGET;
use abstractions_net::ids::BodyId;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{
    FAUNA_RELEASE, FaunaPose, Frame as WireFrame, Head, Kind, Record, encode_fauna,
    max_fauna_poses, push_within,
};
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::{FAR_EVERY, FAUNA_EVERY, FaunaNet, SYNC_NEAR, stance_to_u8};
use crate::avatar::Avatar;
use crate::fauna::{Beast, Dead, Lead};
use crate::net::link::Link;
use crate::net::state::Remotes;
use crate::player::Player;
use crate::space::{Anchor, Clock, Frame, Location};

/// World state read when sending authoritative creature batches.
#[derive(SystemParam)]
pub(super) struct SendQuery<'w, 's> {
    /// Active server connection.
    link: ResMut<'w, Link>,
    /// Current body underfoot.
    location: Option<Res<'w, Location>>,
    /// Render-to-planet anchor frame.
    anchor: Option<Res<'w, Anchor>>,
    /// Universe simulation clock.
    clock: Res<'w, Clock>,
    /// Real wall-clock time for rate limiting.
    time: Res<'w, Time<Real>>,
    /// Other players' robots and ships in the session.
    remotes: Res<'w, Remotes>,
    /// Local fauna sync state and reused buffers.
    net: ResMut<'w, FaunaNet>,
    /// Local player transform for distance-sorted batch ordering.
    player: Query<'w, 's, &'static Transform, With<Player>>,
    /// Drawn living and dead creatures on the planet.
    beasts: Query<'w, 's, (&'static Beast, Has<Dead>)>,
    /// The robots of the other players standing free on the planet.
    peers: Robots<'w, 's>,
}

/// Returns true when at least one remote player is on or orbiting `body`.
fn peer_on_body(remotes: &Remotes, body: BodyId) -> bool {
    let same =
        |frame: WireFrame| frame == WireFrame::Surface(body) || frame == WireFrame::Around(body);
    remotes
        .robots
        .values()
        .map(|track| track.frame)
        .chain(remotes.ships.values().map(|track| track.frame))
        .any(same)
}

/// Returns true when the pose of a creature at planet position `pos` goes out in this batch: every
/// batch within [`SYNC_NEAR`] metres of a robot of `peers`, or when no robot stands free to measure
/// from, and one batch in [`FAR_EVERY`] farther away, where nobody sees the difference.
fn due(pos: DVec3, peers: &[DVec3], tick: u32) -> bool {
    let near = |peer: &DVec3| peer.distance_squared(pos) < SYNC_NEAR * SYNC_NEAR;
    peers.is_empty() || peers.iter().any(near) || tick.is_multiple_of(FAR_EVERY)
}

/// Returns the pose of `beast` as this client steers it, or as it gives it up when `release`.
fn pose_of(beast: &Beast, release: bool) -> FaunaPose {
    let (herd, slot) = beast.lead.key();
    let fwd_local = beast.motion.faces();
    let heading = (beast.spot.rot * fwd_local.as_dvec3()).as_vec3();
    FaunaPose {
        herd,
        slot,
        species: beast.index,
        pos: beast.spot.planet(beast.motion.stands()),
        vel: (beast.spot.rot * beast.motion.root.vel.at.as_dvec3()).as_vec3(),
        heading: heading.normalize_or(Vec3::NEG_Z),
        stance: [stance_to_u8(beast.wits.stance), FAUNA_RELEASE][usize::from(release)],
        excite: beast.mood.alarm,
    }
}

/// Rebuilds `owned` from currently drawn living non-carcass beasts not owned remotely, leaving out
/// those of the caves, which every machine peoples on its own, and fills
/// `poses` with those due in this batch given where the `peers` stand. A beast that fades out here is
/// no longer owned: its pose goes out as a release, so a peer that still sees it takes it over at once.
fn gather_poses(net: &mut FaunaNet, beasts: &Query<(&Beast, Has<Dead>)>, peers: &[DVec3]) {
    net.owned.clear();
    net.poses.clear();
    net.tick = net.tick.wrapping_add(1);
    for (beast, dead) in beasts {
        let key = beast.lead.key();
        let skip = dead || beast.cave.is_some() || matches!(beast.lead, Lead::Carcass { .. });
        if skip || net.owners.contains_key(&key) {
            continue;
        }
        let release = beast.fade.leaving();
        if !release {
            net.owned.insert(key);
        }
        let pose = pose_of(beast, release);
        if release || due(pose.pos, peers, net.tick) {
            net.poses.push(pose);
        }
    }
}

/// The robots of the other players that stand free on the planet.
type Robots<'w, 's> = Query<'w, 's, &'static Transform, (With<Avatar>, Without<ChildOf>)>;

/// Gathers the poses of this batch, measured from where the `robots` of the other players stand.
fn gather(
    net: &mut FaunaNet,
    beasts: &Query<(&Beast, Has<Dead>)>,
    robots: &Robots,
    anchor: &Anchor,
) {
    let mut peers = std::mem::take(&mut net.peers);
    peers.clear();
    peers.extend(robots.iter().map(|t| anchor.to_frame(t.translation)));
    gather_poses(net, beasts, &peers);
    net.peers = peers;
}

/// Keeps the sync state on `body` while another player shares it. Returns false, and clears the
/// owned creatures, when the player is off `body` or nobody else is on it.
fn sharing_body(net: &mut FaunaNet, remotes: &Remotes, anchor: &Anchor, body: BodyId) -> bool {
    if anchor.frame != Frame::Surface(body) {
        net.owned.clear();
        return false;
    }
    if net.body != Some(body) {
        net.owners.clear();
        net.owned.clear();
        net.next_send = 0.0;
        net.body = Some(body);
    }
    if !peer_on_body(remotes, body) {
        net.owned.clear();
        return false;
    }
    true
}

/// Sorts the poses nearest `origin` first, then sends them in chunks that fit `max` bytes.
fn send_chunks(
    net: &mut FaunaNet,
    link: &mut Link,
    origin: DVec3,
    max: usize,
    (player, body, time): (PlayerId, BodyId, f64),
) {
    net.poses.sort_unstable_by(|a, b| {
        let da = (a.pos - origin).length_squared();
        let db = (b.pos - origin).length_squared();
        da.total_cmp(&db)
            .then((a.herd, a.slot).cmp(&(b.herd, b.slot)))
    });
    let head = Head {
        player,
        kind: Kind::Fauna,
        frame: WireFrame::Surface(body),
        time,
        flags: 0,
    };
    let per_chunk = max_fauna_poses(max).max(1);
    for chunk in net.poses.chunks(per_chunk) {
        net.buf.clear();
        encode_fauna(origin, chunk, &mut net.buf);
        net.batch.clear();
        let record = Record {
            head,
            body: &net.buf,
        };
        if push_within(&mut net.batch, &record, max) {
            link.send_records(&net.batch);
        }
    }
}

/// Sends up to date authoritative creature batches at 10 Hz while another player shares this planet.
pub(super) fn send(mut q: SendQuery) {
    let (Some(you), Some(loc), Some(anchor)) =
        (q.link.you, q.location.as_deref(), q.anchor.as_deref())
    else {
        return;
    };
    if !sharing_body(&mut q.net, &q.remotes, anchor, loc.body) {
        return;
    }
    let max = q.link.max_datagram().min(DATAGRAM_BUDGET);
    let now = q.time.elapsed_secs_f64();
    if max == 0 || now < q.net.next_send {
        return;
    }
    q.net.next_send = now + FAUNA_EVERY;
    gather(&mut q.net, &q.beasts, &q.peers, anchor);
    if q.net.poses.is_empty() {
        return;
    }
    let origin = q
        .player
        .single()
        .map_or_else(|_| q.net.poses[0].pos, |t| anchor.to_frame(t.translation));
    send_chunks(
        &mut q.net,
        &mut q.link,
        origin,
        max,
        (you, loc.body, q.clock.seconds),
    );
}
