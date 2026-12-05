// An image cut to a window with rounded corners fixed on the screen.
//
// The node may move and turn under the window, as the ground of the minimap does with the
// heading: the cut is made at the place of the pixel on the screen, not on the node, so the
// corners of the window stay where they are. Pixels on the curve are covered in part, so the
// edge is clean. The rule is that of `inside_rounded` in `rounded.rs`.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0)
var<uniform> window: vec4<f32>;
@group(1) @binding(1)
var<uniform> radius: vec4<f32>;
@group(1) @binding(2)
var picture: texture_2d<f32>;
@group(1) @binding(3)
var picture_sampler: sampler;

/// Returns the share of the screen pixel at `pixel` that lies inside the window, from 0 to 1.
fn inside(pixel: vec2<f32>) -> f32 {
    let extent = (window.zw - window.xy) * 0.5;
    let point = pixel - window.xy - extent;
    let bend = clamp(radius.x, 0.0, min(extent.x, extent.y));
    let corner = abs(point) - extent + vec2<f32>(bend);
    let away = length(max(corner, vec2<f32>(0.0))) + min(max(corner.x, corner.y), 0.0) - bend;
    return clamp(0.5 - away, 0.0, 1.0);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let colour = textureSample(picture, picture_sampler, in.uv);
    return vec4<f32>(colour.rgb, colour.a * inside(in.position.xy));
}
