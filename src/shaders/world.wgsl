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
    params: vec4<f32>, // x=metallic, y=roughness, z=uv_scale, w=flags (0=PBR, 1=unlit, 2=terrain, 3=triplanar)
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
    var out: VsOut;
    out.obj_idx = obj_idx;
    if (obj.params.w > 8.5) {
        let origin = obj.model[3].xyz;
        let sc = length(obj.model[0].xyz);
        let wp_xyz = (obj.model * vec4<f32>(in.pos, 1.0)).xyz + tree_wind_world(in.pos, origin, sc, frame.params.x);
        out.clip_pos = frame.view_proj * vec4<f32>(wp_xyz, 1.0);
        out.world_pos = wp_xyz;
        out.normal = in.normal; // baked per-bulb RGB color
        out.uv = in.uv;         // x = twinkle phase, y = filament core factor
        return out;
    }
    if (obj.params.w > 7.5) {
        // Camera-wrapped 3D falling snowfield: position = flake base offset, normal = (cx, cy, size)
        let box_sz = vec3<f32>(34.0, 16.0, 34.0);
        let t = frame.params.x;
        let seed = fract(sin(dot(in.pos.xz, vec2<f32>(12.9898, 78.233))) * 43758.5453);
        let snow_int = max(frame.sun_dir.w, 0.35);
        var rel = in.pos;
        rel.x += t * (0.72 * snow_int) + sin(t * 1.15 + seed * 25.1) * (0.55 * snow_int);
        rel.y -= t * (1.25 + seed * 0.85) * (0.65 + 0.42 * snow_int);
        rel.z += t * (0.34 * snow_int) + cos(t * 0.95 + seed * 19.7) * (0.55 * snow_int);
        let wrapped = fract((rel - frame.camera_pos.xyz) / box_sz + vec3<f32>(0.5)) - vec3<f32>(0.5);
        let center = frame.camera_pos.xyz + wrapped * box_sz;
        let to_cam_v = frame.camera_pos.xyz - center;
        let dist_c = length(to_cam_v);
        let dist_fade = smoothstep(0.85, 2.0, dist_c)
            * (1.0 - smoothstep(10.5, 16.5, dist_c))
            * smoothstep(0.15, 0.85, center.y);
        let sz = select(0.0, in.normal.z * (0.76 + 0.28 * snow_int), dist_fade > 0.005);
        let to_cam = to_cam_v / max(dist_c, 0.0001);
        let ref_up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(to_cam.y) > 0.98);
        let right = normalize(cross(ref_up, to_cam));
        let up = cross(to_cam, right);
        let wp_snow = center + (right * in.normal.x + up * in.normal.y) * sz;
        var snow_col = vec3<f32>(0.84, 0.91, 1.04) * frame.params.w;
        for (var i: i32 = 0; i < 20; i = i + 1) {
            let lpos = frame.pl_pos_range[i].xyz;
            let lrange = frame.pl_pos_range[i].w;
            let lint = frame.pl_col_int[i].w;
            if (lint <= 0.001 || lrange <= 0.01) {
                continue;
            }
            let dl = center - lpos;
            let d2 = dot(dl, dl);
            if (d2 < lrange * lrange) {
                let att = 1.0 / (1.0 + d2 / max(lrange * lrange * 0.35, 1.0));
                snow_col += frame.pl_col_int[i].rgb * (lint * att * 0.24);
            }
        }
        out.clip_pos = frame.view_proj * vec4<f32>(wp_snow, 1.0);
        out.world_pos = vec3<f32>(seed, dist_fade, 0.0);
        out.normal = snow_col;
        out.uv = in.uv;
        return out;
    }
    var wp = obj.model * vec4<f32>(in.pos, 1.0);
    if (obj.params.w < -0.5) {
        let origin = obj.model[3].xyz;
        let sc = length(obj.model[0].xyz);
        wp = vec4<f32>(wp.xyz + tree_wind_world(in.pos, origin, sc, frame.params.x), 1.0);
    }
    let nmat = mat3x3<f32>(
        obj.model[0].xyz,
        obj.model[1].xyz,
        obj.model[2].xyz,
    );
    out.clip_pos = frame.view_proj * wp;
    out.world_pos = wp.xyz;
    out.normal = normalize(nmat * in.normal);
    out.uv = in.uv * obj.params.z;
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

fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    return a + (b - a) * t;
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

