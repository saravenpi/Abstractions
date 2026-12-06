# Vendored Bevy crates

`bevy_render` and `bevy_pbr` 0.20.1, copied from crates.io, with one upstream fix applied. The root `Cargo.toml` swaps them in through `[patch.crates-io]`.

## Why

A view that loses a binned render phase keeps last frame's bin-unpacking jobs. Those jobs point at metadata that was cleared, so the GPU unpacks stale bins: lines and shapes flash on screen and meshes flicker. The owner saw it on an Apple M2 (Metal).

- Bug: https://github.com/bevyengine/bevy/issues/25595 and https://github.com/bevyengine/bevy/issues/26273
- Fix: https://github.com/bevyengine/bevy/pull/26095

## What changed

Only the hunks of PR 26095, applied by hand to 0.20.1:

- `bevy_render/src/batching/gpu_preprocessing.rs`: `clear_scene_unpacking_buffers` clears the unpacking jobs of every view, not only the views seen this frame.
- `bevy_pbr/src/render/gpu_preprocess.rs`: `prepare_preprocess_bind_groups` clears the bin-unpacking and uniform-allocation bind groups first.

Everything else is the published crate, unmodified. `Cargo.toml` is the normalized one from the registry. The workspace excludes `vendor/`, and filet ignores it.

## When to delete

Delete this folder and the `[patch.crates-io]` section when Bevy releases the fix. Check that the release notes or the merged PR name 26095 before you drop it.
