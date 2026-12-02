//! Dev-only watch for meshes without vertices. The renderer warns "contains no vertices" with the id
//! of the asset alone; this names what draws it, so the builder that made it can be found.

use std::collections::HashSet;

use bevy::prelude::*;

/// Returns how many vertices `mesh` holds, or nothing once its data went to the render world.
fn vertices(mesh: &Mesh) -> Option<usize> {
    let attributes = mesh.try_attributes().ok()?;
    Some(
        attributes
            .map(|(_, values)| values.len())
            .min()
            .unwrap_or(0),
    )
}

/// Returns the name of `entity` and of each of its ancestors, nearest first, each with its id.
fn lineage(entity: Entity, names: &Query<Option<&Name>>, parents: &Query<&ChildOf>) -> String {
    let label = |e: Entity| {
        let name = names.get(e).ok().flatten().map_or("unnamed", Name::as_str);
        format!("{name} ({e})")
    };
    let chain = std::iter::once(entity).chain(parents.iter_ancestors(entity));
    chain.map(label).collect::<Vec<_>>().join(" < ")
}

/// Logs, once per asset, every mesh added or changed this frame that has no vertices, with each
/// entity that draws it and the ancestors of that entity. It reads the mesh in the frame of the
/// event, before a render-only mesh hands its data over. A mesh no entity draws yet is logged with
/// an empty list.
fn report(
    mut events: MessageReader<AssetEvent<Mesh>>,
    meshes: Option<Res<Assets<Mesh>>>,
    drawn: Query<(Entity, &Mesh3d)>,
    (names, parents): (Query<Option<&Name>>, Query<&ChildOf>),
    mut told: Local<HashSet<AssetId<Mesh>>>,
) {
    let Some(meshes) = meshes else {
        return;
    };
    for event in events.read() {
        let (AssetEvent::Added { id } | AssetEvent::Modified { id }) = event else {
            continue;
        };
        let empty = meshes.get(*id).and_then(vertices) == Some(0);
        if !empty || !told.insert(*id) {
            continue;
        }
        let users = drawn.iter().filter(|(_, mesh)| mesh.0.id() == *id);
        let users: Vec<String> = users.map(|(e, _)| lineage(e, &names, &parents)).collect();
        warn!("mesh {id:?} has no vertices, drawn by {users:?}");
    }
}

/// Registers the watch: it runs at the end of a frame in which a mesh was added or changed.
pub fn plugin(app: &mut App) {
    app.add_message::<AssetEvent<Mesh>>()
        .add_systems(Last, report.run_if(on_message::<AssetEvent<Mesh>>));
}