fn sample_sky_env(dir: vec3<f32>, roughness: f32, dawn: f32) -> vec3<f32> {
    let d = normalize(dir);
    let h = clamp(d.y * 0.5 + 0.5, 0.0, 1.0);
    let top = mix(vec3<f32>(0.06, 0.14, 0.32), vec3<f32>(0.24, 0.46, 0.78), dawn);
    let hor = mix(vec3<f32>(0.92, 0.54, 0.28), vec3<f32>(1.18, 0.86, 0.50), dawn);
    let ground = vec3<f32>(0.11, 0.08, 0.055);
    var col = select(
        mix(ground, hor, smoothstep(0.0, 0.5, h)),
        mix(hor, top, smoothstep(0.5, 1.0, h)),
        h >= 0.5,
    );
    // Softened twilight cloud reflection bands & northern aurora glint on metals
    if (d.y > 0.04) {
        let cuv = d.xz / (abs(d.y) + 0.25) * 1.35 + vec2<f32>(frame.params.x * 0.01, 0.0);
        let c1 = noise2(cuv);
        let c2 = noise2(cuv * 2.1 + vec2<f32>(5.2, -3.1));
        let band = smoothstep(0.44, 0.82, c1 * 0.65 + c2 * 0.35) * smoothstep(0.04, 0.22, d.y);
        let cloud_tint = mix(vec3<f32>(0.18, 0.16, 0.28), vec3<f32>(1.18, 0.72, 0.40), smoothstep(0.0, 0.5, max(dot(d, normalize(frame.sun_dir.xyz)), 0.0)));
        col = mix(col, cloud_tint, band * mix(0.55, 0.18, roughness));
        if (d.z < 0.0 && d.y > 0.10 && dawn < 0.95) {
            let au = smoothstep(-0.1, 0.8, -d.z) * smoothstep(0.10, 0.36, d.y) * (1.0 - dawn);
            col += vec3<f32>(0.14, 0.68, 0.56) * au * 0.20 * (1.0 - roughness * 0.6);
        }
    } else if (d.y < 0.0) {
        // Warm amber harbor bounce light under arches, gears & copper pipes
        let bounce = clamp(-d.y, 0.0, 1.0);
        col += vec3<f32>(0.32, 0.19, 0.09) * (1.0 - bounce * 0.6) * mix(0.65, 0.32, roughness);
    }
    let sdir = normalize(frame.sun_dir.xyz);
    let sun_glow = max(dot(d, sdir), 0.0);
    let sharp = mix(48.0, 4.0, roughness);
    col += frame.sun_color.rgb * pow(sun_glow, sharp) * mix(1.18, 0.26, roughness);
    return col * mix(1.12, 0.42, roughness);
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

fn sample_triplanar(wp: vec3<f32>, wn: vec3<f32>, scale: f32, dpx: vec3<f32>, dpy: vec3<f32>) -> vec4<f32> {
    let w_raw = pow(abs(wn), vec3<f32>(4.0));
    let w = w_raw / max(w_raw.x + w_raw.y + w_raw.z, 0.0001);
    let sx = textureSampleGrad(t_diffuse, s_diffuse, wp.zy * scale, dpx.zy * scale, dpy.zy * scale);
    let sy = textureSampleGrad(t_diffuse, s_diffuse, wp.xz * scale, dpx.xz * scale, dpy.xz * scale);
    let sz = textureSampleGrad(t_diffuse, s_diffuse, wp.xy * scale, dpx.xy * scale, dpy.xy * scale);
    return sx * w.x + sy * w.y + sz * w.z;
}

fn sample_triplanar_normal(wp: vec3<f32>, wn: vec3<f32>, scale: f32, dpx: vec3<f32>, dpy: vec3<f32>) -> vec4<f32> {
    let w_raw = pow(abs(wn), vec3<f32>(4.0));
    let w = w_raw / max(w_raw.x + w_raw.y + w_raw.z, 0.0001);
    let sx = textureSampleGrad(t_normal, s_diffuse, wp.zy * scale, dpx.zy * scale, dpy.zy * scale);
    let sy = textureSampleGrad(t_normal, s_diffuse, wp.xz * scale, dpx.xz * scale, dpy.xz * scale);
    let sz = textureSampleGrad(t_normal, s_diffuse, wp.xy * scale, dpx.xy * scale, dpy.xy * scale);
    let tx = sx.xyz * 2.0 - 1.0;
    let ty = sy.xyz * 2.0 - 1.0;
    let tz = sz.xyz * 2.0 - 1.0;
    // Whiteout triplanar normal blend
    let nx = vec3<f32>(tx.z * sign(wn.x), tx.y + wn.y, tx.x + wn.z);
    let ny = vec3<f32>(ty.x + wn.x, ty.z * sign(wn.y), ty.y + wn.z);
    let nz = vec3<f32>(tz.x + wn.x, tz.y + wn.y, tz.z * sign(wn.z));
    let cavity = sx.a * w.x + sy.a * w.y + sz.a * w.z;
    return vec4<f32>(normalize(nx * w.x + ny * w.y + nz * w.z), cavity);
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

fn shaft_gear_mask(p: vec2<f32>, outer_r: f32, teeth: f32, rot: f32, hole_r: f32) -> f32 {
    let r = length(p);
    let ang = atan2(p.y, p.x) + rot;
    let tooth = smoothstep(-0.12, 0.12, sin(ang * teeth)) * (outer_r * 0.13);
    let rim = outer_r + tooth;
    if (r > rim || r < hole_r) {
        return 0.0;
    }
    let spoke_w = abs(sin(ang * 2.5));
    let in_spokes = step(spoke_w, 0.24);
    let in_rim = step(outer_r * 0.72, r);
    let in_hub = step(r, outer_r * 0.30);
    return max(max(in_rim, in_hub), in_spokes);
}

fn yule_jewel_color(idx: f32) -> vec3<f32> {
    let m = i32(round(abs(idx))) % 5;
    if (m == 0) { return vec3<f32>(1.00, 0.02, 0.01); } // Ruby
    if (m == 1) { return vec3<f32>(0.01, 0.96, 0.08); } // Emerald
    if (m == 2) { return vec3<f32>(1.00, 0.50, 0.01); } // Golden Amber
    if (m == 3) { return vec3<f32>(0.02, 0.24, 1.00); } // Sapphire
    return vec3<f32>(0.96, 0.03, 0.66);                 // Berry Magenta
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    // Precompute screen-space derivatives in uniform control flow for WGSL-legal textureSampleGrad
    let dpx = dpdx(in.world_pos);
    let dpy = dpdy(in.world_pos);
    let duv_x = dpdx(in.uv);
    let duv_y = dpdy(in.uv);
    let n_geom = normalize(in.normal);
    let n_dx = dpdx(n_geom);
    let n_dy = dpdy(n_geom);

    let obj = objs[in.obj_idx];
    let flags = obj.params.w;
    let tp_scale = max(obj.params.z, 0.08);
    let to_cam = frame.camera_pos.xyz - in.world_pos;
    let dist = length(to_cam);
    let v = to_cam / max(dist, 0.0001);
    let l = normalize(frame.sun_dir.xyz);

    // Baked multi-color twinkling Christmas light strings (flags ~= 9.0)
    // obj.emissive_color.w:
    //   0.0         = normal twinkle
    //   > 0.5       = sentinel pine pulse count (1..4)
    //   -2.0        = Yule Tree live-tuning bands (obj.base_color = 4 prism dial indices)
    //   -10..-14    = solved island-wide light show pattern (0..4)
    if (flags > 8.5) {
        let t = frame.params.x;
        let tw = 0.74 + 0.26 * sin(t * 2.8 + in.uv.x + obj.params.x);
        var bulb_col = mix(in.normal, vec3<f32>(1.0, 0.98, 0.94), clamp(in.uv.y, 0.0, 1.0) * 0.06);
        let sig_mode = obj.emissive_color.w;
        var gain = 1.78 * tw;
        if (sig_mode > 0.5) {
            let cycle = fract((t + obj.params.x * 0.37) / 6.2) * 6.2;
            let in_window = step(cycle, sig_mode * 0.88);
            let p_u = fract(cycle / 0.88);
            let pulse = in_window * pow(sin(clamp(p_u, 0.0, 1.0) * 3.14159265), 1.8);
            bulb_col = mix(bulb_col, obj.emissive_color.rgb, pulse * 0.92);
            gain = 1.78 * mix(tw, 1.0, pulse) + pulse * 0.42;
        } else if (sig_mode < -1.5 && sig_mode > -2.5) {
            let ly = (in.world_pos.y - obj.model[3].y) / max(length(obj.model[1].xyz), 0.1);
            let band = select(
                select(select(3, 2, ly < 4.85), 1, ly < 3.55),
                0,
                ly < 2.25,
            );
            let dial_idx = select(
                select(select(obj.base_color.w, obj.base_color.z, band == 2), obj.base_color.y, band == 1),
                obj.base_color.x,
                band == 0,
            );
            let beats = f32(band + 1);
            let cycle = fract((t + f32(band) * 0.45) / 6.2) * 6.2;
            let in_window = step(cycle, beats * 0.88);
            let p_u = fract(cycle / 0.88);
            let pulse = in_window * pow(sin(clamp(p_u, 0.0, 1.0) * 3.14159265), 1.8);
            bulb_col = mix(bulb_col, yule_jewel_color(dial_idx), 0.74 + 0.24 * pulse);
            gain = 1.68 + 0.46 * pulse;
        } else if (sig_mode < -9.5) {
            let pat = i32(round(-sig_mode - 10.0));
            if (pat == 0) {
                // Solstice Aurora: upward wave cycling emerald, gold, sapphire
                let wave = 0.5 + 0.5 * sin(in.world_pos.y * 0.9 - t * 2.6 + in.uv.x * 0.35);
                let c_a = mix(vec3<f32>(0.04, 0.96, 0.46), vec3<f32>(1.00, 0.74, 0.12), smoothstep(0.25, 0.75, wave));
                bulb_col = mix(c_a, vec3<f32>(0.06, 0.36, 1.00), smoothstep(0.55, 1.0, 0.5 + 0.5 * cos(in.world_pos.y * 0.75 - t * 2.1)));
                gain = 1.72 + 0.56 * wave;
            } else if (pat == 1) {
                // Jewel Chase: rapid marquee chase along every strand
                let ch = pow(0.5 + 0.5 * sin(in.uv.x * 2.2 - t * 7.2), 4.0);
                gain = 0.72 + 1.62 * ch;
            } else if (pat == 2) {
                // Hearth & Holly: ruby, emerald, candlelight gold breathing in unison
                let m3 = i32(floor(abs(in.uv.x) * 2.5)) % 3;
                bulb_col = select(
                    select(vec3<f32>(1.00, 0.62, 0.05), vec3<f32>(0.01, 0.96, 0.08), m3 == 1),
                    vec3<f32>(1.00, 0.02, 0.01),
                    m3 == 0,
                );
                let breath = 0.68 + 0.32 * sin(t * 2.2 + in.world_pos.y * 0.45);
                gain = 1.85 * breath;
            } else if (pat == 3) {
                // Starlight Frosted: glacial sapphire, ice cyan, frost silver sparkles
                let m3 = i32(floor(abs(in.uv.x) * 2.5)) % 3;
                bulb_col = select(
                    select(vec3<f32>(0.92, 0.96, 1.00), vec3<f32>(0.16, 0.88, 1.00), m3 == 1),
                    vec3<f32>(0.04, 0.30, 1.00),
                    m3 == 0,
                );
                let spk = pow(0.5 + 0.5 * sin(t * 5.6 + in.uv.x * 4.1 + obj.params.x), 5.0);
                gain = 1.25 + 0.98 * spk;
            } else {
                // Clockwork Symphony: radial beat flashes sweeping outward from Central Plaza
                let r_plaza = length(in.world_pos.xz);
                let beat = pow(0.5 + 0.5 * sin(t * 4.4 - r_plaza * 0.22), 3.0);
                let flash = pow(0.5 + 0.5 * sin(t * 8.8 + in.uv.x), 4.0);
                bulb_col = mix(bulb_col, vec3<f32>(1.00, 0.78, 0.20), beat * 0.58);
                gain = 0.85 + 1.45 * max(beat, flash * 0.65);
            }
        } else if (sig_mode < -0.5) {
            let wave = 0.5 + 0.5 * sin(t * 3.6 - in.world_pos.y * 1.45 + in.uv.x);
            bulb_col = mix(bulb_col, vec3<f32>(1.0, 0.84, 0.36), wave * 0.28);
            gain = 1.88 + 0.48 * wave;
        }
        let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * 0.36, 2.0)), 0.0, 0.45);
        let out_col = bulb_col * gain;
        return vec4<f32>(mix(out_col, frame.fog_color.rgb, fog_f), 1.0);
    }

    // Camera-wrapped 3D falling snowflakes (flags ~= 8.0) — NO discard so Early-Z/HSR stays enabled!
    if (flags > 7.5) {
        let q = in.uv * 2.0 - vec2<f32>(1.0);
        let ang = atan2(q.y, q.x);
        let star = 0.84 + 0.16 * cos(ang * 6.0 + in.world_pos.x * 6.28318);
        let core = smoothstep(star, 0.08, length(q));
        return vec4<f32>(in.normal, core * in.world_pos.y * 0.88);
    }

    // Analytic 3D parallax subterranean boiler shaft (flags ~= 7.0)
    if (flags > 6.5) {
        let t = frame.params.x;
        let phase = obj.params.x;
        let half_w = max(obj.params.z, 0.25);
        let center = obj.model[3].xyz;
        let local_p = (in.world_pos.xz - center.xz) / half_w;
        let rd_w = normalize(in.world_pos - frame.camera_pos.xyz);
        let rx = rd_w.x / half_w;
        let rz = rd_w.z / half_w;
        let ry_down = max(-rd_w.y, 0.0005);
        let max_depth = 14.0;

        let tx_wall = select(
            select(1e6, (-1.0 - local_p.x) / rx, rx < -0.0001),
            (1.0 - local_p.x) / rx,
            rx > 0.0001,
        );
        let tz_wall = select(
            select(1e6, (-1.0 - local_p.y) / rz, rz < -0.0001),
            (1.0 - local_p.y) / rz,
            rz > 0.0001,
        );
        let t_floor = max_depth / ry_down;
        let t_wall = min(tx_wall, tz_wall);
        let t_hit = min(t_wall, t_floor);
        let hit_depth = clamp(t_hit * ry_down, 0.0, max_depth);
        let hit_xz = local_p + vec2<f32>(rx, rz) * t_hit;

        let flicker = 0.88 + 0.12 * sin(t * 4.7 + phase * 3.1) + 0.05 * cos(t * 9.3 + phase);
        let furnace_glow = vec3<f32>(1.0, 0.36, 0.07) * 2.4 * flicker;

        var shaft_col = vec3<f32>(0.015, 0.016, 0.022);
        var visual_depth = hit_depth;

        if (t_floor <= t_wall) {
            // Abyssal glowing furnace floor 14m down
            let fn1 = noise2(hit_xz * 2.4 + vec2<f32>(t * 0.35, -t * 0.25 + phase));
            let fn2 = noise2(hit_xz * 5.2 - vec2<f32>(t * 0.52, t * 0.31));
            let molten = smoothstep(0.28, 0.86, fn1 * 0.62 + fn2 * 0.38);
            let grid_x = step(0.18, abs(fract(hit_xz.x * 2.0 + 0.5) - 0.5));
            let grid_z = step(0.18, abs(fract(hit_xz.y * 2.0 + 0.5) - 0.5));
            let grate_sil = min(grid_x, grid_z);
            shaft_col = furnace_glow * (0.48 + molten * 0.85) * mix(0.22, 1.0, grate_sil);
        } else {
            // Receding riveted masonry & cast-iron shaft walls
            let is_x_wall = tx_wall < tz_wall;
            let wall_u = select(hit_xz.x, hit_xz.y, is_x_wall);
            let ring_f = fract(hit_depth / 1.8);
            let is_ring = 1.0 - smoothstep(0.0, 0.095, min(ring_f, 1.0 - ring_f));
            let rivet = smoothstep(0.32, 0.14, abs(fract(wall_u * 4.0) - 0.5)) * is_ring;
            let brick_row = floor(hit_depth * 2.6);
            let brick_u = fract(wall_u * 2.2 + brick_row * 0.5);
            let brick_v = fract(hit_depth * 2.6);
            let mortar = smoothstep(0.05, 0.11, min(brick_u, 1.0 - brick_u))
                * smoothstep(0.06, 0.14, min(brick_v, 1.0 - brick_v));
            let b_var = 0.72 + 0.38 * noise2(vec2<f32>(wall_u * 3.0 + phase, floor(hit_depth * 2.6)));
            let brick_col = vec3<f32>(0.085, 0.072, 0.068) * b_var * mix(0.35, 1.0, mortar);
            let iron_col = vec3<f32>(0.055, 0.056, 0.062) + vec3<f32>(0.08, 0.06, 0.04) * rivet;
            let corner_ao = mix(0.28, 1.0, 1.0 - pow(clamp(abs(wall_u), 0.0, 1.0), 5.0));
            // Corner vertical steam riser pipes
            let corner_pipe = smoothstep(0.86, 0.94, abs(wall_u));
            let base_wall = mix(mix(brick_col, iron_col, is_ring), vec3<f32>(0.11, 0.075, 0.055), corner_pipe * 0.8) * corner_ao;
            let depth_lit = exp(-(max_depth - hit_depth) * 0.22);
            let rim_cool = vec3<f32>(0.04, 0.06, 0.09) * exp(-hit_depth * 0.55);
            let upward_glow = furnace_glow * depth_lit * (0.36 + is_ring * 0.44 + corner_pipe * 0.35);
            shaft_col = base_wall * (0.28 + depth_lit * 0.95) + rim_cool + upward_glow * (0.26 + 0.18 * corner_ao);
        }

        // Parallax Layer 2 (6.2m down): counter-rotating flywheel gear + warm-lit diagonal copper steam pipe
        let d2 = 6.2;
        if (d2 < visual_depth) {
            let p2 = local_p + vec2<f32>(rx, rz) * (d2 / ry_down);
            if (max(abs(p2.x), abs(p2.y)) < 1.0) {
                let pipe_d = abs(p2.x * 0.72 + p2.y * 0.69 - 0.18);
                let g2 = shaft_gear_mask(p2 - vec2<f32>(0.34, -0.26), 0.72, 14.0, -t * 0.42 + phase, 0.14);
                if (g2 > 0.5) {
                    shaft_col = vec3<f32>(0.06, 0.045, 0.038) + furnace_glow * 0.20;
                    visual_depth = d2;
                } else if (pipe_d < 0.17) {
                    let cyl = sqrt(max(1.0 - pow(pipe_d / 0.17, 2.0), 0.0));
                    shaft_col = vec3<f32>(0.18, 0.095, 0.055) * (0.45 + 0.55 * cyl) + furnace_glow * 0.22 * cyl;
                    visual_depth = d2;
                }
            }
        }

        // Parallax Layer 1 (2.6m down): dark iron cross-strut + slowly rotating 12-tooth brass clockwork gear
        let d1 = 2.6;
        if (d1 < visual_depth) {
            let p1 = local_p + vec2<f32>(rx, rz) * (d1 / ry_down);
            if (max(abs(p1.x), abs(p1.y)) < 1.0) {
                let strut = step(abs(p1.y + 0.42), 0.10);
                let g1 = shaft_gear_mask(p1 - vec2<f32>(-0.32, 0.18), 0.64, 12.0, t * 0.55 + phase * 1.4, 0.12);
                if (g1 > 0.5) {
                    let rim_lit = smoothstep(0.45, 0.75, length(p1 - vec2<f32>(-0.32, 0.18)));
                    shaft_col = vec3<f32>(0.075, 0.062, 0.046) + furnace_glow * (0.09 + 0.14 * rim_lit);
                    visual_depth = d1;
                } else if (strut > 0.5) {
                    shaft_col = vec3<f32>(0.032, 0.033, 0.038) + furnace_glow * 0.06;
                    visual_depth = d1;
                }
            }
        }

        // Subtle rising backlit steam wisps trapped inside the shaft
        let h1 = noise2(local_p * 1.9 + vec2<f32>(t * 0.22 + phase, -t * 0.34));
        let h2 = noise2(local_p * 3.1 - vec2<f32>(t * 0.18, t * 0.46 + phase));
        let wisp = smoothstep(0.34, 0.88, h1 * 0.58 + h2 * 0.42) * clamp(visual_depth / 7.5, 0.15, 0.85);
        let steam_col = mix(vec3<f32>(0.24, 0.26, 0.30), vec3<f32>(0.98, 0.58, 0.28), 0.42 * flicker);
        shaft_col = mix(shaft_col, steam_col, wisp * 0.34);

        let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * 0.72, 2.0)), 0.0, 0.90);
        let hdr_out = mix(shaft_col * frame.params.w, frame.fog_color.rgb * 1.15, fog_f);
        return vec4<f32>(hdr_out, 1.0);
    }

    // Soft volumetric light-beam path (flags ~= 4.0): zero texture fetches, zero shadow PCF
    if (flags > 3.5 && flags < 4.5) {
        let edge_soft = pow(clamp(abs(dot(n_geom, v)), 0.0, 1.0), 3.6);
        let axial_in = smoothstep(0.0, 0.16, in.uv.y);
        let axial_out = pow(clamp(1.0 - in.uv.y, 0.0, 1.0), 2.2);
        let beam_a = obj.base_color.a * edge_soft * axial_in * axial_out;
        let col = obj.emissive_color.rgb * obj.emissive_color.w + obj.base_color.rgb * 0.25;
        let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * 0.42, 2.0)), 0.0, 0.65);
        return vec4<f32>(mix(col, frame.fog_color.rgb, fog_f), beam_a);
    }

    // Unlit path (flags ~= 1.0): single diffuse sample only, zero normal map or shadow PCF
    if (flags > 0.5 && flags < 1.5) {
        let tex_unlit = textureSampleGrad(t_diffuse, s_diffuse, in.uv, duv_x, duv_y);
        let albedo_u = tex_unlit.rgb * obj.base_color.rgb;
        let alpha_u = tex_unlit.a * obj.base_color.a;
        let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * 0.36, 2.0)), 0.0, 0.45);
        let unlit = albedo_u + obj.emissive_color.rgb * obj.emissive_color.w;
        return vec4<f32>(mix(unlit, frame.fog_color.rgb, fog_f), alpha_u);
    }

    // Dynamically uniform branch: sample ONLY triplanar OR standard UV maps (never both!)
    var tex: vec4<f32>;
    var n_tan = n_geom;
    var n_mapped = n_geom;
    var cavity = 0.8;
    if (flags > 2.5) {
        tex = sample_triplanar(in.world_pos, n_geom, tp_scale, dpx, dpy);
        let ns_tri = sample_triplanar_normal(in.world_pos, n_geom, tp_scale, dpx, dpy);
        n_mapped = ns_tri.xyz;
        cavity = clamp(ns_tri.a, 0.0, 1.0);
    } else {
        tex = textureSampleGrad(t_diffuse, s_diffuse, in.uv, duv_x, duv_y);
        let ns_uv = textureSampleGrad(t_normal, s_diffuse, in.uv, duv_x, duv_y);
        n_tan = apply_tangent_normal(n_geom, dpx, dpy, duv_x, duv_y, ns_uv.xyz * 2.0 - 1.0, 0.85);
        n_mapped = n_tan;
        cavity = clamp(ns_uv.a, 0.0, 1.0);
    }

    let shadow = compute_shadow(in.world_pos, n_geom, in.clip_pos.xy);

    var albedo = tex.rgb * obj.base_color.rgb;
    let alpha = tex.a * obj.base_color.a;
    var n = n_mapped;
    var metallic = clamp(obj.params.x, 0.0, 1.0);
    var roughness = clamp(obj.params.y, 0.06, 1.0);

    // Terrain slope-based rock cliff, sunlit turf/sand patches, mossy bands & glossy wet tide-line basalt
    let snow_cover = clamp(frame.biome_water_deep.w, 0.0, 1.0);
    let wet_shore = clamp(frame.biome_water_shallow.w, 0.0, 1.0);
    let sand_mix = clamp(frame.biome_terrain_rock.w, 0.0, 1.0);
    if (flags > 1.5 && flags < 2.5) {
        let slope = smoothstep(0.60, 0.84, n_geom.y);
        let strata = noise2(vec2<f32>(in.world_pos.x * 0.19 + in.world_pos.z * 0.17, in.world_pos.y * 1.15));
        let strata2 = noise2(vec2<f32>(in.world_pos.z * 0.42, in.world_pos.y * 2.4));
        let strata_blend = strata * 0.72 + strata2 * 0.28;
        var rock_col = mix(vec3<f32>(0.13, 0.13, 0.12), vec3<f32>(0.34, 0.31, 0.28), strata_blend);
        let desert_rock = frame.biome_terrain_rock.rgb * (0.68 + 0.52 * strata_blend);
        rock_col = mix(rock_col, desert_rock, sand_mix);
        let moss_band = smoothstep(0.54, 0.82, strata) * smoothstep(1.8, 4.0, in.world_pos.y) * smoothstep(0.28, 0.72, n_geom.y) * (1.0 - sand_mix);
        rock_col = mix(rock_col, vec3<f32>(0.16, 0.25, 0.13), moss_band * 0.52);
        let grass_var = 0.84 + 0.32 * noise2(in.world_pos.xz * 0.17);
        let warm_patch = smoothstep(0.52, 0.86, noise2(in.world_pos.xz * 0.09 + vec2<f32>(7.3, -4.1)));
        var turf_col = mix(albedo * grass_var, albedo * vec3<f32>(1.18, 1.06, 0.74), warm_patch * 0.45);
        // Fresh winter snow blanket above wet tide line, melted near roaring Foundry hearth
        let snow_h = smoothstep(1.35, 2.35, in.world_pos.y);
        let drift_n = noise2(in.world_pos.xz * 0.14 + vec2<f32>(3.1, -5.7));
        let sand_col = mix(vec3<f32>(0.84, 0.71, 0.48), vec3<f32>(0.95, 0.84, 0.62), drift_n);
        turf_col = mix(turf_col, sand_col, sand_mix);
        let heat_melt = smoothstep(5.5, 10.0, length(in.world_pos.xz - vec2<f32>(-35.5, 4.0)));
        let snow_col = mix(vec3<f32>(0.76, 0.82, 0.91), vec3<f32>(0.93, 0.96, 1.00), drift_n);
        let snow_w = snow_h * heat_melt * (0.82 + 0.18 * drift_n) * snow_cover;
        turf_col = mix(turf_col, snow_col, snow_w);
        albedo = mix(rock_col, turf_col, slope);
        n = normalize(mix(n_geom, n_tan, 0.55));

        let wet = (1.0 - smoothstep(-0.1, 1.55, in.world_pos.y)) * wet_shore;
        let tide_gloss = (1.0 - smoothstep(-0.1, 1.3, in.world_pos.y)) * wet_shore;
        albedo = mix(albedo, rock_col * 0.34, wet * 0.88);
        roughness = mix(mix(0.90, 0.68, snow_w * slope), 0.14, tide_gloss * 0.90);
        if (dist < 20.0 && snow_w * slope > 0.35) {
            let sp_n = noise2(in.world_pos.xz * 24.0 + vec2<f32>(v.x * 5.0, v.z * 5.0));
            let sp = smoothstep(0.94, 0.995, sp_n) * (1.0 - smoothstep(10.0, 20.0, dist));
            roughness = mix(roughness, 0.14, sp * 0.85);
            albedo += vec3<f32>(0.22, 0.24, 0.28) * sp;
        }

        if (in.world_pos.y < 0.75) {
            let t = frame.params.x;
            let c1 = sin(in.world_pos.x * 1.45 + t * 1.6) * cos(in.world_pos.z * 1.35 - t * 1.3);
            let c2 = sin(in.world_pos.x * 2.1 - in.world_pos.z * 1.7 + t * 2.0);
            let caust = pow(clamp(0.5 + 0.5 * (c1 + c2) * 0.5, 0.0, 1.0), 4.0);
            let subm = 1.0 - smoothstep(-0.4, 0.75, in.world_pos.y);
            albedo += vec3<f32>(0.18, 0.44, 0.50) * caust * subm * 0.95;
        }
    }

    // Per-pixel cavity roughness modulation (rougher in crevices, subtly burnished on ridges)
    roughness = clamp(roughness + (1.0 - cavity) * 0.34 - cavity * 0.10, 0.06, 1.0);

    // Anisotropic brushed grain sheen on brass/copper & natural sea-salt verdigris patina
    if (metallic > 0.45 && flags != 1.0) {
        if (metallic > 0.55 && dist < 24.0) {
            let brush_fade = (1.0 - smoothstep(6.0, 24.0, dist)) * 0.10;
            let b_g = noise2(vec2<f32>(in.world_pos.x * 28.0 + in.world_pos.z * 28.0, in.world_pos.y * 6.0)) - 0.5;
            n = normalize(n + vec3<f32>(b_g, b_g * 0.35, -b_g) * brush_fade);
        }
        if (albedo.r > albedo.b * 1.15) {
            let pat_n = noise2(in.world_pos.xz * 0.85 + vec2<f32>(in.world_pos.y * 0.65));
            let patina = clamp(((1.0 - cavity) * 0.72 + smoothstep(0.25, 0.85, n_geom.y) * 0.55) * smoothstep(0.38, 0.78, pat_n), 0.0, 0.68);
            albedo = mix(albedo, vec3<f32>(0.18, 0.44, 0.38), patina * 0.68);
            metallic = mix(metallic, 0.18, patina * 0.75);
            roughness = mix(roughness, 0.82, patina * 0.75);
        }
    }

    // Glossy wet harbor puddles & sea-spray sheen on low upward-facing pier wood & flagstones
    if (in.world_pos.y < 4.5 && n_geom.y > 0.78 && flags < 0.5 && wet_shore > 0.01) {
        let damp_n = noise2(in.world_pos.xz * 0.28);
        let damp_mask = smoothstep(0.60, 0.80, damp_n) * wet_shore;
        let puddle = smoothstep(0.72, 0.86, damp_n) * wet_shore;
        n = normalize(mix(n, n_geom, puddle * 0.72));
        roughness = mix(roughness, 0.09, max(damp_mask * 0.55, puddle * 0.92));
        albedo *= mix(1.0, 0.80, max(damp_mask * 0.45, puddle * 0.65));
    }

    // World-space macro weathering, vertical rain-drip streaks & coastal moss/dust (breaks up tiling!)
    if (flags < 0.5 || flags > 2.5) {
        let macro_w = noise2(in.world_pos.xz * 0.085 + vec2<f32>(in.world_pos.y * 0.06));
        albedo *= mix(0.88, 1.12, macro_w);
        roughness = clamp(roughness + (macro_w - 0.5) * 0.14, 0.06, 1.0);

        let wall_w = 1.0 - abs(n_geom.y);
        let streak = noise2(vec2<f32>((in.world_pos.x + in.world_pos.z) * 0.55, in.world_pos.y * 0.14));
        albedo *= mix(1.0, lerp_f(0.84, 1.06, streak), wall_w * 0.62);

        if (metallic < 0.88 && snow_cover > 0.01) {
            let up_w = smoothstep(0.62, 0.88, n_geom.y) * smoothstep(1.5, 2.4, in.world_pos.y);
            let heat_melt = smoothstep(5.5, 10.0, length(in.world_pos.xz - vec2<f32>(-35.5, 4.0)));
            let metal_repel = 1.0 - smoothstep(0.55, 0.88, metallic);
            let is_low_flat = select(0.0, 1.0, in.world_pos.y < 4.5 && n_geom.y > 0.90);
            let walkway_w = mix(0.84, 0.52 * smoothstep(0.28, 0.78, macro_w), is_low_flat);
            let snow_cap = up_w * heat_melt * metal_repel * walkway_w * snow_cover;
            let snow_c = mix(vec3<f32>(0.78, 0.84, 0.93), vec3<f32>(0.94, 0.97, 1.0), macro_w);
            albedo = mix(albedo, snow_c, snow_cap);
            roughness = mix(roughness, 0.68, snow_cap * 0.85);
            if (dist < 14.0 && snow_cap > 0.40) {
                let sp_n = noise2(in.world_pos.xz * 26.0 + vec2<f32>(v.x * 4.0, in.world_pos.y * 8.0));
                let sp = smoothstep(0.95, 0.996, sp_n) * (1.0 - smoothstep(7.0, 14.0, dist));
                albedo += vec3<f32>(0.20, 0.22, 0.26) * sp;
            }
        }
    }

    // Close-range procedural micro-bump normal detail (forward-difference 3 taps within 16m)
    if (dist < 16.0) {
        let micro_fade = (1.0 - smoothstep(4.0, 16.0, dist)) * 0.14;
        let mp = in.world_pos.xz * 22.0 + vec2<f32>(in.world_pos.y * 14.0);
        let mc = noise2(mp);
        let mx = noise2(mp + vec2<f32>(0.22, 0.0)) - mc;
        let mz = noise2(mp + vec2<f32>(0.0, 0.22)) - mc;
        n = normalize(n + vec3<f32>(mx, 0.0, mz) * micro_fade);
    }

    // Geometric Specular Anti-Aliasing (uses uniform-flow precomputed derivatives)
    let spec_aa = clamp(sqrt(max(dot(n_dx, n_dx), dot(n_dy, n_dy))) * 0.72, 0.0, 0.38);
    roughness = clamp(roughness + spec_aa, 0.07, 1.0);

    let ndotv = max(dot(n, v), 0.001);
    let ndotl = max(dot(n, l), 0.0);
    let h = normalize(l + v);
    let ndoth = max(dot(n, h), 0.0);
    let vdoth = max(dot(v, h), 0.0);

    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let multi_scat = vec3<f32>(1.0) + f0 * (0.28 * roughness);
    let alpha_r = roughness * roughness;

    // Directional Sun — Cook-Torrance GGX PBR with multi-scattering compensation & Poisson soft shadow
    let d_sun = d_ggx(ndoth, alpha_r);
    let g_sun = g_smith(ndotv, ndotl, roughness);
    let f_sun = f_schlick(vdoth, f0);
    let k_d = (vec3<f32>(1.0) - f_sun) * (1.0 - metallic);
    let spec_sun = ((d_sun * g_sun * f_sun) / max(4.0 * ndotv * ndotl, 0.001)) * multi_scat;
    let sun_rad = frame.sun_color.rgb * frame.sun_color.w;
    var lit = (k_d * albedo / PI + spec_sun) * sun_rad * ndotl * shadow;

    // Subtle clearcoat sheen on polished brass/copper
    if (metallic > 0.5) {
        let cc_d = d_ggx(ndoth, 0.12 * 0.12);
        let cc_f = f_schlick(vdoth, vec3<f32>(0.04));
        lit += cc_d * cc_f * sun_rad * ndotl * shadow * 0.18;
    }

    // Hemisphere diffuse ambient + analytic sky specular IBL + ground-contact & cavity AO
    let hemi_t = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let contact_ao = mix(0.76, 1.0, smoothstep(0.0, 1.8, in.world_pos.y));
    let cavity_ao = mix(0.46, 1.08, cavity);
    let ao = mix(0.62, 1.0, hemi_t) * contact_ao * cavity_ao;
    let amb_diff = mix(frame.ground_color.rgb * 0.88, frame.sky_color.rgb, hemi_t) * albedo * (1.0 - metallic * 0.72) * ao;
    let refl = reflect(-v, n);
    let env_spec = sample_sky_env(refl, roughness, frame.params.y);
    let fresnel_env = f_schlick(ndotv, f0);
    lit += amb_diff + env_spec * fresnel_env * multi_scat * mix(0.42, 1.24, metallic) * (1.0 - roughness * 0.44) * cavity_ao;

    // Twilight atmospheric Fresnel rim light helping silhouettes pop against night backdrops
    let rim = pow(clamp(1.0 - ndotv, 0.0, 1.0), 4.0) * mix(0.14, 0.34, metallic) * hemi_t * cavity_ao;
    lit += frame.sky_color.rgb * rim;

    // 20 dynamic point lights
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
            let pndotl = max(dot(n, ld), 0.0);
            if (pndotl > 0.0) {
                let norm_d = clamp(1.0 - d / lrange, 0.0, 1.0);
                let atten = (norm_d * norm_d) / (1.0 + 0.065 * d * d) * lint * 2.4;
                if (atten * pndotl >= 0.015) {
                    let ph = normalize(ld + v);
                    let pndoth = max(dot(n, ph), 0.0);
                    let pf = f_schlick(max(dot(v, ph), 0.0), f0);
                    let pd = d_ggx(pndoth, max(alpha_r, 0.045));
                    let pg = g_smith(ndotv, pndotl, roughness);
                    let pspec = (pd * pg * pf) / max(4.0 * ndotv * pndotl, 0.001);
                    let pkd = (vec3<f32>(1.0) - pf) * (1.0 - metallic);
                    lit += (pkd * albedo / PI + pspec) * frame.pl_col_int[i].rgb * pndotl * atten;
                } else {
                    lit += ((1.0 - metallic) * albedo / PI) * frame.pl_col_int[i].rgb * pndotl * atten;
                }
            }
        }
    }

    // Backlit golden-sunset subsurface translucency on pine foliage & coastal shrubs
    if (albedo.g > albedo.r * 1.15 && metallic < 0.05 && flags < 0.5) {
        let sss = pow(max(dot(-v, l), 0.0), 3.0) * shadow * 0.28;
        lit += albedo * frame.sun_color.rgb * sss * 2.2;
    }

    lit += obj.emissive_color.rgb * obj.emissive_color.w;

    // Height-aware atmospheric mist with golden sun in-scattering
    let view_sun = max(dot(-v, l), 0.0);
    let scatter_amt = pow(view_sun, 4.0) * 0.62;
    let mist_col = mix(frame.fog_color.rgb * 1.15, vec3<f32>(0.92, 0.56, 0.28), scatter_amt * (1.0 - frame.params.y * 0.2));
    let height_fog = exp(-max(in.world_pos.y - 1.5, 0.0) * 0.11);
    let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * (0.76 + 0.36 * height_fog), 2.0)), 0.0, 0.90);
    let hdr_out = mix(lit * frame.params.w, mist_col, fog_f);

    return vec4<f32>(hdr_out, alpha);
}
