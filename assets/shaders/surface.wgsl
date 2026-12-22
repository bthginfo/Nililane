// The painted low-poly surface of Nililane: buildings, plants, ground and people.
//
// It keeps Bevy's sun, lamps and shadows and adds what a flat vertex colour lacks:
// cool light from the sky and warm light from the ground, a soft rim, hand-painted
// grain, drifting cloud shadows, wind in the leaves and windows that light up at
// night. Everything is computed from a few uniforms, without textures.

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    mesh_functions,
    mesh_view_bindings::{globals, lights, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    skinning,
    view_transformations::position_world_to_clip,
}

struct SurfaceSettings {
    // rgb: tint of the ambient light from above, a: night, 0 to 1
    sky: vec4<f32>,
    // rgb: tint of the ambient light from below, a: wind strength
    ground: vec4<f32>,
    // rgb: colour of the rim light, a: depth of the cloud shadows
    rim: vec4<f32>,
    // x: painted grain, yzw: where Nili stands
    detail: vec4<f32>,
    // x: dusk, 0 to 1, while the windows light up one after the other,
    // yzw: a strip of street that stays in view: x of its middle, half its width, z
    hour: vec4<f32>,
};

@group(2) @binding(100) var<uniform> surface: SurfaceSettings;

// Must match `Finish` in `src/world/mesh.rs`.
fn sway_of(alpha: f32) -> f32 {
    if alpha > 0.45 && alpha < 0.96 {
        return clamp((0.95 - alpha) / 0.40, 0.0, 1.0);
    }
    return 0.0;
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
#ifdef SKINNED
    let world_from_local = skinning::skin_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex.instance_index
    );
    out.world_normal = skinning::skin_normals(world_from_local, vertex.normal);
#else
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex.normal,
        vertex.instance_index
    );
#endif
    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(vertex.position, 1.0)
    );
#ifdef VERTEX_COLORS
    out.color = vertex.color;
    let sway = sway_of(vertex.color.a);
    if sway > 0.0 {
        let p = out.world_position.xyz;
        let t = globals.time;
        let gust = 0.6 + 0.4 * sin(t * 0.61 + p.x * 0.17 + p.z * 0.11);
        let bend = sin(t * 1.55 + p.x * 0.62 + p.z * 0.47) * gust;
        let flutter = sin(t * 4.7 + p.x * 5.1 + p.y * 6.3 + p.z * 4.3) * 0.28;
        let push = (bend + flutter) * sway * surface.ground.a * 0.085;
        out.world_position.x += push;
        out.world_position.z += push * 0.45;
        out.world_position.y -= abs(push) * 0.18;
    }
#endif
    out.position = position_world_to_clip(out.world_position.xyz);
#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
#endif
#ifdef VERTEX_UVS_B
    out.uv_b = vertex.uv_b;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
    return out;
}

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = mix(hash3(i), hash3(i + vec3<f32>(1.0, 0.0, 0.0)), s.x);
    let b = mix(hash3(i + vec3<f32>(0.0, 1.0, 0.0)), hash3(i + vec3<f32>(1.0, 1.0, 0.0)), s.x);
    let c = mix(hash3(i + vec3<f32>(0.0, 0.0, 1.0)), hash3(i + vec3<f32>(1.0, 0.0, 1.0)), s.x);
    let d = mix(hash3(i + vec3<f32>(0.0, 1.0, 1.0)), hash3(i + vec3<f32>(1.0, 1.0, 1.0)), s.x);
    return mix(mix(a, b, s.y), mix(c, d, s.y), s.z);
}

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), s.x),
        mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), s.x),
        s.y
    );
}

