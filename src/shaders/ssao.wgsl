struct SsaoParams {
    texel_aspect_tan: vec4<f32>, // fs_ssao: [1/w, 1/h, aspect, tan(fov_y/2)] | blur: [step_x, step_y, 0, 0]
    near_far_dir: vec4<f32>,     // [near, far, 0, 0]
};

@group(0) @binding(0) var t_depth: texture_depth_2d;
@group(0) @binding(1) var<uniform> params: SsaoParams;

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

fn ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

fn load_depth_uv(uv: vec2<f32>, dims: vec2<i32>) -> f32 {
    let c = vec2<i32>(clamp(floor(uv * vec2<f32>(dims)), vec2<f32>(0.0), vec2<f32>(dims - vec2<i32>(1))));
    return textureLoad(t_depth, c, 0);
}

fn linearize_z(d: f32, near_z: f32, far_z: f32) -> f32 {
    return (near_z * far_z) / max(far_z - d * (far_z - near_z), 0.0001);
}

fn reconstruct_view_pos(uv: vec2<f32>, d: f32) -> vec3<f32> {
    let z = linearize_z(d, params.near_far_dir.x, params.near_far_dir.y);
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let aspect = params.texel_aspect_tan.z;
    let tan_h = params.texel_aspect_tan.w;
    return vec3<f32>(ndc.x * z * aspect * tan_h, ndc.y * z * tan_h, -z);
}

@fragment
fn fs_ssao(in: VsOut) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(t_depth));
    let near_z = params.near_far_dir.x;
    let far_z = params.near_far_dir.y;
    let aspect = params.texel_aspect_tan.z;
    let tan_h = params.texel_aspect_tan.w;

    let d_c = load_depth_uv(in.uv, dims);
    if (d_c >= 0.9998) {
        return vec4<f32>(1.0, 1.0, 0.0, 1.0);
    }

    let p = reconstruct_view_pos(in.uv, d_c);
    let z = -p.z;

    // Edge-preserving view-space normal from 4 neighboring depth taps (avoids dark silhouette halos)
    let dx = vec2<f32>(params.texel_aspect_tan.x, 0.0);
    let dy = vec2<f32>(0.0, params.texel_aspect_tan.y);
    let pr = reconstruct_view_pos(in.uv + dx, load_depth_uv(in.uv + dx, dims));
    let pl = reconstruct_view_pos(in.uv - dx, load_depth_uv(in.uv - dx, dims));
    let pu = reconstruct_view_pos(in.uv - dy, load_depth_uv(in.uv - dy, dims));
    let pd = reconstruct_view_pos(in.uv + dy, load_depth_uv(in.uv + dy, dims));

    let dpx = select(p - pl, pr - p, abs(pr.z - p.z) < abs(p.z - pl.z));
    let dpy = select(p - pd, pu - p, abs(pu.z - p.z) < abs(p.z - pd.z));
    var n = normalize(cross(dpx, dpy));
    if (n.z < 0.0) {
        n = -n;
    }

    // 8 Interleaved Gradient Noise-rotated spiral taps
    let radius_w = 0.72;
    let uv_rad = clamp(radius_w / max(z * tan_h, 0.05), 0.002, 0.055);
    let rot_a = ign(in.clip_pos.xy) * 6.2831853;
    let golden = 2.39996323;

    var occ = 0.0;
    for (var i: i32 = 0; i < 8; i = i + 1) {
        let fi = (f32(i) + 0.5) / 8.0;
        let ang = rot_a + f32(i) * golden;
        let r = sqrt(fi) * uv_rad;
        let suv = in.uv + vec2<f32>(cos(ang) * r / max(aspect, 0.2), sin(ang) * r);
        if (suv.x <= 0.0 || suv.x >= 1.0 || suv.y <= 0.0 || suv.y >= 1.0) {
            continue;
        }
        let sd = load_depth_uv(suv, dims);
        if (sd >= 0.9998) {
            continue;
        }
        let q = reconstruct_view_pos(suv, sd);
        let diff = q - p;
        let dist = length(diff);
        if (dist > 0.001) {
            let nd = max(dot(n, diff / dist) - 0.08, 0.0);
            let falloff = smoothstep(radius_w * 1.45, radius_w * 0.14, dist);
            occ += nd * falloff;
        }
    }

    let ao = clamp(1.0 - (occ / 8.0) * 1.75, 0.18, 1.0);
    return vec4<f32>(ao, clamp(z / far_z, 0.0, 1.0), 0.0, 1.0);
}

@group(0) @binding(0) var t_ssao_in: texture_2d<f32>;
@group(0) @binding(1) var s_lin: sampler;
@group(0) @binding(2) var<uniform> blur_params: SsaoParams;

@fragment
fn fs_ssao_blur(in: VsOut) -> @location(0) vec4<f32> {
    let step = blur_params.texel_aspect_tan.xy;
    let center = textureSample(t_ssao_in, s_lin, in.uv);
    let cz = center.g;
    var ao_sum = center.r * 0.227027;
    var w_sum = 0.227027;

    let weights = array<f32, 4>(0.316216, 0.316216, 0.070270, 0.070270);
    let offs = array<f32, 4>(1.25, -1.25, 2.5, -2.5);
    for (var i: i32 = 0; i < 4; i = i + 1) {
        let s = textureSample(t_ssao_in, s_lin, clamp(in.uv + step * offs[i], vec2<f32>(0.0), vec2<f32>(1.0)));
        let dw = exp(-abs(s.g - cz) * 160.0);
        let w = weights[i] * dw;
        ao_sum += s.r * w;
        w_sum += w;
    }

    return vec4<f32>(ao_sum / max(w_sum, 0.0001), cz, 0.0, 1.0);
}
