//! What a lit material that stays out of the prepasses must not read in its main pass.
//!
//! The game camera always has the depth and normal prepasses, with no MSAA, so Bevy has every forward
//! fragment stage load its normal from the normal prepass, and its ambient occlusion from the pass built on
//! the prepasses when that is on. A material absent from the prepasses would then be lit by the normal and
//! occluded as whatever lies behind it, and show that scene through itself in odd colours. Its `specialize`
//! calls [`own_shading`], as Bevy does for transmissive materials.

use bevy::render::render_resource::RenderPipelineDescriptor;
use bevy::shader::ShaderDefVal;

/// The shader defs with which Bevy has a forward fragment stage read the prepasses at its pixel:
/// its normal, the ambient occlusion computed from the depth and normals there, and screen-space
/// contact shadows ray-marched against the depth prepass.
const PREPASS_READS: [&str; 3] = [
    "LOAD_PREPASS_NORMALS",
    "SCREEN_SPACE_AMBIENT_OCCLUSION",
    "CONTACT_SHADOWS",
];

/// Takes the [`PREPASS_READS`] off the fragment stage of `descriptor`, so a mesh absent from the prepasses
/// takes its normal from its own vertices and normal map, and no occlusion from what lies behind it.
pub fn own_shading(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(fragment) = descriptor.fragment.as_mut() {
        let read = PREPASS_READS.map(ShaderDefVal::from);
        fragment.shader_defs.retain(|def| !read.contains(def));
    }
}