// Draws lawn, soil and sand: tufts and blades where the ground is green, pebbles where
// it is bare, and small flowers in the thick of the grass.
fn ground(base: vec3<f32>, p: vec3<f32>, up: f32, blur: f32) -> vec3<f32> {
    let q = p.xz;
    let broad = noise2(q * 0.85 + 5.0);
    let tufts = noise2(q * 4.3);
    let fine = noise2(q * vec2<f32>(19.0, 11.0) + tufts * 2.0);
    let sharp = 1.0 - clamp(blur * 9.0, 0.0, 1.0);
    // The border between grass and soil frays along the tufts.
    let green = smoothstep(-0.03, 0.05, base.g - base.r + (tufts - 0.5) * 0.07);
    let lawn = 1.0 + (tufts - 0.5) * 0.36 + (fine - 0.5) * 0.44 * sharp;
    let hue = mix(vec3<f32>(1.12, 1.03, 0.74), vec3<f32>(0.80, 1.00, 0.92), broad);
    let soil = 1.0 + (tufts - 0.5) * 0.12 + (fine - 0.5) * 0.15 * sharp;
    var color = base * mix(vec3<f32>(soil), hue * lawn, green);
    // Large quiet meadows, some sunny and some shaded, instead of one even carpet.
    let field = noise2(q * 0.13 + 27.0);
    color *= mix(vec3<f32>(1.0), mix(vec3<f32>(0.86, 0.95, 0.90), vec3<f32>(1.10, 1.06, 0.92), field), green);
    // Layers of rock step up the steep slopes, dark in the joints and light on the edges.
    let steep = smoothstep(0.07, 0.20, 1.0 - up) * (1.0 - green);
    if steep > 0.0 {
        let bent = p.y * 1.55 + (noise2(q * 0.55) - 0.5) * 1.5 + (tufts - 0.5) * 0.35;
        let course = fract(bent);
        let tone = hash2(vec2<f32>(floor(bent), 5.0));
        let soft = max(blur * 1.6, 0.05);
        let joint = 1.0 - smoothstep(0.03, 0.03 + soft + 0.10, course);
        let ledge = smoothstep(0.80 - soft, 0.97, course);
        let crack = smoothstep(0.80, 0.95, noise2(vec2<f32>((q.x + q.y) * 1.9, floor(bent) * 7.0)));
        let stone = (0.84 + tone * 0.30) * (1.0 - joint * 0.42) * (1.0 - crack * 0.16) + ledge * 0.20;
        color = mix(color, color * stone, steep);
    }
    // Flowers stand in drifts, pebbles lie everywhere on the bare ground.
    let drift = smoothstep(0.56, 0.74, noise2(q * 0.34 + 61.0));
    let detail = 1.0 - smoothstep(0.035, 0.085, blur);
    let cell = floor(q * 3.4);
    let seed = hash2(cell + 11.0);
    let spot = fract(q * 3.4) - 0.3 - 0.4 * vec2<f32>(hash2(cell + 3.0), hash2(cell + 7.0));
    let mark = 1.0 - smoothstep(0.07, 0.07 + max(blur * 3.4, 0.03), length(spot));
    if seed > 0.985 - drift * 0.46 && green > 0.7 {
        // Each drift has its own colour with a few strangers in it.
        let kind = floor(noise2(q * 0.21 + 90.0) * 3.2 + (hash2(cell + 19.0) - 0.5) * 0.9);
        var bloom = vec3<f32>(0.95, 0.90, 0.80);
        if kind >= 2.0 {
            bloom = vec3<f32>(0.80, 0.42, 0.52);
        } else if kind >= 1.0 {
            bloom = vec3<f32>(0.95, 0.64, 0.18);
        }
        color = mix(color, bloom, mark * 0.85 * detail + drift * (1.0 - detail) * 0.05);
    } else if seed > 0.72 && green < 0.3 {
        color = color * mix(1.0, 1.22 - step(0.86, seed) * 0.42, mark * 0.8);
    }
    return color;
}

// How much of a wall is left where it stands between the camera and Nili.
fn cover_before(p: vec3<f32>, spot: vec3<f32>, base: f32) -> f32 {
    let sight = spot - view.world_position.xyz;
    let far = length(sight);
    let way = sight / far;
    let to = p - view.world_position.xyz;
    let along = dot(to, way);
    if p.y < base + 0.5 || along > far - 0.55 {
        return 1.0;
    }
    // A short edge reads as a clean opening instead of a fine screen of dots.
    return smoothstep(0.80, 1.0, length(to - way * along));
}

