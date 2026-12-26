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
    params: vec4<f32>, // x=metallic, y=roughness, z=uv_scale, w=flags (11=3D needle hair)
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(1) @binding(0) var<storage, read> objs: array<ObjectUniform>;
@group(1) @binding(1) var<storage, read> inst_ids: array<u32>;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>, // normalized hair strand tangent T (root -> tip)
    @location(2) uv: vec2<f32>,     // x = strand_t (0 root, 1 tip), y = per-strand hash seed [0,1]
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) tangent: vec3<f32>,
    @location(2) macro_n: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) obj_idx: u32,
    @location(5) canopy_info: vec2<f32>, // x = conical-shell depth [0..1], y = local height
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
    let obj_idx = inst_ids[inst];
    let obj = objs[obj_idx];
    let t = frame.params.x;
    let strand_t = clamp(in.uv.x, 0.0, 1.0);
    let seed = in.uv.y;
    let origin = obj.model[3].xyz;
    let sc = length(obj.model[0].xyz);
    let gust = tree_wind_gust(origin, t);

    let base_wp = (obj.model * vec4<f32>(in.pos, 1.0)).xyz + tree_wind_world(in.pos, origin, sc, t);
    let nmat = mat3x3<f32>(
        obj.model[0].xyz,
        obj.model[1].xyz,
        obj.model[2].xyz,
    );
    let t_world = normalize(nmat * in.normal);

    // Tier 3 individual hair-strand bending (cantilever flex = strand_t^2, strictly perpendicular to t_world)
    let flex = strand_t * strand_t;
    let micro_ph = seed * 37.7 + in.pos.x * 2.1 + in.pos.z * 1.9 + origin.x * 0.3;
    let wind_push = vec3<f32>(0.9255, -0.10, 0.3786) * (0.055 * gust * flex);
    let flutter = vec3<f32>(
        sin(t * 3.8 + micro_ph),
        cos(t * 4.7 + micro_ph * 1.15) * 0.55,
        cos(t * 5.2 + micro_ph * 1.3),
    ) * ((0.052 + 0.036 * gust) * flex);
    let raw_bend = wind_push + flutter;
    let bend_perp = raw_bend - t_world * dot(raw_bend, t_world);

    let wp = vec4<f32>(base_wp + bend_perp * sc, 1.0);
    let n_local_macro = normalize(vec3<f32>(in.pos.x, max(in.pos.y - 1.0, 0.0) * 0.25 + 0.55, in.pos.z));

    var out: VsOut;
    out.clip_pos = frame.view_proj * wp;
    out.world_pos = wp.xyz;
    out.tangent = normalize(t_world + bend_perp * 1.6);
    out.macro_n = normalize(nmat * n_local_macro);
    let r_env = max(2.65 * (1.0 - clamp((in.pos.y - 1.1) / 6.3, 0.0, 1.0)) + 0.22, 0.22);
    let shell_t = clamp(length(in.pos.xz) / r_env, 0.0, 1.0);
    out.uv = in.uv;
    out.obj_idx = obj_idx;
    out.canopy_info = vec2<f32>(shell_t, in.pos.y);
    return out;
}

fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

fn compute_shadow(world_pos: vec3<f32>, normal: vec3<f32>, frag_xy: vec2<f32>) -> f32 {
    let lp = frame.light_view_proj * vec4<f32>(world_pos + normal * 0.11, 1.0);
    let ndc = lp.xyz / max(lp.w, 0.0001);
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 1.0 - (ndc.y * 0.5 + 0.5));
    if (uv.x < 0.001 || uv.x > 0.999 || uv.y < 0.001 || uv.y > 0.999 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let poisson = array<vec2<f32>, 4>(
        vec2<f32>(-0.37, -0.52),
        vec2<f32>( 0.62, -0.34),
        vec2<f32>(-0.56,  0.48),
        vec2<f32>( 0.34,  0.64),
    );
    let ang = ign(frag_xy) * 6.2831853;
    let rot = mat2x2<f32>(cos(ang), -sin(ang), sin(ang), cos(ang));
    let spread = (1.0 / 1536.0) * 2.15;
    let bias = 0.0011;
    var sum = 0.0;
    for (var i: i32 = 0; i < 4; i = i + 1) {
        let off = (rot * poisson[i]) * spread;
        sum = sum + textureSampleCompareLevel(t_shadow, s_shadow, uv + off, ndc.z - bias);
    }
    let raw = sum * 0.25;
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let fade = smoothstep(0.0, 0.07, edge);
    return mix(1.0, raw, fade);
}

