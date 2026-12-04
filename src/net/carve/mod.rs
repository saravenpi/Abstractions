//! Dug voxel ground in a session. What the player of this machine carved, any op of any tool, is found
//! by comparing the regions with what the server already knows, and sent: each cut with the footprint
//! of its region, and a footprint that grew without a cut on its own. What the server relays of the
//! others, and the logs it sends after joining, are written into the regions and never sent back.
//! Craters are not sent: they travel as dig stamps and each machine takes them into its regions.

mod sync;
mod wire;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod wire_tests;

pub(crate) use wire::logs;

use abstractions_net::store::unpack;
use abstractions_net::wire::{ClientMsg, REGIONS_RAW, ServerMsg};
use bevy::prelude::*;

use self::sync::{CarveSync, part};
use super::link::{FromServer, Link, Receive, Role};
use crate::craft::pack::Notice;
use crate::craft::pack::tune::NOTICE;
use crate::world::vox::{Vox, worn_words};

/// Starts a link: a player who joins starts with no dug ground and gets it from the server, a host
/// keeps its own, which its server was given when it opened.
fn reset(link: Res<Link>, mut sync: ResMut<CarveSync>, mut vox: ResMut<Vox>) {
    if matches!(link.role, Role::Join { .. }) {
        *vox = Vox::default();
    }
    sync.learn(&vox);
}

/// Writes what the server sends of the dug ground into the regions: the cuts of the others and the
/// logs after joining, which a host skips: they are its own. What this machine carved and did not send
/// yet goes first, so it is never taken for something the server knows. A cut the server refused shows
/// why on the HUD.
fn receive(
    mut from: MessageReader<FromServer>,
    mut link: ResMut<Link>,
    (mut sync, mut vox): (ResMut<CarveSync>, ResMut<Vox>),
    mut notice: Option<ResMut<Notice>>,
) {
    for FromServer(msg) in from.read() {
        let logs = match msg {
            ServerMsg::Carve(carve) => vec![part(carve)],
            ServerMsg::Regions(_) if link.role == Role::Host => continue,
            ServerMsg::Regions(bytes) => unpack(bytes, REGIONS_RAW).unwrap_or_default(),
            ServerMsg::CarveRefused(why) => {
                if let Some(notice) = notice.as_deref_mut() {
                    let line = worn_words(*why).to_string();
                    *notice = Notice { line, left: NOTICE };
                }
                continue;
            }
            _ => continue,
        };
        tell(&mut link, &mut sync, &vox);
        logs.iter().for_each(|log| sync.take(&mut vox, log));
    }
}

/// Sends the server what it does not know of `vox` yet.
fn tell(link: &mut Link, sync: &mut CarveSync, vox: &Vox) {
    for carve in sync.fresh(vox) {
        link.send(ClientMsg::Carve(carve));
    }
}

/// Sends what the player of this machine carved since the last time.
fn send(mut link: ResMut<Link>, mut sync: ResMut<CarveSync>, vox: Res<Vox>) {
    tell(&mut link, &mut sync, &vox);
}

/// Run condition: the server welcomed this machine, so it keeps what it is sent.
fn welcomed(link: Option<Res<Link>>) -> bool {
    link.is_some_and(|link| link.you.is_some())
}

/// Registers the sharing of the dug ground for networked sessions. Every system waits for [`Link`],
/// so single player runs none.
pub(super) fn plugin(app: &mut App) {
    let linked = resource_exists::<Link>;
    app.init_resource::<Vox>()
        .init_resource::<CarveSync>()
        .add_systems(
            Update,
            (
                reset.run_if(resource_added::<Link>),
                receive
                    .after(Receive)
                    .run_if(linked)
                    .run_if(on_message::<FromServer>),
                send.run_if(welcomed).run_if(resource_changed::<Vox>),
            )
                .chain(),
        );
}
