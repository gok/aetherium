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

struct DepthParams {
    texel_aspect_tan: vec4<f32>,
    near_far_dir: vec4<f32>, // x=near, y=far
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(0) @binding(1) var t_shadow: texture_depth_2d;
@group(0) @binding(2) var s_shadow: sampler_comparison;
@group(1) @binding(0) var t_scene_depth: texture_depth_2d;
@group(1) @binding(1) var<uniform> depth_params: DepthParams;

const PI: f32 = 3.14159265;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>, // x = shore_depth, y = radial distance
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) wave_n: vec3<f32>,
    @location(2) shore: vec2<f32>,
    @location(3) crest: f32,
};

struct GerstnerWave {
    dir: vec2<f32>,
    amp: f32,
    freq: f32,
    speed: f32,
    steep: f32,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let t = frame.params.x;
    let p0 = in.pos.xz;
    let shore_damp = smoothstep(0.0, 1.35, in.uv.x);
    let far_fade = 1.0 - smoothstep(115.0, 185.0, in.uv.y);
    let chop = max(frame.ground_color.w, 0.35);
    let amp_env = shore_damp * far_fade * chop;

    // 6 non-orthogonal directional trochoidal Gerstner coastal swells
    let waves = array<GerstnerWave, 6>(
        GerstnerWave(vec2<f32>( 0.88,  0.47), 0.38, 0.085, 1.35, 1.45),
        GerstnerWave(vec2<f32>(-0.52,  0.85), 0.28, 0.125, 1.55, 1.30),
        GerstnerWave(vec2<f32>( 0.26, -0.96), 0.18, 0.195, 1.85, 1.15),
        GerstnerWave(vec2<f32>(-0.91, -0.41), 0.11, 0.295, 2.15, 0.95),
        GerstnerWave(vec2<f32>( 0.64, -0.77), 0.07, 0.440, 2.55, 0.80),
        GerstnerWave(vec2<f32>(-0.20,  0.98), 0.04, 0.680, 3.00, 0.65),
    );

    var disp = vec3<f32>(0.0);
    var tang = vec3<f32>(1.0, 0.0, 0.0);
    var bitang = vec3<f32>(0.0, 0.0, 1.0);

    for (var i: i32 = 0; i < 6; i = i + 1) {
        let w = waves[i];
        let a = w.amp * amp_env;
        let k = w.freq;
        let q = w.steep;
        let ph = dot(p0, w.dir) * k + t * w.speed;
        let s = sin(ph);
        let c = cos(ph);

        disp.x += q * a * w.dir.x * c;
        disp.z += q * a * w.dir.y * c;
        disp.y += a * s;

        let ka = k * a;
        tang.x -= q * ka * w.dir.x * w.dir.x * s;
        tang.y += ka * w.dir.x * c;
        tang.z -= q * ka * w.dir.x * w.dir.y * s;

        bitang.x -= q * ka * w.dir.x * w.dir.y * s;
        bitang.y += ka * w.dir.y * c;
        bitang.z -= q * ka * w.dir.y * w.dir.y * s;
    }

    disp.y = clamp(disp.y, -0.85, 0.88);
    let wp = vec3<f32>(p0.x + disp.x, disp.y, p0.y + disp.z);
    let n = normalize(cross(bitang, tang));

    let elev_crest = smoothstep(0.18, 0.62, disp.y);
    let slope_crest = smoothstep(0.04, 0.24, 1.0 - n.y);

    var out: VsOut;
    out.clip_pos = frame.view_proj * vec4<f32>(wp, 1.0);
    out.world_pos = wp;
    out.wave_n = n;
    out.shore = in.uv;
    out.crest = clamp(elev_crest * 0.72 + slope_crest * 0.58, 0.0, 1.0) * far_fade;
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
    let rot = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    return 0.62 * noise2(p_in) + 0.38 * noise2(rot * p_in * 2.06 + vec2<f32>(11.3, 7.7));
}

