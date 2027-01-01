// Draws a grid of how solid the ground is (sand.rs) with crisp edges at any
// screen size: each pixel finds how far it is from where the grid crosses 0.5.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Look {
    // At the top, and at the bottom.
    base: vec4<f32>,
    deep: vec4<f32>,
    // The line drawn just inside the edge, as a tint.
    edge: vec4<f32>,
    // Fossils, and the line around them; see-through for none.
    bone: vec4<f32>,
    bone_edge: vec4<f32>,
    // The bright band or shadow.
    light: vec4<f32>,
    // How far up to look for what's above, how soft its edge is, and 1 for a
    // shadow under it or 0 for light where there's nothing. Last, 1 for plain
    // colour with no specks or stones.
    light_from: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: Look;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var grid: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var grid_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var fossils: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var fossil_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var cover: texture_2d<f32>;

// The same as WORLD, the grid's size and RAMP in sand.rs.
const WORLD = vec2<f32>(960.0, 720.0);
const CELLS = vec2<f32>(240.0, 180.0);
const RAMP = 8.0;
/// How solid the ground is where the line ends, and how big a square holds one speck or stone,
/// in world units.
const LINE = 0.75;
const SPECK = 9.0;
const STONE = 64.0;

/// How solid the grid is at `p`, blended smoothly over 4 x 4 cells (a cubic
/// B-spline, in four reads): with plain blending, the cells show as corners.
fn solid(p: vec2<f32>) -> f32 {
    let at = p / WORLD * CELLS - 0.5;
    let f = fract(at);
    let i = at - f;
    let g = 1.0 - f;
    let w0 = g * g * g / 6.0;
    let w1 = 2.0 / 3.0 - 0.5 * f * f * (2.0 - f);
    let w3 = f * f * f / 6.0;
    let w2 = 1.0 - w0 - w1 - w3;
    let low = w0 + w1;
    let high = w2 + w3;
    let a = (i - 0.5 + w1 / low) / CELLS;
    let b = (i + 1.5 + w3 / high) / CELLS;
    return low.y * (low.x * read(a) + high.x * read(vec2(b.x, a.y)))
        + high.y * (low.x * read(vec2(a.x, b.y)) + high.x * read(b));
}

fn read(uv: vec2<f32>) -> f32 {
    return textureSampleLevel(grid, grid_sampler, uv, 0.0).r;
}

/// Three numbers from 0 to 1, the same every time for a square.
fn random(square: vec2<f32>) -> vec3<f32> {
    let s = vec2<u32>(vec2<i32>(square) + 64);
    var h = (s.x * 0x9E3779B1u) ^ (s.y * 0x85EBCA77u);
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = h ^ (h >> 13u);
    return vec3<f32>(vec3(h, h >> 8u, h >> 16u) & vec3(255u)) / 255.0;
}

/// Dark and light specks, as brightness.
fn grain(p: vec2<f32>, pixel: f32) -> f32 {
    let square = floor(p / SPECK);
    let r = random(square);
    let middle = (square + 0.25 + 0.5 * r.xy) * SPECK;
    let inside = clamp((1.5 - distance(p, middle)) / pixel + 0.5, 0.0, 1.0);
    let tint = select(select(0.0, 0.1, r.z > 0.8), -0.14, r.z < 0.25);
    return 1.0 + tint * inside;
}

/// Rounded stones, one in some of the squares, as brightness.
fn stones(p: vec2<f32>, pixel: f32) -> f32 {
    let square = floor(p / STONE);
    let r = random(square + 31.0);
    if r.z > 0.4 {
        return 1.0;
    }
    let size = 4.0 + 9.0 * r.z;
    let offset = p - (square + 0.35 + 0.3 * r.xy) * STONE;
    let d = length(offset * vec2(0.75, 1.0)) - size;
    let inside = clamp(0.5 - d / pixel, 0.0, 1.0);
    // Lit from above.
    let lit = clamp(0.5 - (length((offset - vec2(-1.0, 1.8)) * vec2(0.75, 1.0)) - size + 2.2) / pixel, 0.0, 1.0);
    return 1.0 - 0.09 * inside + 0.13 * inside * lit;
}

/// Which layer of soil, from 0 at the top to 1 at the bottom, with wavy edges.
fn layer(p: vec2<f32>, pixel: f32) -> f32 {
    var deep = 0.0;
    for (var i = 0; i < 4; i++) {
        let k = f32(i);
        let edge = 505.0 - 122.0 * k
            + 11.0 * sin(p.x / (83.0 + 17.0 * k) + 2.1 * k)
            + 5.0 * sin(p.x / (31.0 + 4.0 * k) + k);
        deep += 0.25 * clamp((edge - p.y) / pixel + 0.5, 0.0, 1.0);
    }
    return deep;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = vec2(in.uv.x, 1.0 - in.uv.y) * WORLD;
    // How many world units a screen pixel covers.
    let pixel = fwidth(p.x);
    let v = solid(p);
    // The ramp is less steep where sand has crumbled, so measure it. But not
    // as flat where there's no edge near.
    let step = max(fwidth(v), 0.3 * pixel / RAMP);
    // Fossils are distances too: 0.5 at a bone's edge.
    let b = textureSampleLevel(fossils, fossil_sampler, p / WORLD, 0.0).r;
    let bone_step = max(fwidth(b), 0.3 * pixel / RAMP);
    let alpha = clamp((v - 0.5) / step + 0.5, 0.0, 1.0);
    if alpha == 0.0 {
        return vec4(0.0);
    }
    let inner = clamp((v - LINE) / step + 0.5, 0.0, 1.0);

    let ground = mix(look.base.rgb, look.deep.rgb, layer(p, pixel));
    var inside = ground * mix(grain(p, pixel) * stones(p, pixel), 1.0, look.light_from.w);
    let outline = clamp((b - 0.15) / bone_step + 0.5, 0.0, 1.0);
    let bone = clamp((b - 0.5) / bone_step + 0.5, 0.0, 1.0);
    inside = mix(inside, ground * look.bone_edge.rgb, outline * look.bone_edge.a);
    inside = mix(inside, look.bone.rgb, bone * look.bone.a);

    // Light from above: a bright band where there's nothing just over the
    // ground, or a shadow where there is something over the open.
    let over = textureSampleLevel(cover, grid_sampler, (p + vec2(0.0, look.light_from.x)) / WORLD, 0.0).r;
    let covered = clamp((over - 0.5) / (look.light_from.y * 2.0) + 0.5, 0.0, 1.0);
    let lit = mix(1.0 - covered, covered, look.light_from.z);
    inside = mix(inside, look.light.rgb, lit * look.light.a);

    let color = mix(ground * look.edge.rgb, inside, inner);
    return vec4(color, look.base.a * alpha);
}
