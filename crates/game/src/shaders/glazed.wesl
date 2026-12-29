// SPDX-License-Identifier: Apache-2.0
// Painted tiles in a page: a frame on plaster, and glazed tiles with their thickness, their relief and the light on them.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Glaze {
    // What it is: 0 a wall with its frame, 1 a tile, 2 a round plate, 3 the place of a plate with its drawing. Then the room around it, and for a wall its tiles across and up.
    kind: vec4<f32>,
    // How far it is turned, in radians. Then the light that runs over it, from 0 to 1, and how large the frame is.
    turn: vec4<f32>,
    // The colour of the frame, and its pattern.
    paint: vec4<f32>,
    // For each tile of a wall: 0 there is a drawing, 1 a faint one, 2 a tile lies on it. The last two: the first one shown.
    states: array<vec4<f32>, 2>,
}

@group(1) @binding(0) var<uniform> glaze: Glaze;
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var smooth_: sampler;
@group(1) @binding(3) var lines: texture_2d<f32>;
@group(1) @binding(4) var frames: texture_2d<f32>;

const SUN: vec3<f32> = vec3(-0.502, -0.603, 0.620);
const CREAM: vec3<f32> = vec3(0.98, 0.93, 0.78);
const EARTH: vec3<f32> = vec3(0.33, 0.062, 0.030);

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x * 7.13);
}