fn fbm3(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.54;
    let rot = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    for (var i: i32 = 0; i < 3; i = i + 1) {
        v += a * noise2(p);
        p = rot * p * 2.05 + vec2<f32>(11.3, 7.7);
        a *= 0.48;
    }
    return v;
}

fn linearize_z(d: f32, near_z: f32, far_z: f32) -> f32 {
    return (near_z * far_z) / max(far_z - d * (far_z - near_z), 0.0001);
}

// Single-pass analytical gradient for 6 wavelets + forward-difference organic domain-warped ripple
fn liquid_grad(p: vec2<f32>, t: f32, fine_w: f32) -> vec2<f32> {
    var g = vec2<f32>(0.0);
    let d0 = vec2<f32>( 0.82,  0.57); g += d0 * (cos(dot(p, d0) * 0.88 + t * 1.65) * 0.0264);
    let d1 = vec2<f32>(-0.63,  0.77); g += d1 * (cos(dot(p, d1) * 1.18 - t * 1.42) * 0.0283);
    let d2 = vec2<f32>( 0.29, -0.96); g += d2 * (cos(dot(p, d2) * 1.62 + t * 1.98) * 0.0275);
    let d3 = vec2<f32>(-0.94, -0.34); g += d3 * (cos(dot(p, d3) * 2.25 - t * 2.34) * 0.0270);
    let d4 = vec2<f32>( 0.51,  0.86); g += d4 * (cos(dot(p, d4) * 3.05 + t * 2.75) * 0.0244 * fine_w);
    let d5 = vec2<f32>(-0.37, -0.93); g += d5 * (cos(dot(p, d5) * 4.35 - t * 3.20) * 0.0218 * fine_w);

    let flow1 = p * 0.52 + vec2<f32>(t * 0.14, -t * 0.09);
    let warp = noise2(flow1 * 0.9) * 0.45;
    let rp = flow1 + vec2<f32>(warp);
    let eps = 0.09;
    let rc = noise2(rp);
    let rx = (noise2(rp + vec2<f32>(eps, 0.0)) - rc) / eps * 0.025;
    let rz = (noise2(rp + vec2<f32>(0.0, eps)) - rc) / eps * 0.025;
    g += vec2<f32>(rx, rz);
    return g;
}

fn compute_water_shadow(world_pos: vec3<f32>) -> f32 {
    let lp = frame.light_view_proj * vec4<f32>(world_pos + vec3<f32>(0.0, 0.12, 0.0), 1.0);
    let ndc = lp.xyz / max(lp.w, 0.0001);
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 1.0 - (ndc.y * 0.5 + 0.5));
    if (uv.x < 0.002 || uv.x > 0.998 || uv.y < 0.002 || uv.y > 0.998 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let texel = 1.65 / 1536.0;
    let bias = 0.0014;
    var s = textureSampleCompareLevel(t_shadow, s_shadow, uv, ndc.z - bias);
    s += textureSampleCompareLevel(t_shadow, s_shadow, uv + vec2<f32>( texel, 0.0), ndc.z - bias);
    s += textureSampleCompareLevel(t_shadow, s_shadow, uv + vec2<f32>(-texel, 0.0), ndc.z - bias);
    s += textureSampleCompareLevel(t_shadow, s_shadow, uv + vec2<f32>(0.0,  texel), ndc.z - bias);
    s += textureSampleCompareLevel(t_shadow, s_shadow, uv + vec2<f32>(0.0, -texel), ndc.z - bias);
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    return mix(1.0, s * 0.2, smoothstep(0.0, 0.08, edge));
}

