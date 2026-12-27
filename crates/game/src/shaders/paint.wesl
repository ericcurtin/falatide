// SPDX-License-Identifier: Apache-2.0
// The one material of the miniature. Light is worked out beforehand: for scenery it comes from a
// light map, for what moves from one sun, the sky and the openness stored with each corner.
import bevy_pbr::render::{forward_io::{VertexOutput, FragmentOutput}, mesh_view_bindings::{globals, view}};

struct Paint {
    // Where the colour of each piece spreads from, and how far it has come. The first is for what has no number.
    waves: array<vec4<f32>, 25>,
    // Colour for the whole thing (below 0: ask the wave), lamps, dusk, glow of attention.
    look: vec4<f32>,
    // What was won last: from how far out, how much it shines, and the bits of its pieces.
    piece: vec4<f32>,
    // The bits of what is being won, and since when it shimmers.
    next: vec4<f32>,
    // What an old save brought along: a middle, and metres around it that have their colour.
    circle: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> paint: Paint;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var light_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var light_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var lamp_map: texture_2d<f32>;

const SUN: vec3<f32> = vec3(-0.5497, 0.6197, 0.5597);
// As bright as in the light maps, so that things and scenery belong together.
const SUNLIGHT: vec3<f32> = vec3(1.35, 1.22, 1.00);
const SKY: vec3<f32> = vec3(0.32, 0.37, 0.45);
const GROUND: vec3<f32> = vec3(0.26, 0.22, 0.18);
const CLAY: vec3<f32> = vec3(0.50, 0.49, 0.50);

// A film curve, so bright places roll off softly and colours stay rich.
fn film(x: vec3<f32>) -> vec3<f32> {
    let c = x * 0.92;
    return clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), vec3(0.0), vec3(1.0));
}

// How much something shimmers since a moment: a few slow waves of light first, and then a rim that stays.
fn shimmer(since: f32) -> f32 {
    // The clock begins anew every hour.
    let t = globals.time - since + select(0.0, 3600.0, globals.time < since);
    let wave = select(0.0, 0.5 - 0.5 * cos(t / 2.5 * 6.2832), t < 7.5);
    return min(t * 1.5, 1.0) * 0.35 + wave * 0.65;
}

// Small lights on polished stone: here and there one comes, stays for a moment and goes. A highlight of the sun would only
// be seen from the other side, and these are seen from everywhere.
fn glint(p: vec3<f32>, pale: f32) -> f32 {
    let at = vec2(p.x + p.y, p.z) * 5.0;
    let cell = floor(at);
    let one = fract(sin(dot(cell, vec2(12.9898, 78.233))) * 43758.547);
    let two = fract(one * 57.31);
    let far = distance(at - cell, vec2(0.3) + 0.4 * vec2(one, two));
    // On pale stone there is less room above its own light, so there they are larger.
    let spot = smoothstep(0.32 + 0.20 * pale, 0.0, far);
    // Each has a time of its own, and fewer than half of the places ever have one.
    let wave = max(sin(globals.time * 0.9 + one * 6.2832), 0.0);
    let bright = wave * wave * wave * wave;
    return spot * spot * bright * bright * step(0.55, two);
}