fn rough(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

// Glaze: some light from everywhere, the sun, and its mirror image in the wet surface. `eye` is where whoever looks is seen from.
fn lit(colour: vec3<f32>, n: vec3<f32>, eye: vec3<f32>, gloss: f32) -> vec3<f32> {
    let sun = min(max(dot(n, SUN), 0.0) / SUN.z, 1.22);
    let mirror = max(dot(n, normalize(SUN + eye)), 0.0);
    // A small bright point, and a little shine around it.
    let shine = 0.55 * smoothstep(0.0, 1.0, pow(mirror, 420.0)) + 0.16 * pow(mirror, 40.0);
    return colour * (0.44 + 0.56 * sun) + vec3(1.0, 0.97, 0.90) * shine * gloss;
}

fn over(below: vec4<f32>, above: vec3<f32>, share: f32) -> vec4<f32> {
    return vec4(mix(below.rgb, above, share), below.a + (1.0 - below.a) * share);
}

// Four points of a pixel, so that a large picture is calm where it is seen small.
fn seen(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let a = 0.25 * dx + 0.25 * dy;
    let b = 0.25 * dx - 0.25 * dy;
    return 0.25 * (textureSampleLevel(picture, smooth_, at + a, 0.0) + textureSampleLevel(picture, smooth_, at - a, 0.0)
        + textureSampleLevel(picture, smooth_, at + b, 0.0) + textureSampleLevel(picture, smooth_, at - b, 0.0));
}

// The drawings lie over each other, one in each colour.
fn drawn(at: vec2<f32>, one: vec3<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let a = 0.25 * dx + 0.25 * dy;
    let b = 0.25 * dx - 0.25 * dy;
    return 0.25 * dot(one, textureSampleLevel(lines, smooth_, at + a, 0.0).rgb + textureSampleLevel(lines, smooth_, at - a, 0.0).rgb
        + textureSampleLevel(lines, smooth_, at + b, 0.0).rgb + textureSampleLevel(lines, smooth_, at - b, 0.0).rgb);
}

// Bare plaster at a place, with what the painter drew on it first. `cell` is the drawing on the sheet: 3 across, and 3 in each.
fn plaster(p: vec2<f32>, cell: f32, faint: f32, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let grain = rough(p * 9.0) * 0.55 + rough(p * 31.0) * 0.45;
    let ground = vec3(0.66, 0.56, 0.43) * (0.84 + 0.30 * grain);
    let inside = clamp(fract(p), vec2(0.004), vec2(0.996));
    let sheet = vec2(3.0, 1.0);
    let begin = vec2(floor(cell / 3.0 + 0.01), 0.0);
    let which = cell - 3.0 * begin.x;
    let one = vec3(step(which, 0.5), step(0.5, which) * step(which, 1.5), step(1.5, which));
    let ink = drawn((begin + inside) / sheet, one, dx / sheet, dy / sheet);
    // The level is to be read on a dim screen too, so it is never faint. It stands at the lower right.
    let level = cell < 5.5 && inside.x > 0.70 && inside.y > 0.78;
    let share = select(mix(1.0, 0.84, faint) * (0.78 + 0.22 * rough(p * 47.0)), 1.0, level);
    return mix(ground, EARTH, ink * share);
}

fn state(n: i32) -> f32 {
    return glaze.states[n / 4][n % 4];
}

// One cell of a pattern: how much of it is cream, over so much of the cell as a pixel covers. Without that it has steps where it is
// small.
fn pattern(at: vec2<f32>, corner: f32, wide: f32) -> f32 {
    var sum = 0.0;
    for (var k = 0; k < 16; k++) {
        let off = (vec2(f32(k % 4), f32(k / 4)) - 1.5) * 0.25 * wide;
        let inside = clamp(at + off, vec2(0.01), vec2(0.99));
        sum += textureSampleLevel(frames, smooth_, (vec2(glaze.paint.w, corner) + inside) / vec2(4.0, 2.0), 0.0).r;
    }
    return sum / 16.0;
}

fn wall(uv: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let many = glaze.kind.zw;
    let edge = glaze.turn.w;
    let whole = many + 2.0 * edge;
    // In tiles, from the upper left corner of the picture.
    let p = uv * whole - edge;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let one = length(vec2(dx.x, dy.y)) * 0.75;
    let q = abs(p - 0.5 * many) - 0.5 * many;
    let out = max(q.x, q.y);
    if (out < 0.0) {
        let at = vec2<i32>(clamp(floor(p), vec2(0.0), many - 1.0));
        // The rows are counted from below.
        let n = at.x + (i32(many.y) - 1 - at.y) * i32(many.x);
        let first = glaze.states[1].z;
        var c = plaster(p, first + f32(n), min(state(n), 1.0), dx, dy);
        if (many.x < 1.5 && state(0) > 1.5) {
            // One that is won, small: from the sheet with all six, 2 across and 3 up.
            let begin = vec2(first % 2.0, 2.0 - floor(first / 2.0));
            let sheet = vec2(2.0, 3.0);
            let at_ = (begin + clamp(p, vec2(0.006), vec2(0.994))) / sheet;
            let w = vec2(max(0.0065, 0.6 * one)) / sheet;
            let hx = textureSampleLevel(picture, smooth_, at_ + vec2(w.x, 0.0), 0.0).a - textureSampleLevel(picture, smooth_, at_ - vec2(w.x, 0.0), 0.0).a;
            let hy = textureSampleLevel(picture, smooth_, at_ + vec2(0.0, w.y), 0.0).a - textureSampleLevel(picture, smooth_, at_ - vec2(0.0, w.y), 0.0).a;
            c = lit(seen(at_, dx / sheet, dy / sheet).rgb, normalize(vec3(-vec2(hx, hy) * 3.0, 1.0)), vec3(0.0, 0.0, 1.0), 0.6);
        }
        // The joints between them, and the shadow of the frame and of every tile that lies there already.
        let j = abs(fract(p) - 0.5);
        c *= 1.0 - 0.28 * smoothstep(0.5 - 0.012 - one, 0.5 - 0.004, max(j.x, j.y));
        c *= 1.0 - 0.42 * (1.0 - smoothstep(0.0, 0.085, p.x)) - 0.42 * (1.0 - smoothstep(0.0, 0.085, p.y));
        let f = fract(p);
        if (at.x > 0 && state(n - 1) > 1.5) {
            c *= 1.0 - 0.40 * (1.0 - smoothstep(0.0, 0.06, f.x));
        }
        if (at.y > 0 && state(n + i32(many.x)) > 1.5) {
            c *= 1.0 - 0.40 * (1.0 - smoothstep(0.0, 0.06, f.y));
        }
        return vec4(c, 1.0);
    }
    // On the frame: along it, and across it from the inside.
    let beside = q.x > q.y;
    let corner = min(q.x, q.y) > 0.0;
    var cell = vec2(0.0);
    var axis = vec2(1.0, 0.0);
    if (corner) {
        cell = q / edge;
        cell = select(1.0 - cell, cell, p > vec2(0.0));
    } else {
        let long = select(many.x, many.y, beside);
        let count = round(long / (0.92 * edge));
        let along = select(p.x, p.y, beside) / long * count;
        cell = vec2(fract(along), 1.0 - out / edge);
        axis = select(vec2(1.0, 0.0), vec2(0.0, 1.0), beside);
    }
    let kind = select(0.0, 1.0, corner);
    let wide = 1.5 * one / edge;
    let step_ = max(0.02, one / edge);
    let ink = pattern(cell, kind, wide);
    let slope = vec2(pattern(cell + vec2(step_, 0.0), kind, wide) - pattern(cell - vec2(step_, 0.0), kind, wide),
        pattern(cell + vec2(0.0, step_), kind, wide) - pattern(cell - vec2(0.0, step_), kind, wide));
    // Back to how it lies on the page.
    var lean = slope;
    if (!corner) {
        let side = sign(p - 0.5 * many);
        lean = select(vec2(slope.x, -slope.y * side.y), vec2(-slope.y * side.x, slope.x), beside);
    } else {
        lean = slope;
    }
    let ends = min(out, edge - out) / edge;
    let rim = 1.0 - smoothstep(0.030, 0.030 + 1.5 * one / edge, abs(ends - 0.095));
    var n = vec3(-lean * 0.75, 1.0);
    // Its edges are round.
    let away = sign(p - 0.5 * many) * select(vec2(0.0, 1.0), vec2(1.0, 0.0), beside);
    n += vec3(away * (smoothstep(0.93, 1.0, out / edge) - 1.4 * (1.0 - smoothstep(0.0, 0.07, out / edge))), 0.0);
    let ground = glaze.paint.rgb * (0.90 + 0.20 * rough(p * 6.0));
    let c = mix(ground, CREAM, max(mix(smoothstep(0.25, 0.75, ink), ink, clamp(wide * 6.0, 0.0, 1.0)), rim));
    return vec4(lit(c, normalize(n), vec3(0.0, 0.0, 1.0), 0.6), 1.0 - smoothstep(edge - one, edge, out));
}

fn lean(at: vec2<f32>, w: f32) -> vec2<f32> {
    let x = textureSampleLevel(picture, smooth_, at + vec2(w, 0.0), 0.0).a - textureSampleLevel(picture, smooth_, at - vec2(w, 0.0), 0.0).a;
    let y = textureSampleLevel(picture, smooth_, at + vec2(0.0, w), 0.0).a - textureSampleLevel(picture, smooth_, at - vec2(0.0, w), 0.0).a;
    return vec2(x, y) / w;
}

// A tile or a plate, seen by an eye that stands four of its sides away.
fn thing(uv: vec2<f32>) -> vec4<f32> {
    const FAR: f32 = 4.0;
    const THICK: f32 = 0.075;
    let is_round = glaze.kind.x > 1.5;
    let p = (uv - 0.5) * (1.0 + 2.0 * glaze.kind.y);
    let d1 = dpdx(p);
    let d2 = dpdy(p);
    let one = length(vec2(d1.x, d2.y)) * 0.75;
    let cx = cos(glaze.turn.x);
    let sx = sin(glaze.turn.x);
    let cy = cos(glaze.turn.y);
    let sy = sin(glaze.turn.y);
    let right = vec3(cy, sx * sy, sy * cx);
    let down = vec3(0.0, cx, -sx);
    let front = vec3(-sy, sx * cy, cx * cy);
    // The ray in the space of the tile.
    let eye = vec3(dot(vec3(0.0, 0.0, FAR), right), dot(vec3(0.0, 0.0, FAR), down), dot(vec3(0.0, 0.0, FAR), front));
    let ray = vec3(p, 0.0) - vec3(0.0, 0.0, FAR);
    let go = vec3(dot(ray, right), dot(ray, down), dot(ray, front));
    var all = vec4(0.0);
    // Its side, layer by layer from the back, then the front.
    for (var k = 6; k >= 0; k--) {
        let z = -THICK * f32(k) / 6.0;
        let q = eye.xy + go.xy * ((z - eye.z) / go.z);
        let o = abs(q) - 0.5;
        let square = length(max(o + 0.016, vec2(0.0))) + min(max(o.x, o.y) + 0.016, 0.0) - 0.016;
        let share = 1.0 - smoothstep(-one, 0.0, select(square, length(q) - 0.4854, is_round));
        if (glaze.kind.x > 2.5) {
            if (k == 0) {
                let c = plaster(q + 0.5, glaze.states[1].z, 0.0, d1, d2);
                all = over(all, c * (1.0 - 0.35 * smoothstep(0.40, 0.4854, length(q)) * smoothstep(-0.2, 0.5, -q.x - q.y)), share);
            }
        } else if (k > 0) {
            let clay = mix(vec3(0.60, 0.33, 0.20), vec3(0.86, 0.83, 0.76), smoothstep(0.5, 0.2, f32(k) / 6.0));
            all = over(all, clay * (0.55 + 0.35 * f32(6 - k) / 6.0), share);
        } else if (share > 0.0) {
            var at = q + 0.5;
            // What stands higher is met earlier.
            let slide = go.xy / go.z * 0.045;
            at += slide * (textureSampleLevel(picture, smooth_, at, 0.0).a - 0.15);
            at = clamp(at, vec2(0.002), vec2(0.998));
            let paint = seen(at, d1, d2);
            // How it leans, over a short and a longer way: a height has only 256 steps, and one way alone would show them.
            let w = max(0.0030, 0.9 * one);
            let slope = 0.45 * lean(at, w) + 0.55 * lean(at, 2.6 * w);
            var n = vec3(-slope * 0.052, 1.0);
            // The glaze is never quite even, and round at the edge.
            n += vec3(rough(at * 7.0) - 0.5, rough(at * 7.0 + 40.0) - 0.5, 0.0) * 0.05;
            let end = select(smoothstep(vec2(0.470), vec2(0.5), abs(q)) * sign(q), normalize(q + 1e-5) * smoothstep(0.462, 0.4854, length(q)), is_round);
            n += vec3(end * 0.9, 0.0);
            n = normalize(n);
            let world = normalize(right * n.x + down * n.y + front * n.z);
            let view = normalize(ray);
            var c = lit(paint.rgb, world, -view, 1.0);
            // A window somewhere behind whoever looks: it wanders over the glaze when the tile turns.
            let r = reflect(view, world);
            let pane = smoothstep(0.10, 0.03, abs(r.x + 0.42)) * smoothstep(0.30, 0.16, abs(r.y + 0.30));
            c += vec3(0.80, 0.90, 1.0) * pane * 0.42;
            // The light that runs over it once it is in its place.
            let run = glaze.turn.z * 2.6 - 1.3;
            let band = (q.x + q.y) * 0.7071 - run * 0.7071 * 1.3;
            c += vec3(1.0, 0.98, 0.92) * exp(-band * band * 70.0) * (0.34 + 0.8 * max(world.z - 0.90, 0.0)) * step(0.001, glaze.turn.z) * step(glaze.turn.z, 0.999);
            all = over(all, c, share);
        }
    }
    return all;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    if (glaze.kind.x < 0.5) {
        return wall(in.uv, in.size);
    }
    return thing(in.uv);
}
