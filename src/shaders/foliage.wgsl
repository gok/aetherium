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
    params: vec4<f32>, // x=metallic, y=roughness, z=uv_scale, w=flags (10=alpha-tested foliage)
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(1) @binding(0) var<storage, read> objs: array<ObjectUniform>;
@group(1) @binding(1) var<storage, read> inst_ids: array<u32>;
@group(2) @binding(0) var t_diffuse: texture_2d<f32>;
@group(2) @binding(1) var s_diffuse: sampler;
@group(2) @binding(2) var t_normal: texture_2d<f32>;

const PI: f32 = 3.14159265;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) obj_idx: u32,
    @location(4) canopy_info: vec2<f32>, // x = conical-shell depth [0..1], y = local height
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
    let origin = obj.model[3].xyz;
    let sc = length(obj.model[0].xyz);
    let gust = tree_wind_gust(origin, t);

    // Tier 1+2 tree/bough sway + Tier 3 lively frond-tip ripple matching 3D hair needles
    let tip_w = 1.0 - in.uv.y;
    let phase = origin.x * 0.43 + origin.z * 0.37 + in.pos.y * 0.9 + in.pos.x * 1.3 + in.pos.z * 1.1;
    let ripple = vec3<f32>(
        sin(t * 3.1 + phase),
        cos(t * 3.7 + phase * 1.2) * 0.55,
        cos(t * 2.7 + phase * 0.9),
    ) * (tip_w * (0.068 + 0.042 * gust) * sc);

    let wp_xyz = (obj.model * vec4<f32>(in.pos, 1.0)).xyz + tree_wind_world(in.pos, origin, sc, t) + ripple;
    let nmat = mat3x3<f32>(
        obj.model[0].xyz,
        obj.model[1].xyz,
        obj.model[2].xyz,
    );

    var out: VsOut;
    out.clip_pos = frame.view_proj * vec4<f32>(wp_xyz, 1.0);
    out.world_pos = wp_xyz;
    out.normal = normalize(nmat * in.normal);
    let r_env = max(2.65 * (1.0 - clamp((in.pos.y - 1.1) / 6.3, 0.0, 1.0)) + 0.22, 0.22);
    let shell_t = clamp(length(in.pos.xz) / r_env, 0.0, 1.0);
    out.uv = in.uv;
    out.obj_idx = obj_idx;
    out.canopy_info = vec2<f32>(shell_t, in.pos.y);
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

fn d_ggx(ndoth: f32, alpha: f32) -> f32 {
    let a2 = alpha * alpha;
    let d = ndoth * ndoth * (a2 - 1.0) + 1.0;
    return a2 / max(PI * d * d, 0.0001);
}

fn g_schlick(ndotv: f32, k: f32) -> f32 {
    return ndotv / max(ndotv * (1.0 - k) + k, 0.0001);
}

fn g_smith(ndotv: f32, ndotl: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) * 0.125;
    return g_schlick(ndotv, k) * g_schlick(ndotl, k);
}

fn f_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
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

fn apply_tangent_normal(n: vec3<f32>, dp1: vec3<f32>, dp2: vec3<f32>, duv1: vec2<f32>, duv2: vec2<f32>, map_n: vec3<f32>, strength: f32) -> vec3<f32> {
    let dp2perp = cross(dp2, n);
    let dp1perp = cross(n, dp1);
    let t = dp2perp * duv1.x + dp1perp * duv2.x;
    let b = dp2perp * duv1.y + dp1perp * duv2.y;
    let invmax = inverseSqrt(max(max(dot(t, t), dot(b, b)), 0.00001));
    let tbn = mat3x3<f32>(t * invmax, b * invmax, n);
    let scaled = normalize(vec3<f32>(map_n.x * strength, map_n.y * strength, map_n.z));
    return normalize(tbn * scaled);
}

