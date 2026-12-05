//! The draw cut: which coarse nodes and detail chunks are visible, so the globe is drawn once.

use std::collections::HashSet;

use bevy::prelude::*;

use super::Chunks;
use super::dither::Way;
use super::scene::Scene;
use super::sight::Eye;
use crate::world::globe::ChunkId;

/// What a change of the draw cut needs to know to fade what the player can see.
struct Swap<'a> {
    eye: Option<Eye>,
    now: f64,
    cut: &'a HashSet<ChunkId>,
    chunked: &'a HashSet<ChunkId>,
}

impl Swap<'_> {
    /// Returns true when the player can see the place of `id` through the fog.
    fn sees(&self, id: ChunkId) -> bool {
        self.eye.is_some_and(|eye| eye.sees(id))
    }

    /// Hides the nodes that left the cut immediately so no two terrain surfaces overlap.
    fn hide_nodes(&self, commands: &mut Commands, chunks: &mut Chunks) {
        for (id, node) in chunks
            .nodes
            .live
            .iter_mut()
            .filter(|(_, node)| node.visible)
        {
            if self.cut.contains(id) && !self.chunked.contains(id) {
                continue;
            }
            node.visible = false;
            chunks.fades.cancel(commands, node.entity);
            node.show(commands);
        }
    }

    /// Shows the nodes that joined the cut immediately without terrain crossfading.
    fn show_nodes(&self, commands: &mut Commands, chunks: &mut Chunks) {
        let hidden = |id: &&ChunkId| {
            let node = chunks.nodes.live.get(*id);
            node.is_some_and(|node| !node.visible) && !self.chunked.contains(*id)
        };
        for id in self.cut.iter().filter(hidden).copied().collect::<Vec<_>>() {
            let Some(node) = chunks.nodes.live.get_mut(&id) else {
                continue;
            };
            node.visible = true;
            chunks.fades.cancel(commands, node.entity);
            node.show(commands);
        }
    }

    /// Shows the detail chunks whose node is on the cut immediately and fades in only their
    /// props and ground cover where visible.
    fn show_chunks(&self, commands: &mut Commands, chunks: &mut Chunks) {
        for (id, loaded) in chunks.loaded.iter_mut() {
            let wanted = self.chunked.contains(id);
            if loaded.shown == wanted {
                continue;
            }
            loaded.shown = wanted;
            let visibility = [Visibility::Hidden, Visibility::Inherited][usize::from(wanted)];
            commands.entity(loaded.entity).try_insert(visibility);
            chunks.fades.cancel(commands, loaded.entity);
            let grass = loaded
                .detail
                .turf
                .grown()
                .flatten()
                .filter(|_| loaded.detail.turf.drawn());
            let cover: Vec<Entity> = [loaded.props, grass].into_iter().flatten().collect();
            if wanted && self.sees(*id) && !cover.is_empty() {
                chunks
                    .fades
                    .begin(commands, loaded.entity, cover, (Way::In, self.now));
            }
        }
    }
}

/// Shows the nodes of the draw cut and hides the others. A detail chunk replaces the coarse
/// mesh of its node immediately once the node is settled, and only cover on the chunk fades in;
/// the fades run every frame, and the cut is only looked at again when a node or a chunk appears
/// or goes, or a node on the screen settles, see [`super::morph`].
pub fn show(mut commands: Commands, mut chunks: ResMut<Chunks>, scene: Scene) {
    let chunks = &mut *chunks;
    chunks.fades.span = Some(scene.span());
    chunks.fades.run(&mut commands, scene.now());
    if chunks.drawn == Some(chunks.stamp) {
        return;
    }
    chunks.drawn = Some(chunks.stamp);
    chunks.nodes.rested = None;
    let cut = chunks.cut();
    let chunked: HashSet<ChunkId> = cut
        .iter()
        .copied()
        .filter(|id| chunks.chunk_drawn(*id))
        .collect();
    let swap = Swap {
        eye: scene.eye(),
        now: scene.now(),
        cut: &cut,
        chunked: &chunked,
    };
    swap.hide_nodes(&mut commands, chunks);
    swap.show_nodes(&mut commands, chunks);
    swap.show_chunks(&mut commands, chunks);
}
