// SPDX-License-Identifier: Apache-2.0
// A painted backdrop: warm at the horizon, clear above.
import bevy_pbr::render::{forward_io::{VertexOutput, FragmentOutput}, mesh_view_bindings::view};

struct Sky {
    // Life and evening.
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let d = normalize(in.world_position.xyz - view.world_position.xyz);
    let up = clamp(d.y * 1.9 + 0.12, 0.0, 1.0);
    let day = mix(vec3(0.98, 0.84, 0.66), vec3(0.36, 0.66, 0.82), smoothstep(0.0, 0.85, up));
    let dusk = mix(vec3(0.96, 0.50, 0.34), vec3(0.14, 0.16, 0.38), smoothstep(0.0, 0.8, up));
    let mist = mix(vec3(0.66, 0.67, 0.69), vec3(0.50, 0.53, 0.58), up) * mix(vec3(1.0), vec3(0.42, 0.45, 0.62), sky.look.y);
    var colour = mix(mist, mix(day, dusk, sky.look.y), sky.look.x);
    let near_sun = max(dot(d, normalize(vec3(-0.55, 0.20, -0.62))), 0.0);
    let s = near_sun * near_sun;
    colour += vec3(1.0, 0.62, 0.30) * s * s * s * 0.28 * sky.look.x;
    var out: FragmentOutput;
    out.color = vec4(colour * colour, 1.0);
    return out;
}
