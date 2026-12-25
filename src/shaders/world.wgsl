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
@group(1) @binding(0) var<uniform> obj: ObjectUniform;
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
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let wp = obj.model * vec4<f32>(in.pos, 1.0);
    let nmat = mat3x3<f32>(
        obj.model[0].xyz,
        obj.model[1].xyz,
        obj.model[2].xyz,
    );
    var out: VsOut;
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
    let ground = vec3<f32>(0.09, 0.07, 0.05);
    var col = select(
        mix(ground, hor, smoothstep(0.0, 0.5, h)),
        mix(hor, top, smoothstep(0.5, 1.0, h)),
        h >= 0.5,
    );
    let sdir = normalize(frame.sun_dir.xyz);
    let sun_glow = max(dot(d, sdir), 0.0);
    let sharp = mix(48.0, 4.0, roughness);
    col += frame.sun_color.rgb * pow(sun_glow, sharp) * mix(1.15, 0.26, roughness);
    return col * mix(1.08, 0.40, roughness);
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
    let poisson = array<vec2<f32>, 6>(
        vec2<f32>(-0.326, -0.406),
        vec2<f32>(-0.840,  0.145),
        vec2<f32>(-0.203,  0.721),
        vec2<f32>( 0.662,  0.545),
        vec2<f32>( 0.896, -0.212),
        vec2<f32>( 0.185, -0.893),
    );
    let ang = ign(frag_xy) * 6.2831853;
    let rot = mat2x2<f32>(cos(ang), -sin(ang), sin(ang), cos(ang));
    let spread = (1.0 / 1536.0) * 2.15;
    let bias = 0.0011;
    var sum = 0.0;
    for (var i: i32 = 0; i < 6; i = i + 1) {
        let off = (rot * poisson[i]) * spread;
        sum = sum + textureSampleCompareLevel(t_shadow, s_shadow, uv + off, ndc.z - bias);
    }
    let raw = sum / 6.0;
    let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let fade = smoothstep(0.0, 0.07, edge);
    return mix(1.0, raw, fade);
}

fn sample_triplanar(wp: vec3<f32>, wn: vec3<f32>, scale: f32) -> vec4<f32> {
    let w_raw = pow(abs(wn), vec3<f32>(4.0));
    let w = w_raw / max(w_raw.x + w_raw.y + w_raw.z, 0.0001);
    let sx = textureSample(t_diffuse, s_diffuse, wp.zy * scale);
    let sy = textureSample(t_diffuse, s_diffuse, wp.xz * scale);
    let sz = textureSample(t_diffuse, s_diffuse, wp.xy * scale);
    return sx * w.x + sy * w.y + sz * w.z;
}

