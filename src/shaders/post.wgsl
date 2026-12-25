struct PostParams {
    dir_texel: vec4<f32>,  // xy = blur direction * texel_size, z = tight_bloom, w = exposure
    sun_screen: vec4<f32>, // xy = sun screen UV, z = sun_facing (0..1), w = wide_bloom
    extra: vec4<f32>,      // x = time, y = metalfx_active (0 or 1)
};

@group(0) @binding(0) var t_src: texture_2d<f32>;
@group(0) @binding(1) var s_src: sampler;
@group(0) @binding(2) var t_bloom: texture_2d<f32>;
@group(0) @binding(3) var<uniform> params: PostParams;
@group(0) @binding(4) var t_bloom_wide: texture_2d<f32>;
@group(0) @binding(5) var t_ssao: texture_2d<f32>;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) idx: u32) -> VsOut {
    let x = f32((idx << 1u) & 2u);
    let y = f32(idx & 2u);
    var out: VsOut;
    out.clip_pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

@fragment
fn fs_bright(in: VsOut) -> @location(0) vec4<f32> {
    let c = textureSample(t_src, s_src, in.uv).rgb;
    let luma = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let threshold = 1.08;
    let knee = 0.45;
    let soft = clamp(luma - threshold + knee, 0.0, 2.0 * knee);
    let contrib = max(luma - threshold, (soft * soft) / (4.0 * knee + 0.0001));
    let bloom = c * (contrib / max(luma, 0.0001));
    return vec4<f32>(min(bloom, vec3<f32>(4.5)), 1.0);
}

@fragment
fn fs_blur(in: VsOut) -> @location(0) vec4<f32> {
    let step = params.dir_texel.xy;
    var acc = textureSample(t_src, s_src, in.uv).rgb * 0.227027;
    acc += textureSample(t_src, s_src, in.uv + step * 1.384615).rgb * 0.316216;
    acc += textureSample(t_src, s_src, in.uv - step * 1.384615).rgb * 0.316216;
    acc += textureSample(t_src, s_src, in.uv + step * 3.230769).rgb * 0.070270;
    acc += textureSample(t_src, s_src, in.uv - step * 3.230769).rgb * 0.070270;
    return vec4<f32>(acc, 1.0);
}

@fragment
fn fs_steam_blit(in: VsOut) -> @location(0) vec4<f32> {
    return textureSample(t_src, s_src, in.uv);
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

@fragment
fn fs_mfx_blit(in: VsOut) -> @location(0) vec4<f32> {
    let s = textureSample(t_src, s_src, in.uv);
    return vec4<f32>(srgb_to_linear(clamp(s.rgb, vec3<f32>(0.0), vec3<f32>(1.0))), s.a);
}

fn pluma(c: vec3<f32>) -> f32 {
    let l = max(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0);
    return l / (1.0 + l);
}

// Fast HDR-safe perceptual 5-tap edge-directed FXAA (textureSampleLevel keeps early-out WGSL-legal)
fn sample_fxaa(uv: vec2<f32>, texel: vec2<f32>) -> vec3<f32> {
    let rgb_m = textureSampleLevel(t_src, s_src, uv, 0.0).rgb;
    let rgb_nw = textureSampleLevel(t_src, s_src, uv + vec2<f32>(-0.5, -0.5) * texel, 0.0).rgb;
    let rgb_ne = textureSampleLevel(t_src, s_src, uv + vec2<f32>( 0.5, -0.5) * texel, 0.0).rgb;
    let rgb_sw = textureSampleLevel(t_src, s_src, uv + vec2<f32>(-0.5,  0.5) * texel, 0.0).rgb;
    let rgb_se = textureSampleLevel(t_src, s_src, uv + vec2<f32>( 0.5,  0.5) * texel, 0.0).rgb;

    let l_m = pluma(rgb_m);
    let l_nw = pluma(rgb_nw);
    let l_ne = pluma(rgb_ne);
    let l_sw = pluma(rgb_sw);
    let l_se = pluma(rgb_se);

    let l_min = min(l_m, min(min(l_nw, l_ne), min(l_sw, l_se)));
    let l_max = max(l_m, max(max(l_nw, l_ne), max(l_sw, l_se)));
    if (l_max - l_min < max(0.0312, l_max * 0.125)) {
        return rgb_m;
    }

    let dir_x = -((l_nw + l_ne) - (l_sw + l_se));
    let dir_y =  ((l_nw + l_sw) - (l_ne + l_se));
    let dir_reduce = max((l_nw + l_ne + l_sw + l_se) * 0.03125, 1.0 / 128.0);
    let rcp_dir_min = 1.0 / (min(abs(dir_x), abs(dir_y)) + dir_reduce);
    let dir = clamp(vec2<f32>(dir_x, dir_y) * rcp_dir_min, vec2<f32>(-8.0), vec2<f32>(8.0)) * texel;

    let rgb_a = 0.5 * (
        textureSampleLevel(t_src, s_src, clamp(uv + dir * (1.0 / 3.0 - 0.5), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb +
        textureSampleLevel(t_src, s_src, clamp(uv + dir * (2.0 / 3.0 - 0.5), vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb
    );
    let rgb_b = 0.5 * rgb_a + 0.25 * (
        textureSampleLevel(t_src, s_src, clamp(uv + dir * -0.5, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb +
        textureSampleLevel(t_src, s_src, clamp(uv + dir *  0.5, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb
    );
    let l_b = pluma(rgb_b);
    return select(rgb_b, rgb_a, l_b < l_min || l_b > l_max);
}

fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_composite(in: VsOut) -> @location(0) vec4<f32> {
    let vc = in.uv - vec2<f32>(0.5);
    // Run FXAA at internal resolution so MetalFX Spatial Scaling receives clean, alias-free edges
    let texel = params.dir_texel.xy;
    var scene = sample_fxaa(in.uv, texel);
    let ca_r2 = max(dot(vc, vc) - 0.09, 0.0);
    let ca = ca_r2 * 0.0022;
    let scene_r = textureSampleLevel(t_src, s_src, clamp(in.uv + vc * ca, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).r;
    let scene_b = textureSampleLevel(t_src, s_src, clamp(in.uv - vc * ca, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).b;
    let ca_w = smoothstep(0.0, 0.00025, ca);
    scene.r = mix(scene.r, scene_r, ca_w);
    scene.b = mix(scene.b, scene_b, ca_w);

    // Apply half-res bilateral SSAO gently to non-emissive geometry (never dims lamps, stars, or sky)
    let ao = textureSample(t_ssao, s_src, in.uv).r;
    let scene_luma = dot(scene, vec3<f32>(0.2126, 0.7152, 0.0722));
    scene *= mix(1.0, ao, smoothstep(1.45, 0.28, scene_luma) * 0.74);

    let bloom_tight = textureSample(t_bloom, s_src, in.uv).rgb;
    let bloom_wide = textureSample(t_bloom_wide, s_src, in.uv).rgb;

    // Subtle anamorphic horizontal lens glare streak (uniform control flow)
    let ana_l1 = textureSample(t_bloom_wide, s_src, clamp(in.uv - vec2<f32>(0.018, 0.0), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    let ana_r1 = textureSample(t_bloom_wide, s_src, clamp(in.uv + vec2<f32>(0.018, 0.0), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    let ana_l2 = textureSample(t_bloom_wide, s_src, clamp(in.uv - vec2<f32>(0.042, 0.0), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    let ana_r2 = textureSample(t_bloom_wide, s_src, clamp(in.uv + vec2<f32>(0.042, 0.0), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    let anamorphic = (ana_l1 + ana_r1) * 0.32 + (ana_l2 + ana_r2) * 0.18;

    // 2-octave pyramidal bloom (tight crisp glow + wide atmospheric halo + subtle horizontal streak)
    var hdr = scene + bloom_tight * params.dir_texel.z + bloom_wide * params.sun_screen.w
        + anamorphic * vec3<f32>(1.0, 0.84, 0.56) * (0.08 * params.sun_screen.w);

    // Subtle radial crepuscular sun god-rays when looking toward the setting sun
    let sun_fac = params.sun_screen.z;
    if (sun_fac > 0.02) {
        let delta = (params.sun_screen.xy - in.uv) * (0.48 / 8.0);
        var ray_uv = in.uv;
        var rays = vec3<f32>(0.0);
        var decay = 1.0;
        for (var i: i32 = 0; i < 8; i = i + 1) {
            ray_uv += delta;
            rays += textureSample(t_bloom_wide, s_src, clamp(ray_uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * decay;
            decay *= 0.84;
        }
        hdr += rays * vec3<f32>(1.0, 0.78, 0.48) * 0.048 * sun_fac;
    }

    // AgX-inspired highlight desaturation roll-off (keeps fires/lamps/sunsets photographic instead of neon)
    var exposed = hdr * params.dir_texel.w;
    let hl_luma = dot(exposed, vec3<f32>(0.2126, 0.7152, 0.0722));
    let desat = smoothstep(1.15, 4.2, hl_luma) * 0.42;
    exposed = mix(exposed, vec3<f32>(hl_luma), desat);
    var mapped = aces_tonemap(exposed);

    // Subtle filmic split-tone grading (cool indigo shadows, warm gold highlights)
    let lum = dot(mapped, vec3<f32>(0.2126, 0.7152, 0.0722));
    let cool_sh = vec3<f32>(0.96, 0.98, 1.04);
    let warm_hi = vec3<f32>(1.04, 1.01, 0.95);
    mapped *= mix(cool_sh, warm_hi, smoothstep(0.18, 0.82, lum));

    // Gentle warm Victorian vignette + subtle S-curve micro-contrast + animated film grain
    let vig = 1.0 - smoothstep(0.38, 0.86, length(vc)) * 0.30;
    mapped *= vig;
    let s_curve = mapped * mapped * (3.0 - 2.0 * mapped);
    mapped = mix(mapped, s_curve, 0.14);
    if (params.extra.y < 0.5) {
        let gt = fract(params.extra.x * 37.0);
        let grain_n = fract(sin(dot(in.clip_pos.xy + vec2<f32>(gt * 173.3, gt * 97.1), vec2<f32>(12.9898, 78.233))) * 43758.5453) - 0.5;
        let grain_w = (1.0 - smoothstep(0.05, 0.92, lum) * 0.65) * 0.0085;
        mapped += vec3<f32>(grain_n * grain_w);
    }

    return vec4<f32>(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
