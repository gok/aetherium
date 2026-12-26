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
    model: mat4x4<f32>,      // [0]=(width,height,spin,0), [1]=(jet_axis.xyz,jet_stretch), [3]=(world_pos.xyz,1)
    base_color: vec4<f32>,   // rgb=tint, a=alpha_envelope
    emissive_color: vec4<f32>, // rgb=glow, w=glow_intensity
    params: vec4<f32>,       // x=age, y=seed, z=density_scale, w=flags (5.0)
};

struct DepthParams {
    texel_aspect_tan: vec4<f32>,
    near_far_dir: vec4<f32>, // x=near, y=far
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(1) @binding(0) var<storage, read> objs: array<ObjectUniform>;
@group(1) @binding(1) var<storage, read> inst_ids: array<u32>;
@group(2) @binding(0) var t_scene_depth: texture_depth_2d;
@group(2) @binding(1) var<uniform> depth_params: DepthParams;

const PI: f32 = 3.14159265;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) local_xy: vec2<f32>,
    @location(2) right: vec3<f32>,
    @location(3) up: vec3<f32>,
    @location(4) to_cam: vec3<f32>,
    @location(5) puff_radius: f32,
    @location(6) @interpolate(flat) obj_idx: u32,
};

@vertex
fn vs_main(in: VsIn, @builtin(instance_index) inst: u32) -> VsOut {
    let obj_idx = inst_ids[inst];
    let obj = objs[obj_idx];
    let size_x = obj.model[0].x;
    let size_y = obj.model[0].y;
    let jet_axis = obj.model[1].xyz;
    let jet_stretch = clamp(obj.model[1].w, 0.0, 1.0);
    let center = obj.model[3].xyz;

    let to_cam = normalize(frame.camera_pos.xyz - center);
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(to_cam.y) > 0.985);
    let cam_right = normalize(cross(up_ref, to_cam));
    let cam_up = normalize(cross(to_cam, cam_right));

    var right = cam_right;
    var up = cam_up;
    if (jet_stretch > 0.01 && dot(jet_axis, jet_axis) > 0.0001) {
        let j_dir = normalize(jet_axis);
        let proj = j_dir - to_cam * dot(j_dir, to_cam);
        let plen = length(proj);
        if (plen > 0.08) {
            let j_up = proj / plen;
            let j_right = normalize(cross(j_up, to_cam));
            let r_mix = mix(cam_right, j_right, jet_stretch);
            right = select(j_right, normalize(r_mix), dot(r_mix, r_mix) > 0.01);
            up = normalize(cross(to_cam, right));
        }
    }

    let wp = center + right * (in.pos.x * size_x) + up * (in.pos.y * size_y);

    var out: VsOut;
    out.clip_pos = frame.view_proj * vec4<f32>(wp, 1.0);
    out.world_pos = wp;
    out.local_xy = in.pos.xy * 2.0;
    out.right = right;
    out.up = up;
    out.to_cam = to_cam;
    out.puff_radius = 0.5 * min(size_x, size_y);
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

fn fbm2(p_in: vec2<f32>) -> f32 {
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    return 0.62 * noise2(p_in) + 0.38 * noise2(rot * p_in * 2.08 + vec2<f32>(13.1, 7.7));
}

fn fbm3(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var sum = 0.0;
    var amp = 0.52;
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    for (var i: i32 = 0; i < 3; i = i + 1) {
        sum += amp * noise2(p);
        p = rot * p * 2.07 + vec2<f32>(13.1, 7.7);
        amp *= 0.49;
    }
    return sum;
}

fn linearize_z(z_ndc: f32, near_z: f32, far_z: f32) -> f32 {
    return (near_z * far_z) / max(far_z - z_ndc * (far_z - near_z), 0.0001);
}

fn hg_phase(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = max(1.0 + g2 - 2.0 * g * cos_theta, 0.05);
    return (1.0 - g2) / (4.0 * PI * pow(denom, 1.5));
}