fn cover_left(p: vec3<f32>) -> f32 {
    let nili = surface.detail.yzw;
    let left = cover_before(p, nili + vec3<f32>(0.0, 0.45, 0.0), nili.y);
    let width = surface.hour.z;
    if width <= 0.0 {
        return left;
    }
    // The spot of the strip that this very pixel hides.
    let to = p - view.world_position.xyz;
    let x = view.world_position.x + to.x * (surface.hour.w - view.world_position.z) / to.z;
    let spot = vec3<f32>(
        clamp(x, surface.hour.y - width, surface.hour.y + width),
        0.1,
        surface.hour.w,
    );
    return min(left, cover_before(p, spot, 0.0));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xyz;
    var finish = 1.0;
    var glow = vec3<f32>(1.0);
#ifdef VERTEX_COLORS
    finish = in.color.a;
    glow = in.color.rgb;
#endif
    // Slivers may extrapolate a dark corner below zero, which shows as black dots.
    pbr.material.base_color = vec4<f32>(max(pbr.material.base_color.rgb, vec3<f32>(0.001)), 1.0);
    // How much ground one pixel covers; derivatives must stay outside of branches.
    let blur = max(length(fwidth(p.xz)), 0.0001);
    // The ground itself always stays, only what stands on it gives way.
    if surface.detail.x > 0.0 && !(finish > 0.9601 && finish < 0.9649) {
        let q = in.position.xy;
        let grain = fract(52.9829189 * fract(dot(floor(q), vec2<f32>(0.06711056, 0.00583715))));
        if cover_left(p) < grain * 0.94 + 0.03 {
            discard;
        }
    }

    if (pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        var plain: FragmentOutput;
        plain.color = main_pass_post_lighting_processing(
            pbr,
            vec4<f32>(pbr.material.base_color.rgb * 1.25, 1.0)
        );
        return plain;
    }

    // Broad brush strokes and a fine grain, so large walls and lawns are never one flat tone.
    let skin = finish > 0.985 && finish < 0.995;
    let gloss = finish > 0.965 && finish <= 0.985;
    let floor_like = finish > 0.9601 && finish < 0.9649;
    var grain = surface.detail.x;
    if floor_like {
        grain = 0.0;
        pbr.material.base_color = vec4<f32>(ground(pbr.material.base_color.rgb, p, normalize(in.world_normal).y, blur), 1.0);
    }
    if skin || gloss {
        grain = 0.0;
    }
    if gloss {
        pbr.material.perceptual_roughness = 0.16;
        pbr.material.reflectance = vec3<f32>(0.62);
    }
    if grain > 0.0 {
        let broad = noise3(p * vec3<f32>(1.9, 3.1, 1.9)) - 0.5;
        let fine = noise3(p * vec3<f32>(11.0, 17.0, 11.0) + vec3<f32>(3.0, 7.0, 1.0)) - 0.5;
        let tone = 1.0 + (broad * 0.17 + fine * 0.10) * grain;
        pbr.material.base_color = vec4<f32>(
            pbr.material.base_color.rgb * vec3<f32>(tone, tone, 1.0 + (tone - 1.0) * 0.75),
            1.0
        );
    }

    // Light from the sky on what faces up, light bounced off the ground on what faces down.
    let up = pbr.N.y * 0.5 + 0.5;
    pbr.diffuse_occlusion = pbr.diffuse_occlusion
        * mix(surface.ground.rgb, surface.sky.rgb, up * up * (3.0 - 2.0 * up));

    var color = apply_pbr_lighting(pbr);
    let night = surface.sky.a;

    // Leaves let some sun through from behind.
    let sway = sway_of(finish);
    if sway > 0.0 && lights.n_directional_lights > 0u {
        let to_sun = lights.directional_lights[0].direction_to_light;
        let through = clamp(0.35 - dot(pbr.N, to_sun), 0.0, 1.0);
        color = vec4<f32>(
            color.rgb + pbr.material.base_color.rgb * vec3<f32>(0.55, 0.62, 0.18)
                * through * (1.0 - night) * 0.42,
            color.a
        );
    }

    // Light creeps around soft skin and tints the turn into shadow.
    if skin && lights.n_directional_lights > 0u {
        let to_sun = lights.directional_lights[0].direction_to_light;
        let turn = dot(pbr.N, to_sun);
        let wrap = smoothstep(-0.45, 0.25, turn) * (1.0 - smoothstep(0.05, 0.65, turn));
        color = vec4<f32>(
            color.rgb + pbr.material.base_color.rgb * vec3<f32>(0.62, 0.34, 0.36)
                * wrap * (1.0 - night) * 0.42,
            color.a
        );
    }

    // A soft rim separates shapes from the ground behind them.
    let edge = pow(1.0 - clamp(dot(pbr.N, pbr.V), 0.0, 1.0), 3.0) * (0.35 + 0.65 * up);
    color = vec4<f32>(
        color.rgb + (pbr.material.base_color.rgb * 0.75 + 0.05) * surface.rim.rgb * edge,
        color.a
    );

    // Shadows of drifting clouds.
    let cover = surface.rim.a;
    if cover > 0.0 {
        let drift = vec2<f32>(globals.time * 0.42, globals.time * 0.17);
        let q = vec3<f32>((p.xz - drift) * 0.085, 0.5);
        let cloud = smoothstep(0.50, 0.74, noise3(q) * 0.72 + noise3(q * 2.7) * 0.28);
        color = vec4<f32>(
            color.rgb * mix(vec3<f32>(1.0), vec3<f32>(0.70, 0.77, 0.86), cloud * cover),
            color.a
        );
    }

    if finish < 0.12 {
        // Flames shine on their own and flicker a little.
        let flicker = 0.93 + 0.07 * sin(globals.time * 8.3 + p.x * 9.0 + p.z * 7.0);
        color = vec4<f32>(glow * (1.15 + 0.85 * night) * flicker, color.a);
    } else if finish < 0.45 {
        // Panes mirror the sky by day; most rooms are lit after dusk.
        let room = hash3(floor(p * vec3<f32>(0.72, 0.95, 0.72) + 0.37));
        let shine = clamp(0.25 + 0.5 * noise3(p * 2.3), 0.0, 1.0) * (1.0 - night);
        let day = color.rgb + vec3<f32>(0.10, 0.17, 0.20) * shine;
        let lamp = vec3<f32>(1.75, 0.98, 0.40) * (0.62 + 0.45 * room);
        let dusk = smoothstep(room * 0.62, room * 0.62 + 0.16, surface.hour.x);
        let lit = max(smoothstep(0.12, 0.45, night), dusk * 0.92) * select(0.12, 1.0, room > 0.22);
        color = vec4<f32>(mix(day, lamp, lit), color.a);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, color);
    return out;
}
