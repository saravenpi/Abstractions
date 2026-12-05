//! How many shader pipelines the renderer still builds, counted in the render world once a frame
//! and read in the main world: the loading cover waits for none to be left.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};

/// The count of pipelines the render world still waits for, shared by both worlds. A pipeline
/// whose shader failed leaves the count, so a broken shader never holds the cover.
#[derive(Resource, Debug, Clone, Default)]
pub struct Compiling(Arc<AtomicUsize>);

impl Compiling {
    /// Returns how many pipelines were still being built at the end of the last rendered frame.
    pub fn count(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

/// Stores how many pipelines the cache still waits for, once the frame has processed its queue.
fn count(cache: Res<PipelineCache>, compiling: Res<Compiling>) {
    let waiting = cache.waiting_pipelines().count();
    compiling.0.store(waiting, Ordering::Relaxed);
}

/// Shares the count between the main world and the render world. Without a renderer, as in
/// tests, the count stays at zero.
pub(super) fn plugin(app: &mut App) {
    let compiling = Compiling::default();
    app.insert_resource(compiling.clone());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(compiling).add_systems(
            Render,
            count
                .in_set(RenderSystems::Cleanup)
                .run_if(resource_exists::<PipelineCache>),
        );
    }
}
