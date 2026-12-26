struct FrameUniform {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    sky_color: vec4<f32>,
    ground_color: vec4<f32>,
    fog_color: vec4<f32>,
    params: vec4<f32>, // x=time, y=dawn, z=fog_density, w=exposure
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
    params: vec4<f32>, // x=seed, y=core_tight, z=uv_scale, w=flags (6.0)
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(1) @binding(0) var<storage, read> objs: array<ObjectUniform>;
@group(1) @binding(1) var<storage, read> inst_ids: array<u32>;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) obj_idx: u32,
};

@vertex
fn vs_main(in: VsIn, @builtin(instance_index) inst: u32) -> VsOut {
    let obj_idx = inst_ids[inst];
    let obj = objs[obj_idx];
    let wp = obj.model * vec4<f32>(in.pos, 1.0);
    var out: VsOut;
    out.clip_pos = frame.view_proj * wp;
    out.world_pos = wp.xyz;
    out.uv = in.uv;
    out.obj_idx = obj_idx;
    return out;
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let obj = objs[in.obj_idx];
    let seed = obj.params.x;
    let core_w = clamp(obj.params.y, 0.25, 1.5);
    let end_taper = clamp(min(in.uv.y, 1.0 - in.uv.y) * 5.0, 0.0, 1.0);
    let n_crackle = (noise2(vec2<f32>(in.uv.y * 7.5 + seed * 13.7, frame.params.x * 16.0 + seed * 5.3)) - 0.5) * end_taper;
    let dx = abs((in.uv.x - 0.5) * 2.0 + n_crackle * 0.14);
    let dy = max(abs((in.uv.y - 0.5) * 2.0) - 0.86, 0.0) / 0.14;
    let r = min(sqrt(dx * dx + dy * dy), 1.0);
    let fade_edge = 1.0 - smoothstep(0.58, 0.995, r);

    let core = exp(-r * r * (82.0 / max(core_w, 0.3))) * fade_edge;
    let inner = exp(-r * 7.8) * fade_edge;
    let outer = exp(-r * 3.0) * fade_edge;
    let inten = obj.emissive_color.w;
    var col = vec3<f32>(1.0, 0.99, 1.0) * core * (7.5 * inten)
        + mix(obj.emissive_color.rgb, vec3<f32>(0.62, 0.88, 1.0), 0.35) * inner * (2.6 * inten)
        + obj.emissive_color.rgb * outer * (0.95 * inten);
    let alpha = clamp((core + inner * 0.62 + outer * 0.24) * obj.base_color.a, 0.0, 1.0);

    let dist = length(in.world_pos - frame.camera_pos.xyz);
    col *= clamp(exp(-pow(dist * frame.params.z * 0.32, 2.0)), 0.55, 1.0);
    return vec4<f32>(col, alpha);
}
