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
    biome_sky_top: vec4<f32>,       // rgb = zenith, w = star_density
    biome_sky_mid: vec4<f32>,       // rgb = mid sky, w = cloud_cover
    biome_sky_hor: vec4<f32>,       // rgb = horizon, w = aurora_enabled
    biome_water_deep: vec4<f32>,    // rgb = deep water, w = snow_cover
    biome_water_shallow: vec4<f32>, // rgb = shallow water, w = wet_shore
    biome_terrain_rock: vec4<f32>,  // rgb = cliff rock tint, w = sand_tint_mix
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) dir: vec3<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let wp = frame.camera_pos.xyz + in.pos * 380.0;
    let clip = frame.view_proj * vec4<f32>(wp, 1.0);
    var out: VsOut;
    out.clip_pos = vec4<f32>(clip.xy, clip.w * 0.999999, clip.w);
    out.dir = in.pos;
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

fn fbm3(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.54;
    for (var i: i32 = 0; i < 3; i = i + 1) {
        v += a * noise2(p);
        p = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * p * 2.06 + vec2<f32>(13.7, 7.3);
        a *= 0.48;
    }
    return v;
}

fn fbm5(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.52;
    for (var i: i32 = 0; i < 5; i = i + 1) {
        v += a * noise2(p);
        p = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * p * 2.06 + vec2<f32>(13.7, 7.3);
        a *= 0.5;
    }
    return v;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.dir);
    let h = clamp(dir.y, 0.0, 1.0);
    let dawn = frame.params.y;
    let t = frame.params.x;

    let star_density = clamp(frame.biome_sky_top.w, 0.0, 2.0);
    let cloud_cover = clamp(frame.biome_sky_mid.w, 0.0, 1.5);
    let aurora_enabled = clamp(frame.biome_sky_hor.w, 0.0, 1.0);

    let top = frame.biome_sky_top.rgb;
    let mid = frame.biome_sky_mid.rgb;
    let hor = frame.biome_sky_hor.rgb;

    var col = mix(hor, mid, smoothstep(0.0, 0.26, h));
    col = mix(col, top, smoothstep(0.22, 0.82, h));

    // Faint Milky Way nebula ribbon arcing across upper twilight sky
    if (h > 0.12 && star_density > 0.02) {
        let band_coord = dir.x * 0.68 + dir.z * 0.73;
        let mw_band = exp(-band_coord * band_coord * 14.0) * smoothstep(0.12, 0.58, h);
        let mw_n = fbm3(dir.xz * 4.5 + vec2<f32>(2.1, -3.4));
        col += vec3<f32>(0.12, 0.14, 0.24) * mw_band * smoothstep(0.32, 0.82, mw_n) * (1.0 - dawn * 0.9) * min(star_density, 1.5);
    }

    // Vivid undulating northern Yule Aurora veil (responds to solved conduits & active Solstice pattern!)
    let aurora_boost = clamp(frame.fog_color.w, 0.0, 1.0);
    let yule_mode = frame.sky_color.w;
    if (h > 0.10 && dawn < 0.99 && aurora_enabled > 0.01) {
        let north_w = smoothstep(-0.32, 0.68, -dir.z);
        let au_x = dir.x / (h + 0.32);
        let w1 = fbm3(vec2<f32>(au_x * 1.45 + t * 0.032, h * 2.2 - t * 0.018));
        let w2 = fbm3(vec2<f32>(au_x * 2.8 - t * 0.044 + w1 * 0.85, h * 3.1 + 4.1));
        let curtain = smoothstep(0.42, 0.76, w1) * smoothstep(0.36, 0.74, w2);
        let alt_fade = smoothstep(0.10, 0.32, h) * (1.0 - smoothstep(0.68, 0.96, h));
        var au_col = mix(vec3<f32>(0.16, 0.92, 0.68), vec3<f32>(0.58, 0.36, 0.94), smoothstep(0.30, 0.74, h));
        if (yule_mode > 0.5) {
            let pat = i32(yule_mode - 0.5);
            let wave = 0.5 + 0.5 * sin(au_x * 2.4 - t * 0.75 + h * 3.5);
            if (pat == 0) {
                // Solstice Aurora: emerald-teal -> gold -> sapphire
                let c_mid = mix(vec3<f32>(0.10, 0.96, 0.62), vec3<f32>(0.98, 0.78, 0.24), smoothstep(0.25, 0.75, wave));
                au_col = mix(c_mid, vec3<f32>(0.18, 0.44, 1.0), smoothstep(0.45, 0.82, h));
            } else if (pat == 1) {
                // Jewel Chase: sweeping ruby, emerald, sapphire, gold ribbons
                let ph = fract(au_x * 0.38 - t * 0.24 + h * 0.35);
                let c0 = vec3<f32>(1.0, 0.14, 0.18);
                let c1 = vec3<f32>(0.10, 0.96, 0.36);
                let c2 = vec3<f32>(0.18, 0.44, 1.0);
                let c3 = vec3<f32>(1.0, 0.68, 0.14);
                let seg = ph * 4.0;
                if (seg < 1.0) {
                    au_col = mix(c0, c1, seg);
                } else if (seg < 2.0) {
                    au_col = mix(c1, c2, seg - 1.0);
                } else if (seg < 3.0) {
                    au_col = mix(c2, c3, seg - 2.0);
                } else {
                    au_col = mix(c3, c0, seg - 3.0);
                }
            } else if (pat == 2) {
                // Hearth & Holly: warm crimson-gold -> holly emerald
                au_col = mix(vec3<f32>(0.98, 0.22, 0.16), vec3<f32>(0.12, 0.92, 0.34), smoothstep(0.20, 0.72, wave));
                au_col = mix(au_col, vec3<f32>(1.0, 0.72, 0.22), smoothstep(0.55, 0.90, h) * 0.65);
            } else if (pat == 3) {
                // Starlight Frosted: glacial cyan -> deep sapphire -> silver-white
                au_col = mix(vec3<f32>(0.18, 0.46, 1.0), vec3<f32>(0.38, 0.94, 1.0), smoothstep(0.22, 0.72, wave));
                au_col = mix(au_col, vec3<f32>(0.92, 0.96, 1.0), smoothstep(0.58, 0.88, w2) * 0.45);
            } else {
                // Clockwork Symphony: rhythmic emerald-gold-violet wave
                let beat = 0.72 + 0.28 * sin(t * 4.2 - h * 4.0);
                au_col = mix(vec3<f32>(0.14, 0.94, 0.66), vec3<f32>(0.76, 0.42, 1.0), smoothstep(0.25, 0.78, wave));
                au_col = mix(au_col, vec3<f32>(1.0, 0.80, 0.28), smoothstep(0.55, 0.92, w1) * 0.55) * beat;
            }
        }
        col += au_col * curtain * alt_fade * north_w * (0.36 + 0.30 * aurora_boost) * (1.0 - dawn * 0.82) * aurora_enabled;
    }

    // Occasional shooting star streaking across upper sky every 11s
    let m_cycle = t - floor(t / 11.0) * 11.0;
    if (h > 0.25 && m_cycle < 0.85 && dawn < 0.9 && star_density > 0.05) {
        let m_idx = floor(t / 11.0);
        let mp = m_cycle / 0.85;
        let qx = (hash21(vec2<f32>(m_idx, 3.1)) - 0.5) * 1.2;
        let qy = 0.42 + hash21(vec2<f32>(m_idx, 7.7)) * 0.34;
        let start = vec2<f32>(qx, qy);
        let mdir = normalize(vec2<f32>(0.78, -0.46));
        let head = start + mdir * (mp * 0.55);
        let tail = head - mdir * 0.14;
        let seg = head - tail;
        let p_sky = vec2<f32>(dir.x / max(abs(dir.z) + 0.45, 0.45), h);
        let proj = clamp(dot(p_sky - tail, seg) / max(dot(seg, seg), 0.0001), 0.0, 1.0);
        let d_line = length(p_sky - (tail + seg * proj));
        let streak = exp(-d_line * 260.0) * pow(proj, 2.2) * sin(mp * 3.14159265);
        col += vec3<f32>(1.15, 1.02, 0.82) * streak * 1.35 * (1.0 - dawn) * min(star_density, 1.2);
    }

    // Sunset / dawn solar corona disk (driven by frame.sun_dir)
    let sun_dir = normalize(frame.sun_dir.xyz);
    let sun_amt = max(dot(dir, sun_dir), 0.0);
    col += mix(vec3<f32>(1.15, 0.58, 0.26), vec3<f32>(1.25, 0.88, 0.46), dawn) * pow(sun_amt, 7.0) * 0.52;
    col += vec3<f32>(2.1, 1.5, 0.95) * pow(sun_amt, 280.0) * 1.45;

    // Smooth circular pinpoint stars across 2 density layers (no square pixel stars!)
    if (h > 0.10 && star_density > 0.02) {
        let vis = smoothstep(0.10, 0.44, h) * (1.0 - dawn * 0.84) * star_density;
        // Layer 1: bright primary stars
        let p1 = dir.xz / (h + 0.28) * 62.0;
        let id1 = floor(p1);
        let f1 = fract(p1) - 0.5;
        let s1 = hash21(id1);
        if (s1 > 0.955) {
            let jit = vec2<f32>(hash21(id1 + 17.3) - 0.5, hash21(id1 + 43.7) - 0.5) * 0.6;
            let d1 = length(f1 - jit);
            let glow = smoothstep(0.14, 0.0, d1);
            let tw = 0.65 + 0.35 * sin(t * 2.2 + s1 * 190.0);
            let tint = mix(vec3<f32>(0.82, 0.90, 1.0), vec3<f32>(1.0, 0.88, 0.70), fract(s1 * 83.1));
            col += tint * glow * tw * vis * 1.15;
        }
        // Layer 2: faint distant pinpoint stars
        let p2 = dir.xz / (h + 0.22) * 115.0 + vec2<f32>(31.4, -19.2);
        let id2 = floor(p2);
        let f2 = fract(p2) - 0.5;
        let s2 = hash21(id2);
        if (s2 > 0.935) {
            let jit = vec2<f32>(hash21(id2 + 9.1) - 0.5, hash21(id2 + 67.9) - 0.5) * 0.65;
            let d2 = length(f2 - jit);
            let glow = smoothstep(0.16, 0.0, d2);
            col += vec3<f32>(0.86, 0.90, 0.98) * glow * vis * 0.55;
        }
    }

    // Crisp Crescent Moon silhouette (radiance capped near 1.08 so bloom doesn't wash out the cutout!)
    let moon_dir = normalize(vec3<f32>(0.24, 0.46, -0.86));
    let m_dot = dot(dir, moon_dir);
    let m_outer = smoothstep(0.9980, 0.9985, m_dot);
    let m_cut_dir = normalize(moon_dir + vec3<f32>(0.028, 0.018, 0.0));
    let m_cut = smoothstep(0.9978, 0.9984, dot(dir, m_cut_dir));
    let crescent = clamp(m_outer - m_cut, 0.0, 1.0);
    col = mix(col, vec3<f32>(1.08, 1.04, 0.92), crescent * (1.0 - dawn * 0.88) * clamp(star_density, 0.0, 1.0));
    col += vec3<f32>(0.20, 0.28, 0.44) * pow(max(m_dot, 0.0), 120.0) * 0.22 * (1.0 - dawn * 0.8) * clamp(star_density, 0.0, 1.0);

    // Upper wispy cirrus clouds
    if (h > 0.08 && cloud_cover > 0.01) {
        let cu = dir.xz / (h + 0.28) * 2.6 + vec2<f32>(t * 0.006, -t * 0.003);
        let cir = smoothstep(0.56, 0.88, fbm3(cu * vec2<f32>(1.8, 0.75))) * smoothstep(0.08, 0.3, h);
        let cir_col = mix(vec3<f32>(0.42, 0.38, 0.56), vec3<f32>(1.1, 0.78, 0.56), pow(sun_amt, 2.0) * 0.65);
        col = mix(col, cir_col, clamp(cir * 0.34 * cloud_cover, 0.0, 1.0));
    }

    // Lower volumetric-lit 5-octave billowy drifting cumulus twilight clouds with silver-lining scattering
    if (h > 0.02 && cloud_cover > 0.01) {
        let cuv = dir.xz / (h + 0.19) * 1.42 + vec2<f32>(t * 0.012, t * 0.004);
        let d1 = fbm5(cuv);
        let d2 = fbm3(cuv + sun_dir.xz * 0.16);
        let billow = smoothstep(0.45, 0.78, d1);
        let cloud_mask = billow * smoothstep(0.02, 0.18, h);
        let light_edge = clamp((d1 - d2) * 4.8 + 0.48, 0.0, 1.0);
        let silver = pow(sun_amt, 6.0) * (1.0 - smoothstep(0.55, 0.92, d1)) * 0.95;
        let cloud_dark = mix(vec3<f32>(0.08, 0.10, 0.21), vec3<f32>(0.36, 0.30, 0.40), dawn);
        let cloud_lit = mix(vec3<f32>(1.30, 0.72, 0.38), vec3<f32>(1.52, 1.15, 0.78), dawn);
        var cloud_col = mix(cloud_dark, cloud_lit, light_edge * (0.34 + 0.66 * pow(sun_amt, 1.5)));
        cloud_col += vec3<f32>(1.35, 0.88, 0.52) * silver;
        col = mix(col, cloud_col, clamp(cloud_mask * 0.84 * cloud_cover, 0.0, 1.0));
    }

    // Smooth atmospheric horizon haze tying sky & ocean seamlessly
    let haze = exp(-h * 7.5);
    col = mix(col, mix(frame.fog_color.rgb * 1.25, hor * 0.80, 0.55), haze * 0.72);

    return vec4<f32>(col, 1.0);
}