fn yule_bulb_color(idx: f32) -> vec3<f32> {
    let m = i32(idx) % 5;
    if (m == 0) { return vec3<f32>(1.00, 0.04, 0.02); } // Ruby
    if (m == 1) { return vec3<f32>(0.02, 0.96, 0.10); } // Emerald
    if (m == 2) { return vec3<f32>(1.00, 0.52, 0.02); } // Golden Amber
    if (m == 3) { return vec3<f32>(0.04, 0.28, 1.00); } // Sapphire
    return vec3<f32>(0.96, 0.04, 0.68);                 // Berry Magenta
}

// ZERO discard and ZERO texture fetches -> full Apple M1 hardware Early-Z/HSR!
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let d_t_dir = normalize(in.tangent);
    let t_dir = d_t_dir;
    let n_macro = normalize(in.macro_n);
    let strand_t = clamp(in.uv.x, 0.0, 1.0);
    let seed = in.uv.y;
    let shell_t = in.canopy_info.x;
    let local_y = in.canopy_info.y;

    let obj = objs[in.obj_idx];
    let to_cam = frame.camera_pos.xyz - in.world_pos;
    let dist = length(to_cam);
    let v = to_cam / max(dist, 0.0001);
    let l = normalize(frame.sun_dir.xyz);
    let h = normalize(l + v);

    // 4-tone botanical conifer stratification:
    // midnight pine interior -> mature Sitka spruce -> silvery-blue outer tips + ~4% dried russet inner needles
    let root_col = mix(vec3<f32>(0.008, 0.044, 0.022), vec3<f32>(0.026, 0.145, 0.055), smoothstep(0.15, 0.85, shell_t));
    let tip_col = mix(vec3<f32>(0.072, 0.295, 0.125), vec3<f32>(0.115, 0.365, 0.168), smoothstep(0.55, 0.98, seed));
    var albedo = mix(root_col, tip_col, strand_t) * obj.base_color.rgb;
    let is_russet = step(0.955, seed) * (1.0 - smoothstep(0.35, 0.72, shell_t));
    albedo = mix(albedo, vec3<f32>(0.26, 0.13, 0.045), is_russet * 0.88);

    // High-contrast top-only powdery snow pillows (undersides stay deep dark evergreen)
    let heat_melt = smoothstep(5.5, 10.0, length(in.world_pos.xz - vec2<f32>(-35.5, 4.0)));
    let clump = 0.45 + 0.55 * sin(in.world_pos.x * 2.1 + in.world_pos.z * 1.9);
    let up_need = smoothstep(-0.08, 0.55, t_dir.y);
    let top_snow = smoothstep(0.36, 0.78, n_macro.y)
        * up_need
        * smoothstep(0.28, 0.88, strand_t)
        * smoothstep(0.32, 0.85, shell_t)
        * heat_melt
        * clump;
    albedo = mix(albedo, vec3<f32>(0.88, 0.93, 1.00), top_snow * 0.86);

    let shadow = compute_shadow(in.world_pos, n_macro, in.clip_pos.xy);
    let sun_rad = frame.sun_color.rgb * frame.sun_color.w;

    // Volumetric conical-shell canopy AO (fixes dark treetops!)
    let canopy_ao = mix(0.28, 1.12, shell_t * 0.78 + clamp(local_y / 7.2, 0.0, 1.0) * 0.22)
        * mix(0.68, 1.06, clamp(t_dir.y * 0.5 + 0.5, 0.0, 1.0));

    // Kajiya-Kay cylindrical diffuse blended with macro canopy wrap
    let td_l = dot(t_dir, l);
    let sin_tl = sqrt(max(1.0 - td_l * td_l, 0.0));
    let macro_wrap = max((dot(n_macro, l) + 0.28) / 1.28, 0.0);
    let diff_term = mix(sin_tl, macro_wrap, 0.38);

    // Marschner dual-lobe anisotropic specular:
    // Primary waxy cuticle glint (R)
    let t_r = normalize(t_dir - n_macro * 0.06);
    let th_r = dot(t_r, h);
    let sin_thr = sqrt(max(1.0 - th_r * th_r, 0.0));
    let spec_r = pow(sin_thr, 52.0) * 0.32 * (0.35 + 0.65 * strand_t);

    // Secondary colored emerald sheen (TRT)
    let t_trt = normalize(t_dir + n_macro * 0.12);
    let th_trt = dot(t_trt, h);
    let sin_thtrt = sqrt(max(1.0 - th_trt * th_trt, 0.0));
    let spec_trt = pow(sin_thtrt, 16.0) * albedo * 0.68;

    // Close-range crystalline hoarfrost sparkle
    var sparkle = 0.0;
    if (dist < 14.0 && top_snow > 0.22) {
        sparkle = smoothstep(0.92, 0.995, fract(sin(seed * 913.7 + dot(v, t_dir) * 9.0) * 43758.5453))
            * (1.0 - smoothstep(7.0, 14.0, dist))
            * top_snow * 0.65;
    }

    var lit = (albedo * diff_term * canopy_ao + (vec3<f32>(spec_r) + spec_trt + vec3<f32>(sparkle)) * max(macro_wrap, 0.14)) * sun_rad * shadow;

    // Marschner TT backlit sunset silhouette halo + cool twilight sky grazing rim
    let sil_w = smoothstep(0.55, 0.98, shell_t);
    let tt = pow(max(dot(-v, l), 0.0), 2.8) * (0.30 + 0.70 * shadow) * strand_t * (0.85 + 0.55 * sil_w) * (1.0 - top_snow * 0.72);
    lit += albedo * sun_rad * tt;
    lit += frame.sky_color.rgb * pow(clamp(1.0 - abs(dot(v, n_macro)), 0.0, 1.0), 2.8) * shell_t * 0.35;

    // Analytic multi-color Yule fairy-light micro-GI (synced twinkle or active island light show!)
    if (shell_t > 0.52) {
        let band_w = pow(0.5 + 0.5 * cos((local_y - 1.05) * 9.8), 6.0);
        let az = atan2(n_macro.z, n_macro.x);
        let cell = floor((az + 3.14159265) * 4.2 + floor(local_y * 1.8) * 3.0);
        let t = frame.params.x;
        var gi_tw = 0.72 + 0.28 * sin(t * 2.8 + cell * 1.17);
        var gi_col = yule_bulb_color(abs(cell));
        let gi_mode = obj.emissive_color.w;
        if (gi_mode > 0.5) {
            let pat = i32(round(gi_mode - 1.0));
            if (pat == 0) {
                let w = 0.5 + 0.5 * sin(in.world_pos.y * 0.9 - t * 2.6 + az);
                let c_a = mix(vec3<f32>(0.04, 0.96, 0.46), vec3<f32>(1.00, 0.74, 0.12), smoothstep(0.25, 0.75, w));
                gi_col = mix(c_a, vec3<f32>(0.06, 0.36, 1.00), smoothstep(0.55, 1.0, 0.5 + 0.5 * cos(in.world_pos.y * 0.75 - t * 2.1)));
                gi_tw = 0.78 + 0.58 * w;
            } else if (pat == 1) {
                let ch = pow(0.5 + 0.5 * sin(cell * 1.15 - t * 7.2), 4.0);
                gi_tw = 0.35 + 1.15 * ch;
            } else if (pat == 2) {
                let m3 = i32(abs(cell)) % 3;
                gi_col = select(
                    select(vec3<f32>(1.00, 0.62, 0.05), vec3<f32>(0.01, 0.96, 0.08), m3 == 1),
                    vec3<f32>(1.00, 0.02, 0.01),
                    m3 == 0,
                );
                gi_tw = 0.62 + 0.48 * sin(t * 2.2 + in.world_pos.y * 0.45);
            } else if (pat == 3) {
                let m3 = i32(abs(cell)) % 3;
                gi_col = select(
                    select(vec3<f32>(0.92, 0.96, 1.00), vec3<f32>(0.16, 0.88, 1.00), m3 == 1),
                    vec3<f32>(0.04, 0.30, 1.00),
                    m3 == 0,
                );
                let spk = pow(0.5 + 0.5 * sin(t * 5.6 + cell * 2.7), 5.0);
                gi_tw = 0.55 + 0.85 * spk;
            } else {
                let r_plaza = length(in.world_pos.xz);
                let beat = pow(0.5 + 0.5 * sin(t * 4.4 - r_plaza * 0.22), 3.0);
                gi_col = mix(gi_col, vec3<f32>(1.00, 0.78, 0.20), beat * 0.58);
                gi_tw = 0.42 + 1.05 * beat;
            }
        }
        lit += gi_col * albedo * (0.85 * band_w * smoothstep(0.52, 0.92, shell_t) * gi_tw)
            + gi_col * (0.24 * band_w * smoothstep(0.52, 0.92, shell_t) * gi_tw * strand_t);
    }

    // Hemisphere ambient with root-to-tip & conical-shell self-occlusion AO
    let hemi_t = clamp(n_macro.y * 0.5 + 0.5, 0.0, 1.0);
    let ao = mix(0.36, 1.08, strand_t) * mix(0.64, 1.0, hemi_t) * canopy_ao;
    lit += mix(frame.ground_color.rgb * 0.88, frame.sky_color.rgb, hemi_t) * albedo * ao;

    // 20 dynamic point lights (Kajiya-Kay cylindrical scatter + crisp cuticle glint on needles near bulbs!)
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
            let atten = (norm_d * norm_d) / (1.0 + 0.065 * d * d) * lint * 2.4;
            let t_ld = dot(t_dir, ld);
            let p_sin_tl = sqrt(max(1.0 - t_ld * t_ld, 0.0));
            let p_wrap = max((dot(n_macro, ld) + 0.30) / 1.30, 0.0);
            let p_diff = mix(p_sin_tl, p_wrap, 0.35);
            if (atten * p_diff >= 0.018) {
                let ph = normalize(ld + v);
                let p_th = dot(t_r, ph);
                let p_spec = pow(sqrt(max(1.0 - p_th * p_th, 0.0)), 44.0) * 0.24 * strand_t;
                lit += (albedo * p_diff + vec3<f32>(p_spec)) * frame.pl_col_int[i].rgb * atten;
            } else {
                lit += albedo * p_diff * frame.pl_col_int[i].rgb * atten;
            }
        }
    }

    // Height-aware atmospheric mist with golden sun in-scattering (matches world.wgsl & foliage.wgsl)
    let view_sun = max(dot(-v, l), 0.0);
    let scatter_amt = pow(view_sun, 4.0) * 0.62;
    let mist_col = mix(frame.fog_color.rgb * 1.15, vec3<f32>(0.92, 0.56, 0.28), scatter_amt * (1.0 - frame.params.y * 0.2));
    let height_fog = exp(-max(in.world_pos.y - 1.5, 0.0) * 0.11);
    let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * (0.76 + 0.36 * height_fog), 2.0)), 0.0, 0.90);
    let hdr_out = mix(lit * frame.params.w, mist_col, fog_f);

    return vec4<f32>(hdr_out, 1.0);
}