fn yule_bulb_color(idx: f32) -> vec3<f32> {
    let m = i32(idx) % 5;
    if (m == 0) { return vec3<f32>(1.00, 0.04, 0.02); } // Ruby
    if (m == 1) { return vec3<f32>(0.02, 0.96, 0.10); } // Emerald
    if (m == 2) { return vec3<f32>(1.00, 0.52, 0.02); } // Golden Amber
    if (m == 3) { return vec3<f32>(0.04, 0.28, 1.00); } // Sapphire
    return vec3<f32>(0.96, 0.04, 0.68);                 // Berry Magenta
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let dpx = dpdx(in.world_pos);
    let dpy = dpdy(in.world_pos);
    let duv_x = dpdx(in.uv);
    let duv_y = dpdy(in.uv);
    // Keep macro-canopy normal unflipped on backfaces so foliage shades as a lush 3D volume
    let n_geom = normalize(in.normal);

    let tex = textureSampleGrad(t_diffuse, s_diffuse, in.uv, duv_x, duv_y);
    if (tex.a < 0.42) {
        discard;
    }

    let ns_uv = textureSampleGrad(t_normal, s_diffuse, in.uv, duv_x, duv_y);
    let n = apply_tangent_normal(n_geom, dpx, dpy, duv_x, duv_y, ns_uv.xyz * 2.0 - 1.0, 0.92);
    let cavity = clamp(ns_uv.a, 0.0, 1.0);

    let obj = objs[in.obj_idx];
    let to_cam = frame.camera_pos.xyz - in.world_pos;
    let dist = length(to_cam);
    let v = to_cam / max(dist, 0.0001);
    let l = normalize(frame.sun_dir.xyz);

    // Separate woody twigs from spruce needles so base_color tints needles only
    let is_bark = smoothstep(0.05, 0.25, tex.r - tex.g * 0.72);
    var albedo = mix(tex.rgb * obj.base_color.rgb, tex.rgb, is_bark);
    var roughness = clamp(mix(obj.params.y, 0.90, is_bark), 0.14, 1.0);

    let shell_t = in.canopy_info.x;
    let local_y = in.canopy_info.y;

    // Volumetric conical-shell canopy depth AO (deep dark interior near trunk, sunlit tips)
    let branch_ao = mix(0.32, 1.08, shell_t * 0.72 + (1.0 - smoothstep(0.15, 0.96, in.uv.y)) * 0.28);

    // High-contrast top-only powdery snow pillows (undersides stay deep dark evergreen)
    let macro_w = noise2(in.world_pos.xz * 0.65 + vec2<f32>(in.world_pos.y * 0.45));
    let heat_melt = smoothstep(5.5, 10.0, length(in.world_pos.xz - vec2<f32>(-35.5, 4.0)));
    let clump = 0.45 + 0.55 * sin(in.world_pos.x * 2.1 + in.world_pos.z * 1.9);
    let snow_mask = smoothstep(0.42, 0.80, n_geom.y)
        * smoothstep(0.68, 0.12, in.uv.y)
        * smoothstep(0.32, 0.85, shell_t)
        * (1.0 - is_bark)
        * heat_melt
        * clump;
    let snow_col = mix(vec3<f32>(0.78, 0.85, 0.95), vec3<f32>(0.94, 0.97, 1.0), macro_w);
    albedo = mix(albedo, snow_col, snow_mask * 0.86);
    roughness = mix(roughness, 0.70, snow_mask * 0.85);
    if (dist < 16.0 && snow_mask > 0.30) {
        let sp_n = noise2(in.world_pos.xz * 26.0 + vec2<f32>(v.x * 4.0, in.world_pos.y * 8.0));
        let sp = smoothstep(0.95, 0.996, sp_n) * (1.0 - smoothstep(8.0, 16.0, dist));
        albedo += vec3<f32>(0.20, 0.22, 0.26) * sp;
    }

    let shadow = compute_shadow(in.world_pos, n_geom, in.clip_pos.xy);

    let ndotv = max(dot(n, v), 0.001);
    let ndotl = max(dot(n, l), 0.0);
    let h = normalize(l + v);
    let ndoth = max(dot(n, h), 0.0);
    let vdoth = max(dot(v, h), 0.0);

    let f0 = vec3<f32>(0.04);
    let alpha_r = roughness * roughness;
    let d_sun = d_ggx(ndoth, alpha_r);
    let g_sun = g_smith(ndotv, ndotl, roughness);
    let f_sun = f_schlick(vdoth, f0);
    let k_d = vec3<f32>(1.0) - f_sun;
    let spec_sun = (d_sun * g_sun * f_sun) / max(4.0 * ndotv * ndotl, 0.001);
    let sun_rad = frame.sun_color.rgb * frame.sun_color.w;
    // Wrap diffuse slightly for soft volumetric needle scatter
    let wrap_ndl = max((dot(n, l) + 0.22) / 1.22, 0.0);
    var lit = (k_d * albedo / PI * wrap_ndl + spec_sun * ndotl) * sun_rad * shadow;

    // Hemisphere diffuse ambient + needle cavity & inner-branch AO
    let hemi_t = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let cavity_ao = mix(0.54, 1.06, cavity);
    let ao = mix(0.62, 1.0, hemi_t) * cavity_ao * branch_ao;
    lit += mix(frame.ground_color.rgb * 0.88, frame.sky_color.rgb, hemi_t) * albedo * ao;

    // Backlit needle subsurface translucency (SSS) + subtle waxy needle rim/hair sheen
    let sss = pow(max(dot(-v, l), 0.0), 2.8) * (0.35 + 0.65 * shadow) * (1.0 - is_bark) * (1.0 - snow_mask * 0.65);
    lit += albedo * frame.sun_color.rgb * sss * 0.72 * branch_ao;
    let rim_sheen = pow(clamp(1.0 - ndotv, 0.0, 1.0), 2.5) * (1.0 - is_bark) * 0.18;
    lit += (frame.sky_color.rgb + frame.sun_color.rgb * shadow) * rim_sheen * branch_ao;

    // Subtle Yule fairy-light micro-GI matching needle_hair.wgsl
    if (shell_t > 0.52) {
        let band_w = pow(0.5 + 0.5 * cos((local_y - 1.05) * 9.8), 6.0);
        let az = atan2(n_geom.z, n_geom.x);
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
        lit += gi_col * albedo * (0.65 * band_w * smoothstep(0.52, 0.92, shell_t) * gi_tw);
    }

    // 20 dynamic point lights (so Christmas lights, street lamps & beacons softly illuminate needles)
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
            let pndotl = max((dot(n, ld) + 0.25) / 1.25, 0.0);
            if (pndotl > 0.0) {
                let norm_d = clamp(1.0 - d / lrange, 0.0, 1.0);
                let atten = (norm_d * norm_d) / (1.0 + 0.065 * d * d) * lint * 2.4;
                if (atten * pndotl >= 0.018) {
                    let ph = normalize(ld + v);
                    let pf = f_schlick(max(dot(v, ph), 0.0), f0);
                    let pd = d_ggx(max(dot(n, ph), 0.0), max(alpha_r, 0.06));
                    let pg = g_smith(ndotv, max(dot(n, ld), 0.001), roughness);
                    let pspec = (pd * pg * pf) / max(4.0 * ndotv * max(dot(n, ld), 0.001), 0.001);
                    lit += ((vec3<f32>(1.0) - pf) * albedo / PI + pspec * 0.45) * frame.pl_col_int[i].rgb * pndotl * atten;
                } else {
                    lit += (albedo / PI) * frame.pl_col_int[i].rgb * pndotl * atten;
                }
            }
        }
    }

    // Height-aware atmospheric mist with golden sun in-scattering (matches world.wgsl)
    let view_sun = max(dot(-v, l), 0.0);
    let scatter_amt = pow(view_sun, 4.0) * 0.62;
    let mist_col = mix(frame.fog_color.rgb * 1.15, vec3<f32>(0.92, 0.56, 0.28), scatter_amt * (1.0 - frame.params.y * 0.2));
    let height_fog = exp(-max(in.world_pos.y - 1.5, 0.0) * 0.11);
    let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * (0.76 + 0.36 * height_fog), 2.0)), 0.0, 0.90);
    let hdr_out = mix(lit * frame.params.w, mist_col, fog_f);

    return vec4<f32>(hdr_out, 1.0);
}
