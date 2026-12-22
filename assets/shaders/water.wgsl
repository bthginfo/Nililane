// Painted sea for Nililane.
//
// Soft travelling swells tilt a per-pixel normal, thin bright lines dance over the
// shallows, and surf rolls in along every coast. The vertex colour holds the depth
// tint, its alpha the distance to the shore. Works on desktop and Android Vulkan 1.1.

#import bevy_pbr::{
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::{view, globals, lights},
}
#ifdef TONEMAP_IN_SHADER
#import bevy_core_pipeline::tonemapping::tone_mapping
#endif
#ifdef DISTANCE_FOG
#import bevy_pbr::{mesh_view_bindings::fog, pbr_functions::apply_fog}
#endif

struct WaterSettings {
    // rgb: colour multiplier for the vertex colours, a: overall brightness
    tint: vec4<f32>,
    // rgb: colour of sun glints and sparkles, a: glint strength
    glint: vec4<f32>,
    // x: roughness, y: animation speed, z: sparkle amount, w: swell height
    motion: vec4<f32>,
    // rgb: colour of the road of light under a low sun or the moon, a: its strength
    road: vec4<f32>,
};

@group(2) @binding(0) var<uniform> water: WaterSettings;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(2) color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

fn wave(p: vec2<f32>, t: f32, direction: vec2<f32>, number: f32, speed: f32, height: f32) -> vec3<f32> {
    let phase = dot(direction, p) * number + t * speed;
    let slope = cos(phase) * height * number;
    return vec3<f32>(sin(phase) * height, slope * direction.x, slope * direction.y);
}

// Height and slope of three travelling swells.
fn swell(p: vec2<f32>, t: f32) -> vec3<f32> {
    return wave(p, t, vec2<f32>(0.80, 0.60), 0.55, 1.05, 1.00)
        + wave(p, t, vec2<f32>(-0.45, 0.89), 0.93, 1.55, 0.62)
        + wave(p, t, vec2<f32>(0.95, -0.31), 1.73, 2.35, 0.31);
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    var world = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(vertex.position, 1.0),
    ).xyz;
    let t = globals.time * water.motion.y;
    let s = swell(world.xz, t);
    world.y += s.x * water.motion.w;
    out.world_position = world;
    out.clip_position = position_world_to_clip(world);
    out.color = vertex.color;
    return out;
}

fn hash(p: vec2<f32>) -> f32 {
    let q = vec2<u32>(vec2<i32>(p) + vec2<i32>(4096));
    var h = q.x * 1597334677u ^ q.y * 3812015801u;
    h = h * 747796405u + 2891336453u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    return f32((h >> 22u) ^ h) / 4294967295.0;
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), s.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), s.x),
        s.y
    );
}

