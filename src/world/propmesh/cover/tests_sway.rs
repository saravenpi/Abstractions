//! Checks that the leaves, which stay out of the prepasses, read nothing of them in their main pass: no
//! normal and no ambient occlusion of the scene behind them.

use bevy::pbr::MaterialExtension;
use bevy::render::render_resource::{FragmentState, RenderPipelineDescriptor, VertexState};
use bevy::shader::ShaderDefVal;

use super::sway::{Swaying, own_shading};

/// The mesh pipeline of Bevy, whose shader defs the leaves must strip.
const MESH_PIPELINE: &str = include_str!("../../../../vendor/bevy_pbr/src/render/mesh.rs");

/// Returns the shader defs `names` as Bevy writes them.
fn defs(names: &[&'static str]) -> Vec<ShaderDefVal> {
    names.iter().map(|&name| ShaderDefVal::from(name)).collect()
}

/// Returns a pipeline whose two stages carry the shader defs `names`.
fn pipeline(names: &[&'static str]) -> RenderPipelineDescriptor {
    RenderPipelineDescriptor {
        vertex: VertexState {
            shader_defs: defs(names),
            ..Default::default()
        },
        fragment: Some(FragmentState {
            shader_defs: defs(names),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// On a camera with the depth and normal prepasses and ambient occlusion, a leaf takes its normal from its
/// own mesh and no occlusion from behind it, and keeps the defs that declare the bindings of the view.
#[test]
fn a_leaf_reads_nothing_of_the_prepasses() {
    let view = [
        "DEPTH_PREPASS",
        "NORMAL_PREPASS",
        "LOAD_PREPASS_NORMALS",
        "SCREEN_SPACE_AMBIENT_OCCLUSION",
        "VERTEX_UVS_A",
    ];
    let mut descriptor = pipeline(&view);
    own_shading(&mut descriptor);
    let fragment = descriptor
        .fragment
        .expect("the leaves have a fragment stage");
    assert_eq!(
        fragment.shader_defs,
        defs(&["DEPTH_PREPASS", "NORMAL_PREPASS", "VERTEX_UVS_A"])
    );
    assert_eq!(descriptor.vertex.shader_defs, defs(&view));
}

/// The leaves stay out of the prepasses, and Bevy still names the two reads of the prepasses as the leaves
/// strip them: a renamed def would come back on unnoticed.
#[test]
fn the_reads_the_leaves_strip_are_bevy_s() {
    assert!(!Swaying::enable_prepass());
    for name in [
        "\"LOAD_PREPASS_NORMALS\"",
        "\"SCREEN_SPACE_AMBIENT_OCCLUSION\"",
    ] {
        assert!(MESH_PIPELINE.contains(name), "bevy no longer writes {name}");
    }
}
