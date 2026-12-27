// SPDX-License-Identifier: Apache-2.0
// The harbour water: thick and glossy like poured resin, with foam where it meets wood and stone.
import bevy_pbr::render::{forward_io::{VertexOutput, FragmentOutput}, mesh_view_bindings::{globals, view}};

struct Water {
    // As in the paint of the place: one wave for each piece.
    waves: array<vec4<f32>, 25>,
    // Colour for all of it or below 0 for the wave, lamps, dusk, unused.
    look: vec4<f32>,
    // The bits of what is being won, and since when it shimmers.
    next: vec4<f32>,
    // What an old save brought along: a middle, and metres around it that have their colour.
    circle: vec4<f32>,
    // Rings of touch: place on the water and age.
    rings: array<vec4<f32>, 4>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> water: Water;

const SUN: vec3<f32> = vec3(-0.5497, 0.6197, 0.5597);

fn film(x: vec3<f32>) -> vec3<f32> {
    let c = x * 0.78;
    return clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), vec3(0.0), vec3(1.0));
}

// How much something shimmers since a moment: a few slow waves of light first, and then a rim that stays.
fn shimmer(since: f32) -> f32 {
    // The clock begins anew every hour.
    let t = globals.time - since + select(0.0, 3600.0, globals.time < since);
    let wave = select(0.0, 0.5 - 0.5 * cos(t / 2.5 * 6.2832), t < 7.5);
    return min(t * 1.5, 1.0) * 0.35 + wave * 0.65;
}

// Whether the bit of a piece is set.
fn is_one_of(number: f32, bits: f32) -> bool {
    return number > 0.0 && ((u32(bits) >> u32(number)) & 1u) == 1u;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let p = in.world_position.xz;
    let t = globals.time;
    var depth = 0.7;
    var near = 0.0;
    // Baked shadow of quay, hut and boat.
    var open = 1.0;
@if(VERTEX_COLORS) {
    depth = in.color.r;
    near = in.color.g;
    open = in.color.b;
}
    // Four long, slow swells. Only their slope is needed.
    let a = p.x * 1.7 + p.y * 2.9 + t * 0.9;
    let b = p.x * -2.6 + p.y * 1.4 + t * 1.15;
    let c = p.x * 5.3 + p.y * 4.1 - t * 1.6;
    let d = p.x * -4.4 + p.y * 6.7 + t * 1.3 + sin(a) * 0.8;
    var slope = vec2(1.7, 2.9) * cos(a) * 0.030 + vec2(-2.6, 1.4) * cos(b) * 0.026
        + vec2(5.3, 4.1) * cos(c) * 0.010 + vec2(-4.4, 6.7) * cos(d) * 0.009;
    var foam = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let r = water.rings[i];
        if r.w > 0.0 && r.w < 1.6 {
            let away = p - r.xy;
            let far = length(away);
            let band = far - r.w * 1.5;
            let ring = exp(-band * band * 190.0) * (1.6 - r.w) * r.z;
            slope += away / max(far, 0.05) * ring * 0.40;
            foam += ring * 0.30;
        }
    }
    let n = normalize(vec3(-slope.x, 1.0, -slope.y));
    let eye = normalize(view.world_position.xyz - in.world_position.xyz);
    let away = 1.0 - max(dot(n, eye), 0.0);
    let bend = away * away * away * away * 0.75 + 0.03;

    var number = 0.0;
@if(VERTEX_UVS_A) {
    number = clamp(floor(0.75 - in.uv.x * 0.5), 0.0, 24.0);
}
    let wave = water.waves[u32(number)];
    let behind = wave.w - distance(in.world_position.xyz, wave.xyz) + sin(a) * 0.12;
    let own_life = water.look.x >= 0.0;
    let kept = smoothstep(0.0, 0.45, water.circle.w - distance(in.world_position.xyz, water.circle.xyz) + sin(a) * 0.12);
    let life = select(max(smoothstep(0.0, 0.2, behind), kept), water.look.x, own_life);
    let edge = select(smoothstep(-0.02, 0.008, behind) * smoothstep(0.045, 0.008, behind) * (1.0 - kept), 0.0, own_life);

    let shallow = mix(vec3(0.40, 0.43, 0.46), vec3(0.075, 0.56, 0.52), life);
    let deep = mix(vec3(0.20, 0.23, 0.27), vec3(0.010, 0.165, 0.245), life);
    var colour = mix(shallow, deep, clamp(depth + (sin(b) * 0.06), 0.0, 1.0));
    // Light that gathers under the crests.
    colour += shallow * smoothstep(0.55, 1.0, sin(c * 0.7 + sin(d)) * sin(a * 1.3)) * 0.22 * (1.0 - depth * 0.6);
    let sky = mix(vec3(0.62, 0.66, 0.72), mix(vec3(1.05, 0.80, 0.58), vec3(0.40, 0.66, 0.92), clamp(eye.y * 1.6, 0.0, 1.0)), life);
    colour = mix(colour, sky, bend);
    let dusk = water.look.z;
    colour *= mix(vec3(1.0), vec3(0.20, 0.24, 0.42), dusk);
    // Lamps on the quay draw long, trembling lines on the water.
    let across = max(cos((in.world_position.x - 0.35) * 2.1 + slope.x * 3.0), 0.0);
    let a2 = across * across * across * across;
    let broken = 0.45 + 0.55 * sin(p.y * 17.0 + t * 1.4 + slope.x * 26.0);
    let fades = smoothstep(4.2, 0.3, p.y);
    colour += vec3(1.0, 0.60, 0.26) * a2 * a2 * a2 * max(broken, 0.0) * fades * water.look.y * dusk * 0.75;
    colour *= mix(0.42, 1.0, open);
    let nh = max(dot(n, normalize(SUN + eye)), 0.0);
    let s = nh * nh * nh * nh;
    let s4 = s * s * s * s;
    colour += s4 * s4 * s4 * vec3(2.6, 2.1, 1.5) * mix(0.35, 1.0, life) * (1.0 - 0.8 * dusk) * open;
    foam += smoothstep(0.62, 0.92, near + sin(a * 1.7 + near * 9.0 - t) * 0.10 + sin(d) * 0.05);
    colour = mix(colour, vec3(0.92, 0.95, 0.94) * mix(1.0, 0.42, dusk), clamp(foam, 0.0, 0.9));
    // A thin line of warm light. Added to grey water it would be the colour of sand.
    colour = mix(colour, vec3(1.6, 0.6, 0.08), edge * 0.9);
    let coming = select(0.0, shimmer(water.next.y) * (1.0 - life), is_one_of(number, water.next.x));
    colour += coming * vec3(0.17, 0.13, 0.06) * (0.6 + 1.2 * smoothstep(0.2, 1.0, sin(b) * sin(d)));

    var out: FragmentOutput;
    out.color = vec4(film(colour), 1.0);
    return out;
}