// Analytical mirror reflection matching our actual sky dome (sunset, twilight clouds, aurora, corona)
fn sample_sky_mirror(dir_in: vec3<f32>, t: f32, dawn: f32, dist: f32) -> vec3<f32> {
    let dir = normalize(vec3<f32>(dir_in.x, max(dir_in.y, 0.015), dir_in.z));
    let h = clamp(dir.y, 0.0, 1.0);
    let top = frame.biome_sky_top.rgb;
    let mid = frame.biome_sky_mid.rgb;
    let hor = frame.biome_sky_hor.rgb;
    let cloud_cover = clamp(frame.biome_sky_mid.w, 0.0, 1.5);
    let aurora_enabled = clamp(frame.biome_sky_hor.w, 0.0, 1.0);

    var col = mix(hor, mid, smoothstep(0.0, 0.26, h));
    col = mix(col, top, smoothstep(0.22, 0.82, h));

    let sun_dir = normalize(frame.sun_dir.xyz);
    let sun_amt = max(dot(dir, sun_dir), 0.0);
    col += mix(vec3<f32>(1.15, 0.58, 0.26), vec3<f32>(1.25, 0.88, 0.46), dawn) * pow(sun_amt, 7.0) * 0.52;

    // Reactive northern Aether Aurora mirror shimmer matching sky.wgsl Solstice patterns (LOD-skipped far away)
    let aurora_boost = clamp(frame.fog_color.w, 0.0, 1.0);
    let yule_mode = frame.sky_color.w;
    if (aurora_enabled > 0.01 && h > 0.12 && dawn < 0.98 && (dist < 95.0 || aurora_boost >= 0.05 || yule_mode > 0.5)) {
        let north_w = smoothstep(-0.15, 0.82, -dir.z);
        let au_x = dir.x / (h + 0.35);
        let au = smoothstep(0.45, 0.82, fbm2(vec2<f32>(au_x * 1.45 + t * 0.032, h * 2.2 - t * 0.018)));
        var au_col = mix(vec3<f32>(0.16, 0.86, 0.66), vec3<f32>(0.54, 0.34, 0.88), smoothstep(0.32, 0.74, h));
        if (yule_mode > 0.5) {
            let pat = i32(yule_mode - 0.5);
            let wave = 0.5 + 0.5 * sin(au_x * 2.4 - t * 0.75 + h * 3.5);
            if (pat == 0) {
                au_col = mix(vec3<f32>(0.10, 0.96, 0.62), vec3<f32>(0.98, 0.78, 0.24), smoothstep(0.25, 0.75, wave));
            } else if (pat == 1) {
                let ph = fract(au_x * 0.38 - t * 0.24 + h * 0.35);
                au_col = mix(vec3<f32>(1.0, 0.18, 0.22), vec3<f32>(0.14, 0.76, 1.0), smoothstep(0.15, 0.85, ph));
            } else if (pat == 2) {
                au_col = mix(vec3<f32>(0.98, 0.22, 0.16), vec3<f32>(0.12, 0.92, 0.34), smoothstep(0.20, 0.72, wave));
            } else if (pat == 3) {
                au_col = mix(vec3<f32>(0.18, 0.46, 1.0), vec3<f32>(0.38, 0.94, 1.0), smoothstep(0.22, 0.72, wave));
            } else {
                au_col = mix(vec3<f32>(0.14, 0.94, 0.66), vec3<f32>(0.76, 0.42, 1.0), smoothstep(0.25, 0.78, wave));
            }
        }
        col += au_col * au * smoothstep(0.12, 0.40, h) * north_w * (0.18 + 0.18 * aurora_boost) * (1.0 - dawn * 0.82) * aurora_enabled;
    }

    // Distance-scaled drifting sunset/twilight clouds mirrored in water
    if (h > 0.03 && cloud_cover > 0.01) {
        let cuv = dir.xz / (h + 0.19) * 1.42 + vec2<f32>(t * 0.012, t * 0.004);
        var d1 = 0.0;
        var d2 = 0.0;
        if (dist > 70.0) {
            d1 = fbm2(cuv);
            d2 = d1 * 0.88;
        } else {
            d1 = fbm3(cuv);
            d2 = fbm2(cuv + sun_dir.xz * 0.16);
        }
        let cloud_mask = smoothstep(0.46, 0.78, d1) * smoothstep(0.03, 0.18, h);
        let light_edge = clamp((d1 - d2) * 4.6 + 0.48, 0.0, 1.0);
        let cloud_dark = mix(vec3<f32>(0.09, 0.11, 0.22), vec3<f32>(0.36, 0.30, 0.40), dawn);
        let cloud_lit = mix(vec3<f32>(1.25, 0.68, 0.36), vec3<f32>(1.45, 1.12, 0.76), dawn);
        let silver = pow(sun_amt, 6.0) * (1.0 - smoothstep(0.55, 0.92, d1)) * 0.75;
        let cloud_col = mix(cloud_dark, cloud_lit, light_edge * (0.36 + 0.64 * pow(sun_amt, 1.5)))
            + vec3<f32>(1.25, 0.82, 0.48) * silver;
        col = mix(col, cloud_col, clamp(cloud_mask * 0.80 * cloud_cover, 0.0, 1.0));
    }

    let haze = exp(-h * 7.5);
    col = mix(col, mix(frame.fog_color.rgb * 1.25, hor * 0.80, 0.55), haze * 0.65);
    return col;
}