fn sample_triplanar_normal(wp: vec3<f32>, wn: vec3<f32>, scale: f32) -> vec4<f32> {
    let w_raw = pow(abs(wn), vec3<f32>(4.0));
    let w = w_raw / max(w_raw.x + w_raw.y + w_raw.z, 0.0001);
    let sx = textureSample(t_normal, s_diffuse, wp.zy * scale);
    let sy = textureSample(t_normal, s_diffuse, wp.xz * scale);
    let sz = textureSample(t_normal, s_diffuse, wp.xy * scale);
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

fn apply_tangent_normal(n: vec3<f32>, wp: vec3<f32>, uv: vec2<f32>, map_n: vec3<f32>, strength: f32) -> vec3<f32> {
    let dp1 = dpdx(wp);
    let dp2 = dpdy(wp);
    let duv1 = dpdx(uv);
    let duv2 = dpdy(uv);
    let dp2perp = cross(dp2, n);
    let dp1perp = cross(n, dp1);
    let t = dp2perp * duv1.x + dp1perp * duv2.x;
    let b = dp2perp * duv1.y + dp1perp * duv2.y;
    let invmax = inverseSqrt(max(max(dot(t, t), dot(b, b)), 0.00001));
    let tbn = mat3x3<f32>(t * invmax, b * invmax, n);
    let scaled = normalize(vec3<f32>(map_n.x * strength, map_n.y * strength, map_n.z));
    return normalize(tbn * scaled);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let flags = obj.params.w;
    let n_geom = normalize(in.normal);
    let tp_scale = max(obj.params.z, 0.08);
    let to_cam = frame.camera_pos.xyz - in.world_pos;
    let dist = length(to_cam);
    let v = to_cam / max(dist, 0.0001);
    let l = normalize(frame.sun_dir.xyz);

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
        let tex_unlit = textureSample(t_diffuse, s_diffuse, in.uv);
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
        tex = sample_triplanar(in.world_pos, n_geom, tp_scale);
        let ns_tri = sample_triplanar_normal(in.world_pos, n_geom, tp_scale);
        n_mapped = ns_tri.xyz;
        cavity = clamp(ns_tri.a, 0.0, 1.0);
    } else {
        tex = textureSample(t_diffuse, s_diffuse, in.uv);
        let ns_uv = textureSample(t_normal, s_diffuse, in.uv);
        n_tan = apply_tangent_normal(n_geom, in.world_pos, in.uv, ns_uv.xyz * 2.0 - 1.0, 0.85);
        n_mapped = n_tan;
        cavity = clamp(ns_uv.a, 0.0, 1.0);
    }

    let shadow = compute_shadow(in.world_pos, n_geom, in.clip_pos.xy);

    var albedo = tex.rgb * obj.base_color.rgb;
    let alpha = tex.a * obj.base_color.a;
    var n = n_mapped;
    var metallic = clamp(obj.params.x, 0.0, 1.0);
    var roughness = clamp(obj.params.y, 0.06, 1.0);

    // Terrain slope-based rock cliff, wet glossy shoreline & animated underwater caustics
    if (flags > 1.5 && flags < 2.5) {
        let slope = smoothstep(0.60, 0.84, n_geom.y);
        let strata = noise2(vec2<f32>(in.world_pos.x * 0.19 + in.world_pos.z * 0.17, in.world_pos.y * 1.15));
        let strata2 = noise2(vec2<f32>(in.world_pos.z * 0.42, in.world_pos.y * 2.4));
        let rock_col = mix(vec3<f32>(0.13, 0.13, 0.12), vec3<f32>(0.34, 0.31, 0.28), strata * 0.72 + strata2 * 0.28);
        let grass_var = 0.84 + 0.32 * noise2(in.world_pos.xz * 0.17);
        albedo = mix(rock_col, albedo * grass_var, slope);
        n = normalize(mix(n_geom, n_tan, 0.55));

        let wet = 1.0 - smoothstep(-0.1, 1.65, in.world_pos.y);
        albedo = mix(albedo, rock_col * 0.38, wet * 0.88);
        roughness = mix(0.90, 0.18, wet * 0.88);

        if (in.world_pos.y < 0.75) {
            let t = frame.params.x;
            let c1 = sin(in.world_pos.x * 1.45 + t * 1.6) * cos(in.world_pos.z * 1.35 - t * 1.3);
            let c2 = sin(in.world_pos.x * 2.1 - in.world_pos.z * 1.7 + t * 2.0);
            let caust = pow(clamp(0.5 + 0.5 * (c1 + c2) * 0.5, 0.0, 1.0), 4.0);
            let subm = 1.0 - smoothstep(-0.4, 0.75, in.world_pos.y);
            albedo += vec3<f32>(0.18, 0.42, 0.48) * caust * subm * 0.90;
        }
    }

    // Per-pixel cavity roughness modulation (rougher in crevices, subtly burnished on ridges)
    roughness = clamp(roughness + (1.0 - cavity) * 0.34 - cavity * 0.10, 0.06, 1.0);

    // Subtle coastal dew / sea-spray sheen on low upward-facing pier wood & stone flagstones
    if (in.world_pos.y < 4.5 && n_geom.y > 0.78 && flags < 0.5) {
        let damp_n = noise2(in.world_pos.xz * 0.28);
        let damp_mask = smoothstep(0.62, 0.82, damp_n);
        roughness = mix(roughness, 0.18, damp_mask * 0.65);
        albedo *= mix(1.0, 0.86, damp_mask * 0.55);
    }

    // World-space macro weathering, vertical rain-drip streaks & coastal moss/dust (breaks up tiling!)
    if (flags < 0.5 || flags > 2.5) {
        let macro_w = noise2(in.world_pos.xz * 0.085 + vec2<f32>(in.world_pos.y * 0.06));
        albedo *= mix(0.88, 1.12, macro_w);
        roughness = clamp(roughness + (macro_w - 0.5) * 0.14, 0.06, 1.0);

        let wall_w = 1.0 - abs(n_geom.y);
        let streak = noise2(vec2<f32>((in.world_pos.x + in.world_pos.z) * 0.55, in.world_pos.y * 0.14));
        albedo *= mix(1.0, lerp_f(0.84, 1.06, streak), wall_w * 0.62);

        if (metallic < 0.25) {
            let up_w = smoothstep(0.62, 0.92, n_geom.y);
            let dust_n = noise2(in.world_pos.xz * 0.34);
            let dust = up_w * smoothstep(0.45, 0.85, dust_n) * 0.30;
            albedo = mix(albedo, vec3<f32>(0.24, 0.28, 0.19), dust);
            roughness = mix(roughness, 0.92, dust);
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

    // Geometric Specular Anti-Aliasing (eliminates distant pixel-shimmer on gears & domes!)
    let n_dx = dpdx(n);
    let n_dy = dpdy(n);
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
                let ph = normalize(ld + v);
                let pndoth = max(dot(n, ph), 0.0);
                let pf = f_schlick(max(dot(v, ph), 0.0), f0);
                let pd = d_ggx(pndoth, max(alpha_r, 0.045));
                let pg = g_smith(ndotv, pndotl, roughness);
                let pspec = (pd * pg * pf) / max(4.0 * ndotv * pndotl, 0.001);
                let pkd = (vec3<f32>(1.0) - pf) * (1.0 - metallic);
                lit += (pkd * albedo / PI + pspec) * frame.pl_col_int[i].rgb * pndotl * atten;
            }
        }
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