// Must match `SHORE_REACH` in `src/world/landscape.rs`.
const SHORE_REACH: f32 = 8.0;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xz;
    let t = globals.time * water.motion.y;
    let rough = water.motion.x;
    let out = in.color.a * SHORE_REACH;
    let shallow = 1.0 - smoothstep(0.4, 6.5, out);

    // Three swells plus a small chop that wanders across them.
    let warp = noise(p * 0.21 + vec2<f32>(t * 0.05, -t * 0.03)) - 0.5;
    let swells = swell(p + warp * 2.6, t * 0.62);
    let chop_a = noise(p * vec2<f32>(1.15, 1.9) + vec2<f32>(t * 0.42, t * 0.21));
    let chop_b = noise(p * vec2<f32>(1.7, 1.25) - vec2<f32>(t * 0.24, t * 0.37) + 19.0);
    let tilt = swells.yz * rough * 0.42
        + (vec2<f32>(chop_a, chop_b) - 0.5) * rough * 1.7;
    let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));

    var to_sun = normalize(vec3<f32>(0.35, 0.80, 0.45));
    var sun_hue = vec3<f32>(1.0);
    if lights.n_directional_lights > 0u {
        let sun = lights.directional_lights[0];
        to_sun = sun.direction_to_light;
        sun_hue = sun.color.rgb / max(max(sun.color.r, sun.color.g), max(sun.color.b, 1e-4));
    }
    let to_eye = normalize(view.world_position.xyz - in.world_position);

    // Broad currents keep the open sea from being one flat colour.
    let current = noise(p * 0.085 + vec2<f32>(t * 0.012, 3.0)) * 0.7 + warp * 0.6;
    let light = 0.80 + 0.30 * clamp(dot(n, to_sun), 0.0, 1.0) + (current - 0.35) * 0.16;
    var color = in.color.rgb * water.tint.rgb * light;

    // Sky on the slopes that lean away from the viewer.
    let fresnel = pow(1.0 - clamp(dot(n, to_eye), 0.0, 1.0), 3.0);
    color += vec3<f32>(0.10, 0.17, 0.22) * fresnel * water.tint.a;

    // Thin threads of light: a net on the sandy ground, single streaks further out.
    let net_a = 1.0 - abs(chop_a * 2.0 - 1.0);
    let net_b = 1.0 - abs(chop_b * 2.0 - 1.0);
    let thread = pow(net_a * net_b, mix(9.0, 4.5, shallow));
    color += water.glint.rgb * (in.color.rgb * 0.6 + 0.12) * thread * mix(0.16, 0.50, shallow)
        * water.glint.a * water.tint.rgb;

    // Glitter on the side of the sun or moon.
    var sun_side = vec3<f32>(to_sun.x, 0.0, to_sun.z);
    if dot(sun_side, sun_side) < 1e-4 {
        sun_side = vec3<f32>(1.0, 0.0, 0.0);
    }
    let half_vector = normalize(vec3<f32>(0.0, 1.0, 0.0) + normalize(sun_side) * 0.40);
    let mirror = clamp(dot(n, half_vector), 0.0, 1.0);
    color += water.glint.rgb * sun_hue * pow(mirror, 90.0) * 0.16 * water.glint.a;

    // A low sun and the moon lay a road of broken light across the water.
    if water.road.a > 0.0 {
        let seen = view.world_position.xz;
        let away = normalize(vec2<f32>(-0.34, -1.0));
        let side = vec2<f32>(-away.y, away.x);
        let from_eye = p - seen;
        let aside = dot(from_eye, side) + 1.5 + (chop_b - 0.5) * 1.6;
        let wide = 1.7 + 0.04 * length(from_eye);
        let path = exp(-aside * aside / (wide * wide));
        let ripple = smoothstep(0.62, 0.74, noise(p * vec2<f32>(1.7, 9.5) + vec2<f32>(t * 0.30, t * 0.9)) * 0.72
            + chop_a * 0.28);
        color += water.road.rgb * water.road.a * path * (0.10 + ripple);
        // The last or first light warms the whole surface a little.
        color += water.road.rgb * water.road.a * 0.10 * smoothstep(0.55, 1.0, net_a * net_b);
    }

    // Whitecaps when the wind picks up.
    let gale = clamp((rough - 0.21) * 5.5, 0.0, 1.0);
    let crest = smoothstep(0.62, 0.86, chop_a * 0.55 + (swells.x * 0.26 + 0.5) * 0.45);
    // Surf: a seam that breathes along the coast and waves that roll in and fade.
    let torn = noise(p * 2.3 + vec2<f32>(t * 0.16, -t * 0.11));
    let sweep = noise(p * 0.42 + 7.0);
    let edge = out + (torn - 0.5) * 0.42;
    // Flat bays, where the distance runs out before the sand does, stay clear water with
    // a few torn patches instead of turning into one white sheet.
    let wash = 0.10 * sin(t * 0.85 + sweep * 9.0);
    let bay = mix(0.34 * smoothstep(0.52, 0.78, torn), 1.0, smoothstep(0.0, 0.14, out));
    let seam = (1.0 - smoothstep(0.10, 0.34, edge - wash)) * bay;
    let roll = fract(out * 0.44 + t * 0.10 + sweep * 1.4);
    let line = smoothstep(0.0, 0.05, roll) * (1.0 - smoothstep(0.07, 0.20, roll))
        * (1.0 - smoothstep(0.5, 2.0, out)) * smoothstep(0.34, 0.62, torn);
    let foam = clamp(seam * 0.90 + line * 0.42 + crest * gale * 0.55, 0.0, 1.0);
    color = mix(color, vec3<f32>(0.78, 0.90, 0.88) * (0.25 + 0.75 * water.tint.rgb), foam);

    // Tiny twinkles that come and go across the surface.
    let q = p * 0.95;
    let cell = floor(q);
    let seed = hash(cell);
    let offset = vec2<f32>(hash(cell + vec2<f32>(17.0, 3.0)), hash(cell + vec2<f32>(5.0, 29.0)));
    let spot = fract(q) - 0.25 - offset * 0.5;
    let life = fract(globals.time * (0.18 + seed * 0.27) + seed * 11.0);
    let flash = clamp(1.0 - abs(life - 0.5) * 7.0, 0.0, 1.0);
    let dot_size = 1.0 - smoothstep(0.025, 0.075, length(spot * vec2<f32>(1.0, 1.7)));
    // From far away the twinkles would look like stars.
    let near = 1.0 - smoothstep(30.0, 52.0, length(view.world_position.xyz - in.world_position));
    let sparkle = near * step(0.72, seed) * flash * dot_size * water.motion.z * 0.85;
    color += water.glint.rgb * sparkle;

    color *= water.tint.a;
    var output = vec4<f32>(color, 1.0);
#ifdef DISTANCE_FOG
    output = apply_fog(fog, output, in.world_position, view.world_position.xyz);
#endif
#ifdef TONEMAP_IN_SHADER
    output = tone_mapping(output, view.color_grading);
#endif
    return output;
}
