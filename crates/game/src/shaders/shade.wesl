// SPDX-License-Identifier: Apache-2.0
// The soft shadow under something that moves.
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};

struct Shade {
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shade: Shade;

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let d = length(in.uv * 2.0 - 1.0);
    let soft = clamp(1.0 - d, 0.0, 1.0);
    var out: FragmentOutput;
    out.color = vec4(0.05, 0.04, 0.08, soft * soft * shade.look.x);
    return out;
}
