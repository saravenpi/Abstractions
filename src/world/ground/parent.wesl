// How far a terrain mesh that morphs is drawn toward the shape of its parent, which both vertex stages of
// the ground read the same way: the main pass in `vertex.wesl`, the prepass of depth, normals and shadows
// in `prepass.wesl`.

import bevy_pbr::render::mesh_functions::get_tag;

// Steps of the morph factor the tag of a morphing mesh holds: the `STEPS` of `chunks/morph.rs`.
const PARENT_STEPS: f32 = 255.0;

// Returns the share of the shape of its parent mesh `instance_index` is drawn with, from 0, its own shape,
// to 1, its parent's.
fn parent_share(instance_index: u32) -> f32 {
    return f32(get_tag(instance_index) & 255u) / PARENT_STEPS;
}
