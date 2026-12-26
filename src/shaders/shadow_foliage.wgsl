struct FrameUniform {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    sky_color: vec4<f32>,
    ground_color: vec4<f32>,
    fog_color: vec4<f32>,
    params: vec4<f32>,
    pl_pos_range: array<vec4<f32>, 20>,
    pl_col_int: array<vec4<f32>, 20>,
    biome_sky_top: vec4<f32>,
    biome_sky_mid: vec4<f32>,
    biome_sky_hor: vec4<f32>,
    biome_water_deep: vec4<f32>,
    biome_water_shallow: vec4<f32>,
    biome_terrain_rock: vec4<f32>,
};

struct ObjectUniform {
    model: mat4x4<f32>,
    base_color: vec4<f32>,
    emissive_color: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(1) @binding(0) var<storage, read> objs: array<ObjectUniform>;
@group(1) @binding(1) var<storage, read> inst_ids: array<u32>;
@group(2) @binding(0) var t_diffuse: texture_2d<f32>;
@group(2) @binding(1) var s_diffuse: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

fn tree_wind_gust(origin: vec3<f32>, t: f32) -> f32 {
    let tree_ph = origin.x * 0.13 + origin.z * 0.11;
    return 0.58 + 0.34 * sin(t * 0.85 - tree_ph) + 0.18 * sin(t * 1.95 - tree_ph * 1.7 + 1.1);
}

fn tree_wind_world(local_pos: vec3<f32>, origin: vec3<f32>, sc: f32, t: f32) -> vec3<f32> {
    let wdir = vec2<f32>(0.9255, 0.3786);
    let wperp = vec2<f32>(-0.3786, 0.9255);
    let tree_ph = origin.x * 0.13 + origin.z * 0.11;
    let gust = tree_wind_gust(origin, t);
    let h_t = clamp(local_pos.y / 7.2, 0.0, 1.0);
    let r_w = clamp(length(local_pos.xz) / 2.6, 0.0, 1.0);

    let trunk_bend = h_t * h_t * 0.15 * gust;
    let trunk_cross = h_t * h_t * 0.055 * sin(t * 1.35 + tree_ph * 2.1);

    let az = atan2(local_pos.z, local_pos.x);
    let bough_ph = tree_ph * 2.3 + az * 2.0 + local_pos.y * 1.15;
    let bough_lat = r_w * (0.095 * sin(t * 2.35 + bough_ph) * (0.65 + 0.55 * gust));
    let bough_bob = r_w * (0.075 * cos(t * 2.65 + bough_ph * 1.2) * (0.60 + 0.55 * gust));

    let dx = wdir.x * trunk_bend + wperp.x * (trunk_cross + bough_lat);
    let dz = wdir.y * trunk_bend + wperp.y * (trunk_cross + bough_lat);
    return vec3<f32>(dx, bough_bob, dz) * sc;
}

@vertex
fn vs_main(in: VsIn, @builtin(instance_index) inst: u32) -> VsOut {
    let obj = objs[inst_ids[inst]];
    let origin = obj.model[3].xyz;
    let sc = length(obj.model[0].xyz);
    let wp = (obj.model * vec4<f32>(in.pos, 1.0)).xyz + tree_wind_world(in.pos, origin, sc, frame.params.x);
    var out: VsOut;
    out.clip_pos = frame.light_view_proj * vec4<f32>(wp, 1.0);
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: VsOut) {
    if (textureSample(t_diffuse, s_diffuse, in.uv).a < 0.44) {
        discard;
    }
}