fn d_ggx_water(ndoth: f32, rough: f32) -> f32 {
    let a = rough * rough;
    let a2 = a * a;
    let denom = ndoth * ndoth * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 0.0001);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let t = frame.params.x;
    let dawn = frame.params.y;
    let p = in.world_pos.xz;
    let v = normalize(frame.camera_pos.xyz - in.world_pos);
    let l = normalize(frame.sun_dir.xyz);
    let dist = length(in.world_pos - frame.camera_pos.xyz);

    // Pixel-accurate water depth & obstacle contact distance from full-res Camera Depth Prepass
    let dims = vec2<i32>(textureDimensions(t_scene_depth));
    let px = vec2<i32>(clamp(floor(in.clip_pos.xy), vec2<f32>(0.0), vec2<f32>(dims - vec2<i32>(1))));
    let scene_d = textureLoad(t_scene_depth, px, 0);
    let near_z = depth_params.near_far_dir.x;
    let far_z = depth_params.near_far_dir.y;
    let z_water = linearize_z(in.clip_pos.z, near_z, far_z);
    let ray_depth = select(
        max(linearize_z(scene_d, near_z, far_z) - z_water, 0.0),
        35.0,
        scene_d >= 0.9998,
    );
    let contact_depth = ray_depth;
    let water_depth = min(ray_depth * max(abs(v.y), 0.35), max(in.shore.x, 0.05) + 2.8);

    // Distance-attenuated analytical liquid wave normals (single-pass gradient!)
    let detail_fade = 1.0 - smoothstep(14.0, 120.0, dist);
    let lg = liquid_grad(p, t, detail_fade);
    let micro_str = mix(0.68, 1.38, detail_fade);
    let micro_n = vec3<f32>(-lg.x * micro_str, 0.0, -lg.y * micro_str);
    let n = normalize(vec3<f32>(in.wave_n.x * 1.35, in.wave_n.y, in.wave_n.z * 1.35) + micro_n);

    // Real directional sun soft PCF shadow across the ocean (skipped outside shadow frustum)
    var shadow = 1.0;
    if (dist <= 82.0) {
        shadow = compute_water_shadow(in.world_pos);
    }

    // Physically based Beer-Lambert optical water depth absorption
    let transmittance = exp(-water_depth * vec3<f32>(0.42, 0.14, 0.08));
    let deep_col = frame.biome_water_deep.rgb;
    let shallow_col = frame.biome_water_shallow.rgb;
    var water_body = mix(shallow_col, deep_col, clamp(1.0 - transmittance.g, 0.0, 1.0));

    // Vivid subsurface emerald-jade wave-crest scattering (gated by directional sun shadow)
    let crest_h = smoothstep(0.05, 0.58, in.world_pos.y);
    let sss_dir = pow(clamp(dot(-v, l), 0.0, 1.0), 3.0);
    let sss_shore = exp(-water_depth * 0.65) * 0.35;
    water_body += vec3<f32>(0.04, 0.34, 0.36) * (crest_h * (0.35 + sss_dir * 1.55) + sss_shore) * mix(0.28, 1.0, shadow);

    // Shallow turquoise refracted underwater caustics around piers & rocky coves
    if (water_depth < 2.4) {
        let cp = p * 1.15;
        let cw1 = sin(cp.x * 1.7 + t * 1.5) * cos(cp.y * 1.6 - t * 1.25);
        let cw2 = sin(cp.x * 2.3 - cp.y * 1.9 + t * 1.95);
        let caust = pow(clamp(0.5 + 0.5 * (cw1 + cw2) * 0.5, 0.0, 1.0), 3.5);
        water_body += vec3<f32>(0.12, 0.44, 0.46) * caust * exp(-water_depth * 0.95) * mix(0.32, 1.0, shadow);
    }

    // Accurate Schlick Fresnel (F0 = 0.02) + mirror reflection of the twilight sky, clouds & aurora
    let ndotv = max(dot(n, v), 0.001);
    let fresnel = 0.02 + 0.98 * pow(clamp(1.0 - ndotv, 0.0, 1.0), 5.0);
    let refl_dir = reflect(-v, n);
    let sky_ref = sample_sky_mirror(refl_dir, t, dawn, dist) * mix(0.76, 1.0, shadow);
    var col = mix(water_body, sky_ref, clamp(fresnel * 0.92 + 0.04, 0.0, 0.94));

    // Cook-Torrance GGX sun glitter path (distance-broadened roughness prevents far sparkle aliasing)
    let rough = clamp(0.035 + smoothstep(8.0, 140.0, dist) * 0.16, 0.035, 0.22);
    let open_water = smoothstep(0.0, 2.2, in.shore.x);
    let h = normalize(l + v);
    let ndoth = max(dot(n, h), 0.0);
    let sun_ggx = d_ggx_water(ndoth, rough) * fresnel * max(dot(n, l), 0.0);
    let warm_glint = mix(frame.sun_color.rgb, vec3<f32>(1.0, 0.84, 0.58), 0.55);
    col += warm_glint * min(sun_ggx * 0.16, 2.4) * shadow * mix(0.40, 1.0, open_water);

    // Silvery crescent moon shimmer path
    let moon_dir = normalize(vec3<f32>(0.24, 0.46, -0.86));
    let hm = normalize(moon_dir + v);
    let moon_spec = d_ggx_water(max(dot(n, hm), 0.0), rough * 1.15) * fresnel;
    col += vec3<f32>(0.78, 0.86, 0.98) * min(moon_spec * 0.09, 1.15) * (1.0 - dawn * 0.85);

    // Dynamic GGX-like reflections from all 20 warm lanterns, Lighthouse beacon & Steam Skiff portholes
    for (var i: i32 = 0; i < 20; i = i + 1) {
        let lp = frame.pl_pos_range[i].xyz;
        let lrange = frame.pl_pos_range[i].w * 1.45;
        let lint = frame.pl_col_int[i].w;
        if (lint <= 0.05) { continue; }
        let to_l = lp - in.world_pos;
        let d2 = dot(to_l, to_l);
        if (d2 < lrange * lrange) {
            let d = sqrt(d2);
            let ld = to_l / max(d, 0.001);
            let ph = normalize(ld + v);
            let ps = pow(max(dot(n, ph), 0.0), mix(96.0, 32.0, rough * 3.0));
            var pillar = 0.0;
            if (dist < 75.0) {
                let n_stretch = normalize(vec3<f32>(n.x * 1.6, n.y, n.z * 1.6));
                pillar = pow(max(dot(n_stretch, ph), 0.0), 18.0) * 0.35;
            }
            let att = pow(clamp(1.0 - d / lrange, 0.0, 1.0), 1.65) * lint;
            col += frame.pl_col_int[i].rgb * (ps + pillar) * att * 1.15;
        }
    }

    // Sweeping dual-beam Harbor Lighthouse reflection matching live Fresnel lens tint
    let lh_xz = vec2<f32>(14.2, 27.5);
    let to_lh_frag = p - lh_xz;
    let d_lh = length(to_lh_frag);
    if (d_lh > 3.2 && d_lh < 120.0) {
        let f_dir = to_lh_frag / d_lh;
        let lh_yaw = t * 0.65;
        let b_dir = vec2<f32>(cos(lh_yaw), -sin(lh_yaw));
        let align_beam = pow(abs(dot(f_dir, b_dir)), 22.0);
        let falloff = exp(-d_lh * 0.028) * smoothstep(3.5, 11.0, d_lh);
        let wave_catch = 0.65 + 0.70 * max(dot(n, normalize(vec3<f32>(-f_dir.x, 0.32, -f_dir.y))), 0.0);
        col += frame.pl_col_int[12].rgb * align_beam * falloff * wave_catch * (0.28 + 0.52 * fresnel) * 1.35;
    }

    // Organic wind-streaked foam, lacy boulder contact foam, breaking whitecaps & rolling shore-break surf
    let f_warp = noise2(p * 0.85 + vec2<f32>(t * 0.12, -t * 0.10)) * 0.65;
    let wind_p = mat2x2<f32>(0.88, -0.47, 0.47, 0.88) * p;
    let cell_a = fbm3(vec2<f32>(wind_p.x * 1.15, wind_p.y * 2.25) + vec2<f32>(f_warp, -t * 0.18));
    let cell_b = noise2(p * 5.2 - vec2<f32>(t * 0.22, f_warp));
    let foam_tex = smoothstep(0.30, 0.78, cell_a * 0.72 + cell_b * 0.36);

    let shore_env = 1.0 - smoothstep(0.0, 1.05, contact_depth);
    let lap = sin(contact_depth * 7.2 - t * 2.8 + f_warp * 3.2) * 0.5 + 0.5;
    let contact_foam = shore_env * smoothstep(0.46, 0.88, foam_tex * 0.82 + lap * 0.28 + shore_env * 0.14);
    let crest_foam = in.crest * smoothstep(0.34, 0.78, foam_tex) * 0.82;
    let surf_wave = pow(sin(in.shore.x * 2.9 - t * 2.6 + f_warp * 2.4) * 0.5 + 0.5, 4.5)
        * smoothstep(3.2, 0.4, in.shore.x)
        * smoothstep(0.08, 0.35, in.shore.x);
    let surf_foam = surf_wave * smoothstep(0.28, 0.76, foam_tex) * 0.72;
    let foam_mask = clamp(max(max(contact_foam, crest_foam), surf_foam), 0.0, 1.0);

    // Lit foam (cool twilight blue-gray in shadow, warm golden twilight in sun)
    let foam_col = mix(vec3<f32>(0.36, 0.46, 0.58), vec3<f32>(0.92, 0.88, 0.82), shadow * 0.78 + 0.22);
    col = mix(col, foam_col, foam_mask * 0.68);

    // Atmospheric horizon mist matching sky seamlessly
    let fog_f = clamp(1.0 - exp(-pow(dist * frame.params.z * 0.68, 2.0)), 0.0, 0.90);
    col = mix(col, frame.fog_color.rgb * 1.15, fog_f);

    // Feather-soft pixel-accurate shoreline alpha blending into wet rock & pilings
    let edge_fade = smoothstep(0.0, 0.10, contact_depth);
    let base_alpha = mix(0.62, 0.99, clamp(1.0 - transmittance.g, 0.0, 1.0));
    let alpha = clamp(edge_fade * base_alpha + foam_mask * 0.55 * edge_fade, 0.0, 0.99);

    return vec4<f32>(col, alpha);
}
