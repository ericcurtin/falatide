// SPDX-License-Identifier: Apache-2.0
// Thick green glass: clear in the middle, dense and bright at the outline, with a highlight.
import bevy_pbr::render::{forward_io::{VertexOutput, FragmentOutput}, mesh_view_bindings::view};

struct Glass {
    // Glow of attention, dusk.
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glass: Glass;

const SUN: vec3<f32> = vec3(-0.5497, 0.6197, 0.5597);

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let n = normalize(in.world_normal);
    let eye = normalize(view.world_position.xyz - in.world_position.xyz);
    let nv = clamp(abs(dot(n, eye)), 0.0, 1.0);
    let rim = (1.0 - nv) * (1.0 - nv);
    let nh = max(dot(n, normalize(SUN + eye)), 0.0);
    let s = nh * nh * nh * nh;
    let s4 = s * s * s * s;
    let shine = s4 * s4 * 1.4 + smoothstep(0.86, 0.93, dot(n, normalize(vec3(-0.75, 0.35, 0.55)))) * 0.35;
    let day = mix(1.0, 0.45, glass.look.y);
    var colour = mix(vec3(0.10, 0.52, 0.46), vec3(0.62, 0.96, 0.88), rim) * day + shine;
    colour += vec3(1.0, 0.75, 0.35) * glass.look.x * (0.25 + rim);
    var out: FragmentOutput;
    out.color = vec4(colour, clamp(0.30 + rim * 0.62 + shine, 0.0, 0.96));
    return out;
}
