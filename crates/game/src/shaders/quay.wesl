// SPDX-License-Identifier: Apache-2.0
// The dressed stone in the face of the quay: a glazed tile where something was won, and grooves where it is still ahead. It
// stands in the light of paint.wesl. The quay around it has its light from a map, so the shade of the capstones is worked out here.
import bevy_pbr::render::{forward_io::{VertexOutput, FragmentOutput}, mesh_view_bindings::view};

struct Stone {
    // From where the colour spreads, and how far it has come.
    wave: vec4<f32>,
    // What an old save brought along: a middle, and metres around it that have their colour.
    circle: vec4<f32>,
    // The bits of what is won; 0 for a row, 1 and 2 for the plates; lamps; dusk.
    look: vec4<f32>,
    // The colour around what is won.
    edge: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> stone: Stone;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var smooth_: sampler;

const SUN: vec3<f32> = vec3(-0.5497, 0.6197, 0.5597);
const SUNLIGHT: vec3<f32> = vec3(1.35, 1.22, 1.00);
const SKY: vec3<f32> = vec3(0.32, 0.37, 0.45);
const GROUND: vec3<f32> = vec3(0.26, 0.22, 0.18);
const CLAY: vec3<f32> = vec3(0.50, 0.49, 0.50);
const JOINT: vec3<f32> = vec3(0.352, 0.314, 0.246);

// Metres, as in quay.rs.
const TILE: f32 = 0.29;
const GAP: f32 = 0.012;
const RIM: f32 = 0.016;
const CORNER: vec2<f32> = vec2(-0.866, 0.052);
const FRONT: f32 = 0.045;
// The lower edge of the capstones, and how far they come out.
const CAP: vec2<f32> = vec2(0.37, 0.09);
// Pixels of a tile in the picture.
const SIDE: f32 = 128.0;

fn film(x: vec3<f32>) -> vec3<f32> {
    let c = x * 0.92;
    return clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), vec3(0.0), vec3(1.0));
}

// A place in the picture, from one in a tile: to the right and up.
fn there(at: vec2<f32>, column: f32, won: bool) -> vec2<f32> {
    let inside = clamp(vec2(at.x, 1.0 - at.y), vec2(0.6 / SIDE), vec2(1.0 - 0.6 / SIDE));
    return (vec2(column, select(1.0, 0.0, won)) + inside) / vec2(8.0, 2.0);
}

fn height(at: vec2<f32>, column: f32, won: bool) -> f32 {
    return textureSampleLevel(picture, smooth_, there(at, column, won), 0.0).a;
}

