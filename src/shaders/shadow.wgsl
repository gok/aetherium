struct FrameUniform {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    sky_color: vec4<f32>,
    ground_color: vec4<f32>,
    fog_color: vec4<f32>,
    params: vec4<f32>,
    pl_pos_range: array<vec4<f32>, 20>,
    pl_col_int: array<vec4<f32>, 20>,
};

struct ObjectUniform {
    model: mat4x4<f32>,
    base_color: vec4<f32>,
    emissive_color: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: FrameUniform;
@group(1) @binding(0) var<uniform> obj: ObjectUniform;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@vertex
fn vs_main(in: VsIn) -> @builtin(position) vec4<f32> {
    let wp = obj.model * vec4<f32>(in.pos, 1.0);
    return frame.light_view_proj * wp;
}

@vertex
fn vs_camera_depth(in: VsIn) -> @builtin(position) vec4<f32> {
    let wp = obj.model * vec4<f32>(in.pos, 1.0);
    return frame.view_proj * wp;
}