fn compute_steam_shadow(world_pos: vec3<f32>) -> f32 {
    let lp = frame.light_view_proj * vec4<f32>(world_pos + vec3<f32>(0.0, 0.15, 0.0), 1.0);
    let ndc = lp.xyz / max(lp.w, 0.0001);
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 1.0 - (ndc.y * 0.5 + 0.5));
    if (uv.x < 0.002 || uv.x > 0.998 || uv.y < 0.002 || uv.y > 0.998 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let texel = 2.0 / 1536.0;
    let bias = 0.0014;
    var s = textureSampleCompareLevel(t_shadow, s_shadow, uv + vec2<f32>( texel,  texel), ndc.z - bias);
    s += textureSampleCompareLevel(t_shadow, s_shadow, uv + vec2<f32>(-texel, -texel), ndc.z - bias);
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    return mix(1.0, s * 0.5, smoothstep(0.0, 0.08, edge));
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let r2 = dot(in.local_xy, in.local_xy);
    if (r2 >= 0.99) {
        discard;
    }

    // Early depth-buffered & near-camera discard BEFORE noise, shadows, or 20 point lights!
    // Maps half-res steam clip_pos to full-res t_scene_depth pixels (depth_stencil is None on steam_pipeline).
    let dims = vec2<i32>(textureDimensions(t_scene_depth));
    let px = vec2<i32>(clamp(floor(in.clip_pos.xy * 2.0), vec2<f32>(0.0), vec2<f32>(dims - vec2<i32>(1))));
    let scene_d = textureLoad(t_scene_depth, px, 0);
    let near_z = depth_params.near_far_dir.x;
    let far_z = depth_params.near_far_dir.y;
    let z_steam = linearize_z(in.clip_pos.z, near_z, far_z);
    let depth_diff = select(linearize_z(scene_d, near_z, far_z) - z_steam, 25.0, scene_d >= 0.9999);
    let soft_fade = smoothstep(0.0, max(in.puff_radius * 0.90, 0.45), depth_diff);
    let cam_dist = length(in.world_pos - frame.camera_pos.xyz);
    let near_fade = smoothstep(0.35, 1.35, cam_dist);
    if (depth_diff <= 0.0 || soft_fade * near_fade < 0.004) {
        discard;
    }

    let obj = objs[in.obj_idx];
    let t = frame.params.x;
    let dawn = frame.params.y;
    let spin = obj.model[0].z;
    let age = clamp(obj.params.x, 0.0, 1.0);
    let seed = obj.params.y;
    let density_scale = obj.params.z;

    // Rotate 2D coordinates by spin for noise sampling ONLY (keeps world lighting normals locked!)
    let cs = cos(spin);
    let sn = sin(spin);
    let np = vec2<f32>(
        in.local_xy.x * cs - in.local_xy.y * sn,
        in.local_xy.x * sn + in.local_xy.y * cs,
    );

    // Streamlined double-domain-warped animated curl-turbulent vapor (11 fast ALU taps total)
    let flow = vec2<f32>(0.0, -t * (0.42 + 0.35 * (1.0 - age)));
    let seed_off = vec2<f32>(seed * 17.3, seed * 31.7);
    let q = vec2<f32>(
        fbm2(np * 1.45 + seed_off + flow * 0.70),
        fbm2(np * 1.45 + seed_off + vec2<f32>(5.2, 1.3) + flow * 0.85),
    );
    let warped = np * 1.65 + (q - vec2<f32>(0.5)) * mix(0.82, 1.45, age) + flow;
    let wp_n = warped + seed_off;
    let n_base = fbm3(wp_n);
    let n_detail = noise2(warped * 2.45 - flow * 0.60 + vec2<f32>(11.7, 3.1));

    let r = sqrt(r2);
    let edge_turb = (n_base - 0.5) * 0.62 + (n_detail - 0.5) * 0.30;
    let r_warped = max(r - edge_turb * mix(0.38, 0.72, age), 0.0);
    let sphere_env = pow(clamp(1.0 - r_warped * r_warped, 0.0, 1.0), 1.65);
    let border_kill = 1.0 - smoothstep(0.62, 0.99, r);
    let erode_lo = mix(0.12, 0.48, age);
    let raw_d = sphere_env * (0.30 + 1.05 * n_base + 0.38 * (n_detail - 0.5));
    let density = smoothstep(erode_lo, erode_lo + 0.66, raw_d) * border_kill;
    if (density < 0.004) {
        discard;
    }

    // Reconstruct 3D volumetric normal via forward differences (3 cheap ALU taps)
    let eps = 0.095;
    let nc = noise2(wp_n);
    let gx = (noise2(wp_n + vec2<f32>(eps, 0.0)) - nc) * 1.35;
    let gy = (noise2(wp_n + vec2<f32>(0.0, eps)) - nc) * 1.35;
    let g_bill = vec2<f32>(gx * cs + gy * sn, -gx * sn + gy * cs);
    // Low per-puff sphere bias + strong turbulent curl gradient fuses overlapping puffs into one cloud
    let n_local = normalize(vec3<f32>(
        in.local_xy.x * 0.18 - g_bill.x * 2.15,
        in.local_xy.y * 0.18 - g_bill.y * 2.15,
        sqrt(max(1.0 - r2, 0.16)) * 0.95,
    ));
    let n_world = normalize(in.right * n_local.x + in.up * n_local.y + in.to_cam * n_local.z + vec3<f32>(0.0, 0.38, 0.0));

    // Physically based cloud / vapor scattering (Beer-Lambert + powder + dual-lobe Henyey-Greenstein Mie)
    let l = normalize(frame.sun_dir.xyz);
    let view_dir = -in.to_cam;
    let od = density * density_scale * 2.2;
    let cos_theta = dot(view_dir, l);
    let phase = mix(hg_phase(cos_theta, -0.22), hg_phase(cos_theta, 0.62), 0.70);
    let sun_wrap = clamp(dot(n_world, l) * 0.5 + 0.5, 0.0, 1.0);
    let beer = exp(-od * (1.15 - sun_wrap * 0.72));
    let powder = 1.0 - exp(-od * 2.2);
    let shadow = mix(0.30, 1.0, compute_steam_shadow(in.world_pos));

    let sun_rad = frame.sun_color.rgb * frame.sun_color.w;
    let direct_sun = sun_rad * (0.28 + 0.92 * beer * (0.55 + 0.45 * powder)) * (0.35 + phase * 1.35) * shadow;

    // Hemisphere sky/ground ambient + thin-edge twilight glow
    let up_f = clamp(n_world.y * 0.5 + 0.5, 0.0, 1.0);
    let amb = mix(frame.ground_color.rgb * 0.72, frame.sky_color.rgb * 1.08, up_f) * (0.62 + 0.38 * exp(-od * 0.38));
    let rim_glow = (1.0 - smoothstep(0.15, 0.85, density)) * pow(clamp(cos_theta * 0.5 + 0.5, 0.0, 1.0), 3.0);
    let twilight_rim = mix(vec3<f32>(0.95, 0.58, 0.34), vec3<f32>(1.05, 0.84, 0.56), dawn) * rim_glow * 0.24;

    var lit = (amb + direct_sun * 0.52 + twilight_rim) * obj.base_color.rgb;

    // 20 dynamic point lights with soft volumetric wrap
    for (var i: i32 = 0; i < 20; i = i + 1) {
        let lpos = frame.pl_pos_range[i].xyz;
        let lrange = frame.pl_pos_range[i].w;
        let lint = frame.pl_col_int[i].w;
        if (lint <= 0.001 || lrange <= 0.01) {
            continue;
        }
        let to_l = lpos - in.world_pos;
        let d2 = dot(to_l, to_l);
        if (d2 < lrange * lrange) {
            let d = sqrt(d2);
            let ld = to_l / max(d, 0.001);
            let norm_d = clamp(1.0 - d / lrange, 0.0, 1.0);
            let atten = (norm_d * norm_d) / (1.0 + 0.08 * d * d) * lint * 1.35;
            let wrap = 0.55 + 0.45 * max(dot(n_world, ld), 0.0);
            lit += frame.pl_col_int[i].rgb * obj.base_color.rgb * wrap * atten * (0.55 + 0.45 * exp(-od * 0.45));
        }
    }

    // Optional furnace/grate under-glow
    lit += obj.emissive_color.rgb * obj.emissive_color.w * density;

    // Keep peak HDR radiance balanced so bloom stays delicate, never blown-out neon
    lit = min(lit, vec3<f32>(1.55));

    // Match height-aware atmospheric mist from world.wgsl
    let view_sun = max(dot(view_dir, l), 0.0);
    let scatter_amt = pow(view_sun, 4.0) * 0.62;
    let mist_col = mix(frame.fog_color.rgb * 1.15, vec3<f32>(0.92, 0.56, 0.28), scatter_amt * (1.0 - dawn * 0.2));
    let height_fog = exp(-max(in.world_pos.y - 1.5, 0.0) * 0.11);
    let fog_f = clamp(1.0 - exp(-pow(cam_dist * frame.params.z * (0.76 + 0.36 * height_fog), 2.0)), 0.0, 0.90);
    let hdr_out = mix(lit * frame.params.w, mist_col, fog_f);

    let out_alpha = clamp((1.0 - exp(-od * 0.92)) * obj.base_color.a * soft_fade * near_fade, 0.0, 0.85);
    if (out_alpha < 0.003) {
        discard;
    }
    return vec4<f32>(hdr_out, out_alpha);
}