fn is_won(n: f32) -> bool {
    return n > -0.5 && n < 5.5 && ((u32(stone.look.x) >> u32(n + 0.5)) & 1u) == 1u;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let p = in.world_position.xyz;
    let face = normalize(in.world_normal);
    let eye = normalize(view.world_position.xyz - p);
    // Metres that a pixel covers, across and up.
    let wide = max(vec2(length(vec2(dpdx(p.x), dpdy(p.x))), length(vec2(dpdx(p.y), dpdy(p.y)))), vec2(0.0002));
    let one = max(wide.x, wide.y);
    let row = stone.look.y < 0.5;
    let front = face.z > 0.5;

    // Which tile, where in it, and how far inside of its edge.
    let step_ = TILE + GAP;
    let all = 6.0 * TILE + 5.0 * GAP;
    let number = select(0.0, clamp(floor((p.x - CORNER.x) / step_), 0.0, 5.0), row);
    let left = select(CORNER.x + (all - TILE) * 0.5, CORNER.x + number * step_, row);
    let at = (p.xy - vec2(left, CORNER.y)) / TILE;
    let column = select(5.0 + stone.look.y, number, row);
    let won = is_won(number);
    let near = min(at, 1.0 - at);
    let inside = select(0.47 - length(at - 0.5), min(near.x, near.y), row) * TILE;
    let cover = select(0.0, smoothstep(-0.5 * one, 0.5 * one, inside), front);

    // The picture has no smaller copies, so a few places of each pixel are looked at.
    var paint = vec3(0.0);
    for (var k = 0; k < 9; k++) {
        let off = (vec2(f32(k % 3), f32(k / 3)) - 1.0) / 3.0 * wide / TILE;
        paint += textureSampleLevel(picture, smooth_, there(at + off, column, won), 0.0).rgb / 9.0;
    }
    let w = max(1.2 / SIDE, 0.7 * one / TILE);
    let lean = vec2(height(at + vec2(w, 0.0), column, won) - height(at - vec2(w, 0.0), column, won),
        height(at + vec2(0.0, w), column, won) - height(at - vec2(0.0, w), column, won)) / (2.0 * w);

    // Around a tile that is won there is an edge in the colour of the language, and all the rest is stone.
    var ring = 0.0;
    if row && front {
        for (var k = -1; k < 2; k++) {
            let n = number + f32(k);
            if is_won(n) {
                let from_ = vec2(CORNER.x + n * step_, CORNER.y);
                let out_ = max(max(from_.x - p.x, p.x - from_.x - TILE), max(from_.y - p.y, p.y - from_.y - TILE));
                ring = max(ring, smoothstep(0.0125 + 0.5 * one, 0.0125 - 0.5 * one, out_));
            }
        }
    }
    let glazed = max(select(0.0, 1.0, won) * cover, ring * (1.0 - cover));
    let own = mix(mix(JOINT, stone.edge.rgb, ring), paint, cover);
    let gloss = mix(0.05, 1.0, glazed);
    let n = normalize(face + vec3(-lean * 0.052 * cover, 0.0));

    // What is won keeps its colour, and the stone has that of the quay.
    let ripple = sin(p.x * 3.1 + p.y * 2.3) * 0.16 + sin(p.z * 4.3 - p.x * 1.7) * 0.12;
    let behind = stone.wave.w - distance(p, stone.wave.xyz) + ripple;
    let kept = smoothstep(0.0, 0.45, stone.circle.w - distance(p, stone.circle.xyz) + ripple);
    let life = max(max(smoothstep(0.0, clamp(stone.wave.w * 0.3, 0.09, 0.45), behind), kept), glazed);
    let tone = dot(own, vec3(0.3, 0.6, 0.1));
    let colour = mix(CLAY * (0.72 + 0.5 * tone), own, life);

    let dusk = stone.look.w;
    let day = mix(vec3(1.0), vec3(0.16, 0.19, 0.36), dusk);
    let shade = CAP.x - (CAP.y - p.z) * SUN.y / SUN.z;
    let sun = smoothstep(-0.25, 1.0, dot(n, SUN)) * smoothstep(shade + 0.012, shade - 0.012, p.y);
    let open = mix(0.62, 1.0, smoothstep(CAP.x, 0.27, p.y)) * mix(0.8, 1.0, smoothstep(0.0, 0.12, p.y));
    var light = SUNLIGHT * sun + mix(GROUND, SKY, n.y * 0.5 + 0.5) * open;
    // The lamps stand on the quay, so little of their light comes down here. Glaze catches more of it.
    let lamps = stone.look.z * dusk * mix(0.12, 0.40, glazed);
    light = light * day + vec3(1.0, 0.66, 0.36) * lamps * open * (0.62 + 0.3 * n.z);
    light = mix(light * vec3(0.86, 0.93, 1.02) * 0.86, light, life);

    let nh = max(dot(n, normalize(SUN + eye)), 0.0);
    let nv = 1.0 - clamp(dot(n, eye), 0.0, 1.0);
    let shine = pow(nh, 48.0) * 0.5 * gloss * sun * (1.0 - 0.8 * dusk);
    var out: FragmentOutput;
    out.color = vec4(film(colour * light + shine * SUNLIGHT + nv * nv * nv * 0.5 * gloss * SKY * day), 1.0);
    return out;
}
