// SPDX-License-Identifier: Apache-2.0
// The picture of the world on the whole screen, and nothing else. The engine's shader for papers would look for borders and
// round corners in each pixel.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Pane {
    // Which part of the picture was drawn, from its upper left corner.
    part: vec4<f32>,
}

@group(1) @binding(0) var<uniform> pane: Pane;
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var smooth_: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    return vec4(textureSampleLevel(picture, smooth_, in.uv * pane.part.xy, 0.0).rgb, 1.0);
}