// Whether the bit of a piece is set.
fn is_one_of(number: f32, bits: f32) -> bool {
    return number > 0.0 && ((u32(bits) >> u32(number)) & 1u) == 1u;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var own = vec3(0.8);
    var open = 1.0;
@if(VERTEX_COLORS) {
    own = in.color.rgb;
    open = in.color.a;
}
    var kind = 0.0;
    var glow = 0.0;
    // The number of the piece hides in the kind of surface. 0 is no piece.
    var number = 0.0;
@if(VERTEX_UVS_A) {
    number = clamp(floor(0.75 - in.uv.x * 0.5), 0.0, 24.0);
    kind = in.uv.x + 2.0 * number;
    glow = in.uv.y;
}
    let n = normalize(in.world_normal);
    let p = in.world_position.xyz;
    let eye = normalize(view.world_position.xyz - p);

    // The colour comes back in a wave with a wavering, glowing edge.
    let ripple = sin(p.x * 3.1 + p.y * 2.3) * 0.16 + sin(p.z * 4.3 - p.x * 1.7) * 0.12;
    let wave = paint.waves[u32(number)];
    let away = distance(p, wave.xyz) - ripple;
    let behind = wave.w - away;
    let own_life = paint.look.x >= 0.0;
    // Near its beginning the edge is narrow, so that small pieces show their own colour from the first answer on.
    let soft = clamp(wave.w * 0.3, 0.09, 0.45);
    let kept = smoothstep(0.0, 0.45, paint.circle.w - distance(p, paint.circle.xyz) + ripple);
    let life = select(max(smoothstep(0.0, soft, behind), kept), paint.look.x, own_life);
    let edge = select(smoothstep(-0.035, 0.01, behind) * smoothstep(clamp(soft * 0.3, 0.04, 0.08), 0.01, behind) * (1.0 - kept), 0.0, own_life);
    let tone = dot(own, vec3(0.3, 0.6, 0.1));
    let colour = mix(CLAY * (0.72 + 0.5 * tone), own, life);

    let dusk = paint.look.z;
    let day = mix(vec3(1.0), vec3(0.16, 0.19, 0.36), dusk);
    var light = vec3(0.0);
@if(VERTEX_UVS_B) {
    let baked = textureSample(light_map, light_sampler, in.uv_b).rgb;
    light = baked * baked * 4.0 * day;
    let lamps = textureSample(lamp_map, light_sampler, in.uv_b).rgb;
    light += lamps * lamps * 4.0 * paint.look.y;
}
@else {
    let facing = dot(n, SUN);
    // Clay lets a little light through, so the edge of the shade is soft and warm.
    let sun = smoothstep(-0.25, 1.0, facing) * mix(0.55, 1.0, open);
    light = SUNLIGHT * sun + mix(GROUND, SKY, n.y * 0.5 + 0.5) * open;
    light += vec3(0.16, 0.05, 0.025) * smoothstep(0.35, 0.0, abs(facing)) * open;
    // Lamps stand all around, so in the evening things are lit softly from everywhere.
    light = light * day + vec3(1.0, 0.66, 0.36) * paint.look.y * dusk * open * (0.62 + 0.3 * n.z);
}
    // A grey town lies under a thin mist.
    light = mix(light * vec3(0.86, 0.93, 1.02) * 0.86, light, life);

    var out_colour = colour * light;
    let half = normalize(SUN + eye);
    let nh = max(dot(n, half), 0.0);
    let nv = clamp(dot(n, eye), 0.0, 1.0);
    let shine = clamp(kind * 2.0, 0.0, 1.0);
    let sharp = nh * nh * nh * nh;
    let tight = sharp * sharp * sharp * sharp;
    let rim = (1.0 - nv) * (1.0 - nv) * (1.0 - nv);
    out_colour += (tight * tight * shine * 0.9 + sharp * sharp * 0.05) * SUNLIGHT * open * mix(0.4, 1.0, life) * (1.0 - 0.8 * dusk);
    out_colour += rim * SKY * day * (0.10 + 0.55 * shine) * open;
    // This kind of surface is only what a line says of that it shines. The light on it is that of the sun or of the lamps.
    if abs(kind - 0.375) < 0.065 {
        out_colour += glint(p, tone) * light * life * 3.2;
    }
    // The panes of a house that is won glow by day too, and those of the others stay dark.
    let lit = select(paint.look.y, max(paint.look.y, 0.35) * life, number > 0.0);
    out_colour += (own * 0.4 + vec3(1.0, 0.70, 0.34)) * glow * lit * (0.6 + 1.6 * dusk);
    out_colour = mix(out_colour, vec3(1.3, 0.62, 0.14) + own * 0.2, edge * 0.85);
    let beyond = select(smoothstep(-0.1, 0.4, away - paint.piece.x), 0.0, own_life || paint.piece.z > 0.0);
    let new_piece = is_one_of(number, paint.piece.z);
    out_colour += select(beyond, 1.0, new_piece) * life * paint.piece.y * (own * 0.45 + vec3(1.0, 0.72, 0.34) * 0.14);
    let coming = select(0.0, shimmer(paint.next.y) * (1.0 - life), is_one_of(number, paint.next.x));
    out_colour += coming * (rim * vec3(1.0, 0.80, 0.45) * 0.9 + vec3(0.21, 0.155, 0.07) * open);
    out_colour += rim * paint.look.w * vec3(1.0, 0.78, 0.40) * 1.6;

    var out: FragmentOutput;
    out.color = vec4(film(out_colour), 1.0);
    return out;
}
