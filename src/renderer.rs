use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;

use crate::geometry::{self, MeshData, Vertex};
use crate::textures::{build_mipmaps, build_mipmaps_alpha_coverage, generate_texture_set, TexId};

pub const MAX_DRAWS: usize = 4096;
pub const SHADOW_SIZE: u32 = 1536;
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct FrameUniform {
    pub view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub sky_color: [f32; 4],
    pub ground_color: [f32; 4],
    pub fog_color: [f32; 4],
    pub params: [f32; 4], // x=time, y=dawn, z=fog_density, w=exposure
    pub pl_pos_range: [[f32; 4]; 20],
    pub pl_col_int: [[f32; 4]; 20],
    pub biome_sky_top: [f32; 4],       // rgb = zenith, w = star_density (0=day, 1=twilight, 2=space)
    pub biome_sky_mid: [f32; 4],       // rgb = mid sky, w = cloud_cover
    pub biome_sky_hor: [f32; 4],       // rgb = horizon, w = aurora_enabled (0=off, 1=on)
    pub biome_water_deep: [f32; 4],    // rgb = deep water, w = snow_cover (0=none, 1=winter)
    pub biome_water_shallow: [f32; 4], // rgb = shallow water, w = wet_shore
    pub biome_terrain_rock: [f32; 4],  // rgb = cliff rock tint, w = sand_tint_mix (0=winter turf, 1=desert sand)
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ObjectUniform {
    pub model: [[f32; 4]; 4],
    pub base_color: [f32; 4],
    pub emissive_color: [f32; 4],
    pub params: [f32; 4], // x=metallic, y=roughness, z=uv_scale, w=flags (1=unlit, 2=terrain)
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct PostParams {
    dir_texel: [f32; 4],  // xy = dir * texel, z = tight_bloom, w = exposure
    sun_screen: [f32; 4], // xy = sun screen UV, z = sun_facing, w = wide_bloom
    extra: [f32; 4],      // x = time
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct SsaoParams {
    texel_aspect_tan: [f32; 4],
    near_far_dir: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum MeshId {
    Box = 0,
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Octahedron,
    Torus,
    TorusHalf,
    Gear16,
    Gear12,
    Terrain,
    Ocean,
    SkySphere,
    ConduitFoundry,
    ConduitConservatory,
    ConduitObservatory,
    Disc,
    Boulder,
    Catenary,
    PineCanopy,
    SeaStack,
    Barrel,
    OpenCone,
    CylinderHi,
    TorusHi,
    Snowfield,
    SphereLo,
    TreeLightCord,
    TreeLightBulbs,
    SpruceTrunk,
    SpruceFoliage,
    SpruceNeedles,
    SpruceNeedlesMid,
    SpruceNeedlesLo,
}

impl MeshId {
    pub const COUNT: usize = 34;
}

pub struct DrawCmd {
    pub mesh: MeshId,
    pub tex: TexId,
    pub model: Mat4,
    pub base_color: Vec4,
    pub emissive_color: Vec4, // rgb + intensity in w
    pub metallic: f32,
    pub roughness: f32,
    pub uv_scale: f32,
    pub flags: f32, // 0=PBR, 1=unlit, 2=terrain cliff/shore blend
    pub translucent: bool,
    pub cast_shadow: bool,
}

impl DrawCmd {
    pub fn opaque(mesh: MeshId, tex: TexId, model: Mat4) -> Self {
        Self {
            mesh,
            tex,
            model,
            base_color: Vec4::ONE,
            emissive_color: Vec4::ZERO,
            metallic: 0.1,
            roughness: 0.72,
            uv_scale: 1.0,
            flags: 0.0,
            translucent: false,
            cast_shadow: true,
        }
    }

    pub fn color(mut self, r: f32, g: f32, b: f32, a: f32) -> Self {
        self.base_color = Vec4::new(r, g, b, a);
        self
    }

    pub fn emissive(mut self, r: f32, g: f32, b: f32, intensity: f32) -> Self {
        self.emissive_color = Vec4::new(r, g, b, intensity);
        self
    }

    pub fn pbr(mut self, metallic: f32, roughness: f32) -> Self {
        self.metallic = metallic;
        self.roughness = roughness;
        self
    }

    pub fn uv_scale(mut self, s: f32) -> Self {
        self.uv_scale = s;
        self
    }

    pub fn unlit(mut self) -> Self {
        self.flags = 1.0;
        self.cast_shadow = false;
        self
    }

    pub fn terrain(mut self) -> Self {
        self.flags = 2.0;
        self.cast_shadow = true;
        self
    }

    pub fn triplanar(mut self) -> Self {
        self.flags = 3.0;
        self
    }

    pub fn no_shadow(mut self) -> Self {
        self.cast_shadow = false;
        self
    }

    pub fn translucent(mut self) -> Self {
        self.translucent = true;
        self.cast_shadow = false;
        self
    }

    pub fn volumetric(mut self) -> Self {
        self.flags = 4.0;
        self.translucent = true;
        self.cast_shadow = false;
        self
    }

    pub fn lightning(mut self) -> Self {
        self.flags = 6.0;
        self.translucent = true;
        self.cast_shadow = false;
        self
    }

    pub fn vent_shaft(mut self, half_width: f32, phase: f32) -> Self {
        self.flags = 7.0;
        self.uv_scale = half_width;
        self.metallic = phase;
        self.cast_shadow = false;
        self
    }

    pub fn snowfield(cam_pos: Vec3) -> Self {
        Self {
            mesh: MeshId::Snowfield,
            tex: TexId::White,
            model: Mat4::from_translation(cam_pos),
            base_color: Vec4::ONE,
            emissive_color: Vec4::ZERO,
            metallic: 0.0,
            roughness: 1.0,
            uv_scale: 1.0,
            flags: 8.0,
            translucent: true,
            cast_shadow: false,
        }
    }

    pub fn light_string(mut self, phase: f32) -> Self {
        self.flags = 9.0;
        self.metallic = phase;
        self.cast_shadow = false;
        self
    }

    pub fn foliage(mut self) -> Self {
        self.flags = 10.0;
        self
    }

    pub fn needle_hair(mut self) -> Self {
        self.flags = 11.0;
        self.cast_shadow = false;
        self
    }

    pub fn tree_sway(mut self) -> Self {
        self.flags = -1.0;
        self
    }

    pub fn steam(
        pos: Vec3,
        width: f32,
        height: f32,
        spin: f32,
        jet_axis: Vec3,
        jet_stretch: f32,
        age: f32,
        seed: f32,
        density: f32,
    ) -> Self {
        Self {
            mesh: MeshId::Plane,
            tex: TexId::White,
            model: Mat4::from_cols(
                Vec4::new(width, height, spin, 0.0),
                Vec4::new(jet_axis.x, jet_axis.y, jet_axis.z, jet_stretch),
                Vec4::Z,
                pos.extend(1.0),
            ),
            base_color: Vec4::ONE,
            emissive_color: Vec4::ZERO,
            metallic: age,
            roughness: seed,
            uv_scale: density,
            flags: 5.0,
            translucent: true,
            cast_shadow: false,
        }
    }
}

struct GpuMesh {
    vb: wgpu::Buffer,
    ib: wgpu::Buffer,
    index_count: u32,
    bound_center: Vec3,
    bound_radius: f32,
}

struct GpuTexture {
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
}

struct PostTargets {
    display_size: (u32, u32),
    size: (u32, u32),
    bloom_size: (u32, u32),
    wide_size: (u32, u32),
    msaa_color_view: Option<wgpu::TextureView>,
    hdr_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    steam_view: wgpu::TextureView,
    ssao_a_view: wgpu::TextureView,
    ssao_b_view: wgpu::TextureView,
    bloom_a_view: wgpu::TextureView,
    bloom_b_view: wgpu::TextureView,
    bloom_c_view: wgpu::TextureView,
    bloom_d_view: wgpu::TextureView,
    bg_ssao: wgpu::BindGroup,
    bg_ssao_blur_h: wgpu::BindGroup,
    bg_ssao_blur_v: wgpu::BindGroup,
    bg_steam_blit: wgpu::BindGroup,
    bg_bright: wgpu::BindGroup,
    bg_blur_h: wgpu::BindGroup,
    bg_blur_v: wgpu::BindGroup,
    bg_wide_h1: wgpu::BindGroup,
    bg_wide_v: wgpu::BindGroup,
    bg_wide_h2: wgpu::BindGroup,
    bg_composite: wgpu::BindGroup,
}

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface_format: wgpu::TextureFormat,
    pub backend_name: String,
    pub adapter_name: String,
    pub hdr_format: wgpu::TextureFormat,
    pub msaa_samples: u32,

    shadow_pipeline: wgpu::RenderPipeline,
    shadow_foliage_pipeline: wgpu::RenderPipeline,
    ssao_pipeline: wgpu::RenderPipeline,
    ssao_blur_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    world_pipeline: wgpu::RenderPipeline,
    needle_hair_pipeline: wgpu::RenderPipeline,
    foliage_pipeline: wgpu::RenderPipeline,
    water_pipeline: wgpu::RenderPipeline,
    translucent_pipeline: wgpu::RenderPipeline,
    lightning_pipeline: wgpu::RenderPipeline,
    steam_pipeline: wgpu::RenderPipeline,
    steam_blit_pipeline: wgpu::RenderPipeline,
    bright_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,

    frame_buf: wgpu::Buffer,
    frame_only_bg: wgpu::BindGroup,
    world_frame_bg: wgpu::BindGroup,
    obj_buf: wgpu::Buffer,
    inst_buf: wgpu::Buffer,
    obj_bg: wgpu::BindGroup,
    obj_stride: usize,
    obj_staging: Vec<u8>,
    inst_staging: Vec<u32>,

    ssao_bgl: wgpu::BindGroupLayout,
    ssao_blur_bgl: wgpu::BindGroupLayout,
    post_bgl: wgpu::BindGroupLayout,
    post_sampler: wgpu::Sampler,
    ssao_buf: wgpu::Buffer,
    ssao_blur_h_buf: wgpu::Buffer,
    ssao_blur_v_buf: wgpu::Buffer,
    post_buf_bright: wgpu::Buffer,
    post_buf_blur_h: wgpu::Buffer,
    post_buf_blur_v: wgpu::Buffer,
    post_buf_wide_h: wgpu::Buffer,
    post_buf_wide_v: wgpu::Buffer,
    post_buf_comp: wgpu::Buffer,

    shadow_view: wgpu::TextureView,
    _shadow_tex: wgpu::Texture,

    meshes: Vec<GpuMesh>,
    textures: Vec<GpuTexture>,

    shadow_indices: Vec<usize>,
    shadow_foliage_indices: Vec<usize>,
    opaque_indices: Vec<usize>,
    needle_hair_indices: Vec<usize>,
    foliage_indices: Vec<usize>,
    trans_indices: Vec<usize>,
    lightning_indices: Vec<usize>,
    steam_indices: Vec<usize>,
    pub last_frame_stats: (usize, usize, usize, usize, usize), // total, shadow, opaque, trans, steam

    targets: PostTargets,
}

fn extract_frustum_planes(vp: Mat4) -> [Vec4; 6] {
    let r0 = vp.row(0);
    let r1 = vp.row(1);
    let r2 = vp.row(2);
    let r3 = vp.row(3);
    let raw = [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2];
    let mut out = [Vec4::ZERO; 6];
    for i in 0..6 {
        let len = raw[i].truncate().length().max(0.0001);
        out[i] = raw[i] / len;
    }
    out
}

fn sphere_in_frustum(planes: &[Vec4; 6], center: Vec3, radius: f32) -> bool {
    let margin = -radius - 0.5;
    for p in planes {
        if p.truncate().dot(center) + p.w < margin {
            return false;
        }
    }
    true
}

fn upload_mesh(device: &wgpu::Device, data: &MeshData) -> GpuMesh {
    let vb = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("mesh-vb"),
        contents: bytemuck::cast_slice(&data.vertices),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let ib = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("mesh-ib"),
        contents: bytemuck::cast_slice(&data.indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    let (bound_center, bound_radius) = if data.vertices.is_empty() {
        (Vec3::ZERO, 1.0)
    } else {
        let mut vmin = Vec3::splat(f32::INFINITY);
        let mut vmax = Vec3::splat(f32::NEG_INFINITY);
        for v in &data.vertices {
            let p = Vec3::from_array(v.position);
            vmin = vmin.min(p);
            vmax = vmax.max(p);
        }
        let center = (vmin + vmax) * 0.5;
        let mut r2 = 0.0_f32;
        for v in &data.vertices {
            let p = Vec3::from_array(v.position);
            r2 = r2.max(p.distance_squared(center));
        }
        (center, r2.sqrt())
    };
    GpuMesh {
        vb,
        ib,
        index_count: data.indices.len() as u32,
        bound_center,
        bound_radius,
    }
}

fn create_post_targets(
    device: &wgpu::Device,
    ssao_bgl: &wgpu::BindGroupLayout,
    ssao_blur_bgl: &wgpu::BindGroupLayout,
    post_bgl: &wgpu::BindGroupLayout,
    post_sampler: &wgpu::Sampler,
    hdr_format: wgpu::TextureFormat,
    msaa_samples: u32,
    ssao_buf: &wgpu::Buffer,
    ssao_blur_h_buf: &wgpu::Buffer,
    ssao_blur_v_buf: &wgpu::Buffer,
    buf_bright: &wgpu::Buffer,
    buf_blur_h: &wgpu::Buffer,
    buf_blur_v: &wgpu::Buffer,
    buf_wide_h: &wgpu::Buffer,
    buf_wide_v: &wgpu::Buffer,
    buf_comp: &wgpu::Buffer,
    width: u32,
    height: u32,
) -> PostTargets {
    let dw = width.max(1);
    let dh = height.max(1);
    let max_d = dw.max(dh);
    let (w, h) = if max_d > 1920 {
        let s = 1920.0 / max_d as f32;
        (((dw as f32 * s).round() as u32).max(1), ((dh as f32 * s).round() as u32).max(1))
    } else {
        (dw, dh)
    };
    let bw = (w / 2).max(1);
    let bh = (h / 2).max(1);
    let qw = (w / 4).max(1);
    let qh = (h / 4).max(1);

    let msaa_color_view = if msaa_samples > 1 {
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("msaa-color"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: msaa_samples,
            dimension: wgpu::TextureDimension::D2,
            format: hdr_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        Some(tex.create_view(&wgpu::TextureViewDescriptor::default()))
    } else {
        None
    };

    let hdr_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("hdr-color"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: hdr_format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let hdr_view = hdr_tex.create_view(&wgpu::TextureViewDescriptor::default());

    let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("scene-depth"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: msaa_samples,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let depth_view = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());

    let mk_bloom = |label: &str, tw: u32, th: u32| {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: tw, height: th, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: hdr_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        t.create_view(&wgpu::TextureViewDescriptor::default())
    };
    let steam_view = mk_bloom("steam-half", bw, bh);
    let ssao_a_view = mk_bloom("ssao-a", bw, bh);
    let ssao_b_view = mk_bloom("ssao-b", bw, bh);
    let bloom_a_view = mk_bloom("bloom-a", bw, bh);
    let bloom_b_view = mk_bloom("bloom-b", bw, bh);
    let bloom_c_view = mk_bloom("bloom-c", qw, qh);
    let bloom_d_view = mk_bloom("bloom-d", qw, qh);

    let bg_ssao = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ssao-bg"),
        layout: ssao_bgl,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&depth_view) },
            wgpu::BindGroupEntry { binding: 1, resource: ssao_buf.as_entire_binding() },
        ],
    });
    let mk_ssao_blur = |label: &str, src: &wgpu::TextureView, buf: &wgpu::Buffer| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: ssao_blur_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(src) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(post_sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: buf.as_entire_binding() },
            ],
        })
    };
    let bg_ssao_blur_h = mk_ssao_blur("ssao-blur-h", &ssao_a_view, ssao_blur_h_buf);
    let bg_ssao_blur_v = mk_ssao_blur("ssao-blur-v", &ssao_b_view, ssao_blur_v_buf);

    let mk_bg = |label: &str, src: &wgpu::TextureView, blm: &wgpu::TextureView, wide: &wgpu::TextureView, ao: &wgpu::TextureView, buf: &wgpu::Buffer| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: post_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(src) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(post_sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(blm) },
                wgpu::BindGroupEntry { binding: 3, resource: buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(wide) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::TextureView(ao) },
            ],
        })
    };

    let bg_steam_blit = mk_bg("post-bg-steam-blit", &steam_view, &bloom_a_view, &bloom_c_view, &ssao_a_view, buf_comp);
    let bg_bright = mk_bg("post-bg-bright", &hdr_view, &bloom_b_view, &bloom_d_view, &bloom_d_view, buf_bright);
    let bg_blur_h = mk_bg("post-bg-blur-h", &bloom_a_view, &hdr_view, &bloom_d_view, &bloom_d_view, buf_blur_h);
    let bg_blur_v = mk_bg("post-bg-blur-v", &bloom_b_view, &hdr_view, &bloom_d_view, &bloom_d_view, buf_blur_v);
    let bg_wide_h1 = mk_bg("post-bg-wide-h1", &bloom_a_view, &hdr_view, &bloom_d_view, &ssao_a_view, buf_wide_h);
    let bg_wide_v = mk_bg("post-bg-wide-v", &bloom_c_view, &hdr_view, &bloom_b_view, &ssao_a_view, buf_wide_v);
    let bg_wide_h2 = mk_bg("post-bg-wide-h2", &bloom_d_view, &hdr_view, &bloom_b_view, &ssao_a_view, buf_wide_h);
    let bg_composite = mk_bg("post-bg-composite", &hdr_view, &bloom_a_view, &bloom_c_view, &ssao_a_view, buf_comp);

    PostTargets {
        display_size: (dw, dh),
        size: (w, h),
        bloom_size: (bw, bh),
        wide_size: (qw, qh),
        msaa_color_view,
        hdr_view,
        depth_view,
        steam_view,
        ssao_a_view,
        ssao_b_view,
        bloom_a_view,
        bloom_b_view,
        bloom_c_view,
        bloom_d_view,
        bg_ssao,
        bg_ssao_blur_h,
        bg_ssao_blur_v,
        bg_steam_blit,
        bg_bright,
        bg_blur_h,
        bg_blur_v,
        bg_wide_h1,
        bg_wide_v,
        bg_wide_h2,
        bg_composite,
    }
}

fn build_all_meshes(device: &wgpu::Device) -> Vec<GpuMesh> {
    let foundry_pts = [
        Vec3::new(-28.0, 4.35, 6.18),
        Vec3::new(-10.2, 4.35, 6.18),
        Vec3::new(-6.8, 4.35, 4.2),
        Vec3::new(-3.2, 4.45, 1.5),
    ];
    let conservatory_pts = [
        Vec3::new(28.0, 4.35, 6.18),
        Vec3::new(10.2, 4.35, 6.18),
        Vec3::new(6.8, 4.35, 4.2),
        Vec3::new(3.2, 4.45, 1.5),
    ];
    let observatory_pts = [
        Vec3::new(-18.8, 6.85, -18.8),
        Vec3::new(-18.4, 6.68, -14.2),
        Vec3::new(-14.4, 5.42, -10.0),
        Vec3::new(-10.8, 4.35, -6.2),
        Vec3::new(-6.8, 4.32, -4.4),
        Vec3::new(-2.0, 4.45, -2.8),
    ];

    let (tree_cord, tree_bulbs) = geometry::make_tree_light_garland();
    let (spruce_trunk, spruce_foliage, spruce_needles, spruce_needles_mid, spruce_needles_lo) = geometry::make_spruce_tree();
    let datas = [
        geometry::make_box(),
        geometry::make_plane(),
        geometry::make_cylinder(28, 0.5, 0.5),
        geometry::make_cylinder(32, 0.0, 0.5),
        geometry::make_sphere(18, 28),
        geometry::make_sphere(2, 4),
        geometry::make_torus(1.0, 0.08, 40, 12, std::f32::consts::TAU),
        geometry::make_arch_torus(1.0, 0.036, 36, 12),
        geometry::make_toothed_gear(1.0, 0.14, 16),
        geometry::make_toothed_gear(1.0, 0.14, 12),
        geometry::make_terrain_mesh(140.0, 110),
        geometry::make_ocean_mesh(380.0, 110),
        geometry::make_sphere(20, 32),
        geometry::make_tube_polyline(&foundry_pts, 0.16, 16),
        geometry::make_tube_polyline(&conservatory_pts, 0.16, 16),
        geometry::make_tube_polyline(&observatory_pts, 0.16, 16),
        geometry::make_disc(48),
        geometry::make_boulder(42),
        geometry::make_catenary(0.14, 0.015, 24),
        geometry::make_pine_canopy(7),
        geometry::make_sea_stack(17),
        geometry::make_barrel(),
        geometry::make_open_cone(32),
        geometry::make_cylinder(64, 0.5, 0.5),
        geometry::make_torus(1.0, 0.08, 56, 16, std::f32::consts::TAU),
        geometry::make_snowfield(750),
        geometry::make_sphere(8, 12),
        tree_cord,
        tree_bulbs,
        spruce_trunk,
        spruce_foliage,
        spruce_needles,
        spruce_needles_mid,
        spruce_needles_lo,
    ];
    assert_eq!(datas.len(), MeshId::COUNT);
    datas.iter().map(|d| upload_mesh(device, d)).collect()
}

impl Renderer {
    pub fn preferred_backends() -> wgpu::Backends {
        #[cfg(target_os = "macos")]
        {
            wgpu::Backends::METAL
        }
        #[cfg(all(not(target_os = "macos"), not(target_arch = "wasm32")))]
        {
            wgpu::Backends::PRIMARY
        }
        #[cfg(target_arch = "wasm32")]
        {
            wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL
        }
    }

    pub async fn request_adapter_for(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<wgpu::Adapter, String> {
        instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: surface,
                force_fallback_adapter: false,
            })
            .await
            .ok_or_else(|| "No compatible GPU adapter found (Metal / WebGPU / WebGL)".to_string())
    }

    pub async fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        adapter: &wgpu::Adapter,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let info = adapter.get_info();
        let backend_name = format!("{:?}", info.backend);
        let adapter_name = info.name;

        // Detect HDR render target & 4x MSAA support cleanly
        let f16_feats = adapter.get_texture_format_features(wgpu::TextureFormat::Rgba16Float);
        let can_f16 = f16_feats.allowed_usages.contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
            && f16_feats.flags.contains(wgpu::TextureFormatFeatureFlags::FILTERABLE);
        let hdr_format = if can_f16 { wgpu::TextureFormat::Rgba16Float } else { wgpu::TextureFormat::Rgba8Unorm };
        // 1x HDR + fast perceptual HDR-safe FXAA avoids 4x MSAA tile spills & resolve stalls on Apple M1
        let msaa_samples = 1u32;

        log::info!(
            "AETHERIUM GPU initialized: {} ({}) | HDR={:?} MSAA={}x",
            adapter_name, backend_name, hdr_format, msaa_samples
        );

        // Bind group layouts
        let frame_only_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame-only-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let world_frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("world-frame-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Depth,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });

        let obj_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("obj-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tex-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
            ],
        });

        let post_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
            ],
        });

        let ssao_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ssao-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Depth,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let ssao_blur_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ssao-blur-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        // Shadow map texture + comparison sampler
        let shadow_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sun-shadow-map"),
            size: wgpu::Extent3d { width: SHADOW_SIZE, height: SHADOW_SIZE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_view = shadow_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow-cmp"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("trilinear-aniso"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            anisotropy_clamp: if info.backend == wgpu::Backend::Gl { 1 } else { 4 },
            ..Default::default()
        });
        let post_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("post-clamp"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        // Uniform buffers
        let frame_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame-ubo"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_only_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame-only-bg"),
            layout: &frame_only_bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: frame_buf.as_entire_binding() }],
        });
        let world_frame_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("world-frame-bg"),
            layout: &world_frame_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: frame_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&shadow_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&shadow_sampler) },
            ],
        });

        let obj_stride = std::mem::size_of::<ObjectUniform>();
        let obj_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("obj-ssbo"),
            size: (obj_stride * MAX_DRAWS) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let inst_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("inst-ssbo"),
            size: (MAX_DRAWS * 3 * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let obj_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("obj-bg"),
            layout: &obj_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: obj_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: inst_buf.as_entire_binding() },
            ],
        });

        let mk_post_buf = |label: &str| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::bytes_of(&PostParams {
                    dir_texel: [0.0, 0.0, 0.28, 1.04],
                    sun_screen: [0.5, 0.5, 0.0, 0.34],
                    extra: [0.0; 4],
                }),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        };
        let mk_ssao_buf = |label: &str| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::bytes_of(&SsaoParams {
                    texel_aspect_tan: [1.0 / width.max(1) as f32, 1.0 / height.max(1) as f32, 1.6, 0.6],
                    near_far_dir: [0.15, 340.0, 0.0, 0.0],
                }),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        };
        let ssao_buf = mk_ssao_buf("ssao-ubo");
        let ssao_blur_h_buf = mk_ssao_buf("ssao-blur-h-ubo");
        let ssao_blur_v_buf = mk_ssao_buf("ssao-blur-v-ubo");

        let post_buf_bright = mk_post_buf("post-bright-ubo");
        let post_buf_blur_h = mk_post_buf("post-blur-h-ubo");
        let post_buf_blur_v = mk_post_buf("post-blur-v-ubo");
        let post_buf_wide_h = mk_post_buf("post-wide-h-ubo");
        let post_buf_wide_v = mk_post_buf("post-wide-v-ubo");
        let post_buf_comp = mk_post_buf("post-comp-ubo");

        // Compile all 6 shared WGSL shaders
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shadow.wgsl").into()),
        });
        let shadow_foliage_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow-foliage-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shadow_foliage.wgsl").into()),
        });
        let foliage_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("foliage-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/foliage.wgsl").into()),
        });
        let needle_hair_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("needle-hair-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/needle_hair.wgsl").into()),
        });
        let ssao_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ssao-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ssao.wgsl").into()),
        });
        let world_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("world-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/world.wgsl").into()),
        });
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/sky.wgsl").into()),
        });
        let water_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("water-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/water.wgsl").into()),
        });
        let steam_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("steam-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/steam.wgsl").into()),
        });
        let lightning_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lightning-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/lightning.wgsl").into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("post-wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/post.wgsl").into()),
        });

        // Layouts
        let shadow_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow-pl"),
            bind_group_layouts: &[&frame_only_bgl, &obj_bgl],
            push_constant_ranges: &[],
        });
        let shadow_foliage_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow-foliage-pl"),
            bind_group_layouts: &[&frame_only_bgl, &obj_bgl, &tex_bgl],
            push_constant_ranges: &[],
        });
        let world_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("world-pl"),
            bind_group_layouts: &[&world_frame_bgl, &obj_bgl, &tex_bgl],
            push_constant_ranges: &[],
        });
        let needle_hair_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("needle-hair-pl"),
            bind_group_layouts: &[&world_frame_bgl, &obj_bgl],
            push_constant_ranges: &[],
        });
        let sky_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky-pl"),
            bind_group_layouts: &[&frame_only_bgl],
            push_constant_ranges: &[],
        });
        let water_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water-pl"),
            bind_group_layouts: &[&world_frame_bgl, &ssao_bgl],
            push_constant_ranges: &[],
        });
        let steam_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("steam-pl"),
            bind_group_layouts: &[&world_frame_bgl, &obj_bgl, &ssao_bgl],
            push_constant_ranges: &[],
        });
        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post-pl"),
            bind_group_layouts: &[&post_bgl],
            push_constant_ranges: &[],
        });
        let ssao_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ssao-pl"),
            bind_group_layouts: &[&ssao_bgl],
            push_constant_ranges: &[],
        });
        let ssao_blur_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ssao-blur-pl"),
            bind_group_layouts: &[&ssao_blur_bgl],
            push_constant_ranges: &[],
        });

        let scene_msaa = wgpu::MultisampleState {
            count: msaa_samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        };

        let ssao_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ssao-pipeline"),
            layout: Some(&ssao_layout),
            vertex: wgpu::VertexState {
                module: &ssao_shader,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ssao_shader,
                entry_point: Some("fs_ssao"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let ssao_blur_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ssao-blur-pipeline"),
            layout: Some(&ssao_blur_layout),
            vertex: wgpu::VertexState {
                module: &ssao_shader,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &ssao_shader,
                entry_point: Some("fs_ssao_blur"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow-pipeline"),
            layout: Some(&shadow_layout),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: 3, slope_scale: 2.2, clamp: 0.0 },
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let shadow_foliage_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow-foliage-pipeline"),
            layout: Some(&shadow_foliage_layout),
            vertex: wgpu::VertexState {
                module: &shadow_foliage_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shadow_foliage_shader,
                entry_point: Some("fs_main"),
                targets: &[],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: 3, slope_scale: 2.2, clamp: 0.0 },
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky-pipeline"),
            layout: Some(&sky_layout),
            vertex: wgpu::VertexState {
                module: &sky_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: scene_msaa,
            multiview: None,
            cache: None,
        });

        let make_world_pipe = |label: &str, blend: Option<wgpu::BlendState>, depth_write: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&world_layout),
                vertex: wgpu::VertexState {
                    module: &world_shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Vertex::LAYOUT],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &world_shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: hdr_format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: depth_write,
                    depth_compare: wgpu::CompareFunction::Less,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: scene_msaa,
                multiview: None,
                cache: None,
            })
        };

        let world_pipeline = make_world_pipe("world-opaque", None, true);
        let translucent_pipeline = make_world_pipe("world-translucent", Some(wgpu::BlendState::ALPHA_BLENDING), false);
        let needle_hair_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("needle-hair-pipeline"),
            layout: Some(&needle_hair_layout),
            vertex: wgpu::VertexState {
                module: &needle_hair_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &needle_hair_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: scene_msaa,
            multiview: None,
            cache: None,
        });
        let foliage_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("foliage-pipeline"),
            layout: Some(&world_layout),
            vertex: wgpu::VertexState {
                module: &foliage_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &foliage_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: scene_msaa,
            multiview: None,
            cache: None,
        });

        let lightning_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lightning-pipeline"),
            layout: Some(&shadow_layout),
            vertex: wgpu::VertexState {
                module: &lightning_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &lightning_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: scene_msaa,
            multiview: None,
            cache: None,
        });

        let water_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("water-pipeline"),
            layout: Some(&water_layout),
            vertex: wgpu::VertexState {
                module: &water_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &water_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: scene_msaa,
            multiview: None,
            cache: None,
        });

        let steam_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("steam-pipeline"),
            layout: Some(&steam_layout),
            vertex: wgpu::VertexState {
                module: &steam_shader,
                entry_point: Some("vs_main"),
                buffers: &[Vertex::LAYOUT],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &steam_shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::SrcAlpha,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let steam_blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("steam-blit"),
            layout: Some(&post_layout),
            vertex: wgpu::VertexState {
                module: &post_shader,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &post_shader,
                entry_point: Some("fs_steam_blit"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: hdr_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let make_post_pipe = |label: &str, entry: &str, fmt: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&post_layout),
                vertex: wgpu::VertexState {
                    module: &post_shader,
                    entry_point: Some("vs_fullscreen"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: fmt,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };

        let bright_pipeline = make_post_pipe("post-bright", "fs_bright", hdr_format);
        let blur_pipeline = make_post_pipe("post-blur", "fs_blur", hdr_format);
        let composite_pipeline = make_post_pipe("post-composite", "fs_composite", surface_format);

        let meshes = build_all_meshes(&device);

        // Generate & upload full mipmapped PBR texture sets (albedo + tangent-space normal map)
        let mut textures = Vec::with_capacity(TexId::COUNT);
        for tid in TexId::all() {
            let tset = generate_texture_set(tid);
            let mip_count = tset.width.max(tset.height).ilog2() + 1;

            let upload_mip_tex = |label: &str, format: wgpu::TextureFormat, base: &[u8], is_norm: bool| {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d { width: tset.width, height: tset.height, depth_or_array_layers: 1 },
                    mip_level_count: mip_count,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                let mips = if tid == TexId::PineFrond && !is_norm {
                    build_mipmaps_alpha_coverage(tset.width, tset.height, base)
                } else {
                    build_mipmaps(tset.width, tset.height, base, is_norm)
                };
                for (lvl, (mw, mh, data)) in mips.iter().enumerate() {
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &tex,
                            mip_level: lvl as u32,
                            origin: wgpu::Origin3d::ZERO,
                            aspect: wgpu::TextureAspect::All,
                        },
                        data,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(mw * 4),
                            rows_per_image: Some(*mh),
                        },
                        wgpu::Extent3d { width: *mw, height: *mh, depth_or_array_layers: 1 },
                    );
                }
                tex
            };

            let texture = upload_mip_tex("proc-albedo", wgpu::TextureFormat::Rgba8UnormSrgb, &tset.albedo, false);
            let normal_tex = upload_mip_tex("proc-normal", wgpu::TextureFormat::Rgba8Unorm, &tset.normal, true);

            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let n_view = normal_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("tex-bg"),
                layout: &tex_bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&n_view) },
                ],
            });
            textures.push(GpuTexture { texture, bind_group });
        }

        let targets = create_post_targets(
            &device, &ssao_bgl, &ssao_blur_bgl,
            &post_bgl, &post_sampler, hdr_format, msaa_samples,
            &ssao_buf, &ssao_blur_h_buf, &ssao_blur_v_buf,
            &post_buf_bright, &post_buf_blur_h, &post_buf_blur_v,
            &post_buf_wide_h, &post_buf_wide_v, &post_buf_comp,
            width, height,
        );

        Self {
            device,
            queue,
            surface_format,
            backend_name,
            adapter_name,
            hdr_format,
            msaa_samples,
            shadow_pipeline,
            shadow_foliage_pipeline,
            ssao_pipeline,
            ssao_blur_pipeline,
            sky_pipeline,
            world_pipeline,
            needle_hair_pipeline,
            foliage_pipeline,
            water_pipeline,
            translucent_pipeline,
            lightning_pipeline,
            steam_pipeline,
            steam_blit_pipeline,
            bright_pipeline,
            blur_pipeline,
            composite_pipeline,
            frame_buf,
            frame_only_bg,
            world_frame_bg,
            obj_buf,
            inst_buf,
            obj_bg,
            obj_stride,
            obj_staging: vec![0u8; obj_stride * MAX_DRAWS],
            inst_staging: Vec::with_capacity(MAX_DRAWS * 3),
            ssao_bgl,
            ssao_blur_bgl,
            post_bgl,
            post_sampler,
            ssao_buf,
            ssao_blur_h_buf,
            ssao_blur_v_buf,
            post_buf_bright,
            post_buf_blur_h,
            post_buf_blur_v,
            post_buf_wide_h,
            post_buf_wide_v,
            post_buf_comp,
            shadow_view,
            _shadow_tex: shadow_tex,
            meshes,
            textures,
            shadow_indices: Vec::with_capacity(MAX_DRAWS),
            shadow_foliage_indices: Vec::with_capacity(64),
            opaque_indices: Vec::with_capacity(MAX_DRAWS),
            needle_hair_indices: Vec::with_capacity(64),
            foliage_indices: Vec::with_capacity(64),
            trans_indices: Vec::with_capacity(256),
            lightning_indices: Vec::with_capacity(256),
            steam_indices: Vec::with_capacity(512),
            last_frame_stats: (0, 0, 0, 0, 0),
            targets,
        }
    }

    pub fn ensure_depth_size(&mut self, width: u32, height: u32) {
        let w = width.max(1);
        let h = height.max(1);
        if self.targets.display_size != (w, h) {
            self.targets = create_post_targets(
                &self.device,
                &self.ssao_bgl,
                &self.ssao_blur_bgl,
                &self.post_bgl,
                &self.post_sampler,
                self.hdr_format,
                self.msaa_samples,
                &self.ssao_buf,
                &self.ssao_blur_h_buf,
                &self.ssao_blur_v_buf,
                &self.post_buf_bright,
                &self.post_buf_blur_h,
                &self.post_buf_blur_v,
                &self.post_buf_wide_h,
                &self.post_buf_wide_v,
                &self.post_buf_comp,
                w,
                h,
            );
        }
    }

    pub fn replace_mesh(&mut self, id: MeshId, data: &MeshData) {
        self.meshes[id as usize] = upload_mesh(&self.device, data);
    }

    pub fn update_texture(&self, id: TexId, width: u32, height: u32, rgba: &[u8]) {
        let gt = &self.textures[id as usize];
        let mips = build_mipmaps(width, height, rgba, false);
        for (lvl, (mw, mh, data)) in mips.iter().enumerate() {
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &gt.texture,
                    mip_level: lvl as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(mw * 4),
                    rows_per_image: Some(*mh),
                },
                wgpu::Extent3d { width: *mw, height: *mh, depth_or_array_layers: 1 },
            );
        }
    }

    pub fn encode_scene(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        frame: &FrameUniform,
        draws: &[DrawCmd],
    ) {
        self.encode_pre_composite(encoder, frame, draws);
        self.encode_composite(encoder, target_view);
    }

    pub fn render_scene(
        &mut self,
        target_view: &wgpu::TextureView,
        frame: &FrameUniform,
        draws: &[DrawCmd],
    ) {
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("scene-encoder"),
        });
        self.encode_scene(&mut encoder, target_view, frame, draws);
        self.queue.submit(Some(encoder.finish()));
    }

    fn encode_composite(&self, encoder: &mut wgpu::CommandEncoder, target_view: &wgpu::TextureView) {
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post-composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        p.set_pipeline(&self.composite_pipeline);
        p.set_bind_group(0, &self.targets.bg_composite, &[]);
        p.draw(0..3, 0..1);
    }

    fn encode_pre_composite(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &FrameUniform,
        draws: &[DrawCmd],
    ) {
        let count = draws.len().min(MAX_DRAWS);
        self.queue.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(frame));

        let (sw, sh) = self.targets.size;
        let (bw, bh) = self.targets.bloom_size;
        let (qw, qh) = self.targets.wide_size;
        let ssao_p = SsaoParams {
            texel_aspect_tan: [1.0 / sw.max(1) as f32, 1.0 / sh.max(1) as f32, (sw as f32 / sh.max(1) as f32).max(0.1), 31.0_f32.to_radians().tan()],
            near_far_dir: [0.15, 340.0, 0.0, 0.0],
        };
        let ssao_bh = SsaoParams {
            texel_aspect_tan: [1.5 / bw.max(1) as f32, 0.0, 0.0, 0.0],
            near_far_dir: [0.15, 340.0, 0.0, 0.0],
        };
        let ssao_bv = SsaoParams {
            texel_aspect_tan: [0.0, 1.5 / bh.max(1) as f32, 0.0, 0.0],
            near_far_dir: [0.15, 340.0, 0.0, 0.0],
        };
        self.queue.write_buffer(&self.ssao_buf, 0, bytemuck::bytes_of(&ssao_p));
        self.queue.write_buffer(&self.ssao_blur_h_buf, 0, bytemuck::bytes_of(&ssao_bh));
        self.queue.write_buffer(&self.ssao_blur_v_buf, 0, bytemuck::bytes_of(&ssao_bv));
        // Project sun direction to screen UV for subtle radial crepuscular god-rays
        let vp = Mat4::from_cols_array_2d(&frame.view_proj);
        let cam = Vec3::new(frame.camera_pos[0], frame.camera_pos[1], frame.camera_pos[2]);
        let sdir = Vec3::new(frame.sun_dir[0], frame.sun_dir[1], frame.sun_dir[2]).normalize_or_zero();
        let sun_clip = vp * (cam + sdir * 200.0).extend(1.0);
        let (su, sv, sf) = if sun_clip.w > 0.01 {
            let ndc = sun_clip.truncate() / sun_clip.w;
            let u = ndc.x * 0.5 + 0.5;
            let v = 1.0 - (ndc.y * 0.5 + 0.5);
            let on_screen = (1.0 - (u - 0.5).abs() * 0.9).clamp(0.0, 1.0) * (1.0 - (v - 0.5).abs() * 0.9).clamp(0.0, 1.0);
            (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0), on_screen)
        } else {
            (0.5, 0.5, 0.0)
        };

        let blur_h = PostParams { dir_texel: [1.5 / bw as f32, 0.0, 0.0, 1.0], sun_screen: [0.0; 4], extra: [0.0; 4] };
        let blur_v = PostParams { dir_texel: [0.0, 1.5 / bh as f32, 0.0, 1.0], sun_screen: [0.0; 4], extra: [0.0; 4] };
        let wide_h = PostParams { dir_texel: [2.2 / qw as f32, 0.0, 0.0, 1.0], sun_screen: [0.0; 4], extra: [0.0; 4] };
        let wide_v = PostParams { dir_texel: [0.0, 2.2 / qh as f32, 0.0, 1.0], sun_screen: [0.0; 4], extra: [0.0; 4] };
        let comp = PostParams {
            dir_texel: [1.0 / sw.max(1) as f32, 1.0 / sh.max(1) as f32, 0.28, 1.04],
            sun_screen: [su, sv, sf, 0.36],
            extra: [frame.params[0], 0.0, 0.0, 0.0],
        };
        self.queue.write_buffer(&self.post_buf_blur_h, 0, bytemuck::bytes_of(&blur_h));
        self.queue.write_buffer(&self.post_buf_blur_v, 0, bytemuck::bytes_of(&blur_v));
        self.queue.write_buffer(&self.post_buf_wide_h, 0, bytemuck::bytes_of(&wide_h));
        self.queue.write_buffer(&self.post_buf_wide_v, 0, bytemuck::bytes_of(&wide_v));
        self.queue.write_buffer(&self.post_buf_comp, 0, bytemuck::bytes_of(&comp));

        let planes = extract_frustum_planes(vp);
        self.shadow_indices.clear();
        self.shadow_foliage_indices.clear();
        self.opaque_indices.clear();
        self.needle_hair_indices.clear();
        self.foliage_indices.clear();
        self.trans_indices.clear();
        self.lightning_indices.clear();
        self.steam_indices.clear();
        for (i, cmd) in draws.iter().take(count).enumerate() {
            let u = ObjectUniform {
                model: cmd.model.to_cols_array_2d(),
                base_color: cmd.base_color.to_array(),
                emissive_color: cmd.emissive_color.to_array(),
                params: [cmd.metallic, cmd.roughness, cmd.uv_scale, cmd.flags],
            };
            let off = i * self.obj_stride;
            let bytes = bytemuck::bytes_of(&u);
            self.obj_staging[off..off + bytes.len()].copy_from_slice(bytes);
            if cmd.flags > 7.5 && cmd.flags < 8.5 {
                self.trans_indices.push(i);
            } else if cmd.flags > 4.5 && cmd.flags < 5.5 {
                let wc = cmd.model.w_axis.truncate();
                let wr = cmd.model.x_axis.x.max(cmd.model.x_axis.y) * 0.72;
                if sphere_in_frustum(&planes, wc, wr) {
                    self.steam_indices.push(i);
                }
            } else {
                let m = &self.meshes[cmd.mesh as usize];
                let sx = cmd.model.x_axis.truncate().length();
                let sy = cmd.model.y_axis.truncate().length();
                let sz = cmd.model.z_axis.truncate().length();
                let wc = cmd.model.transform_point3(m.bound_center);
                let wr = m.bound_radius * sx.max(sy).max(sz);
                if cmd.translucent {
                    if sphere_in_frustum(&planes, wc, wr) {
                        if cmd.flags > 5.5 {
                            self.lightning_indices.push(i);
                        } else {
                            self.trans_indices.push(i);
                        }
                    }
                } else if cmd.flags > 10.5 && cmd.flags < 11.5 {
                    if sphere_in_frustum(&planes, wc, wr) {
                        self.needle_hair_indices.push(i);
                    }
                } else if cmd.flags > 9.5 && cmd.flags < 10.5 {
                    if cmd.cast_shadow
                        && wr >= 0.45
                        && wc.x.abs() < 58.0
                        && wc.z.abs() < 58.0
                    {
                        self.shadow_foliage_indices.push(i);
                    }
                    if sphere_in_frustum(&planes, wc, wr) {
                        self.foliage_indices.push(i);
                    }
                } else {
                    if cmd.cast_shadow
                        && wr >= 0.45
                        && wc.x.abs() < 58.0
                        && wc.z.abs() < 58.0
                        && cmd.mesh != MeshId::Terrain
                        && !(cmd.mesh == MeshId::CylinderHi && sy < 0.75 && sx > 15.0)
                    {
                        self.shadow_indices.push(i);
                    }
                    if sphere_in_frustum(&planes, wc, wr) {
                        self.opaque_indices.push(i);
                    }
                }
            }
        }
        self.shadow_indices.sort_unstable_by_key(|&a| draws[a].mesh as usize);
        self.shadow_foliage_indices.sort_unstable_by_key(|&a| (draws[a].mesh as usize, draws[a].tex as usize));
        self.opaque_indices.sort_unstable_by_key(|&a| (draws[a].mesh as usize, draws[a].tex as usize));
        self.needle_hair_indices.sort_unstable_by_key(|&a| draws[a].mesh as usize);
        self.foliage_indices.sort_unstable_by_key(|&a| (draws[a].mesh as usize, draws[a].tex as usize));
        self.trans_indices.sort_by(|&a, &b| {
            let da = draws[a].model.w_axis.truncate().distance_squared(cam);
            let db = draws[b].model.w_axis.truncate().distance_squared(cam);
            db.total_cmp(&da)
        });
        self.steam_indices.sort_by(|&a, &b| {
            let da = draws[a].model.w_axis.truncate().distance_squared(cam);
            let db = draws[b].model.w_axis.truncate().distance_squared(cam);
            db.total_cmp(&da)
        });
        self.last_frame_stats = (
            count,
            self.shadow_indices.len() + self.shadow_foliage_indices.len(),
            self.opaque_indices.len() + self.needle_hair_indices.len() + self.foliage_indices.len(),
            self.trans_indices.len(),
            self.steam_indices.len(),
        );
        if count > 0 {
            self.queue.write_buffer(&self.obj_buf, 0, &self.obj_staging[..count * self.obj_stride]);
        }
        self.inst_staging.clear();
        let shadow_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.shadow_indices.iter().map(|&idx| idx as u32));
        let shadow_foliage_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.shadow_foliage_indices.iter().map(|&idx| idx as u32));
        let opaque_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.opaque_indices.iter().map(|&idx| idx as u32));
        let needle_hair_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.needle_hair_indices.iter().map(|&idx| idx as u32));
        let foliage_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.foliage_indices.iter().map(|&idx| idx as u32));
        let trans_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.trans_indices.iter().map(|&idx| idx as u32));
        let lightning_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.lightning_indices.iter().map(|&idx| idx as u32));
        let steam_base = self.inst_staging.len() as u32;
        self.inst_staging.extend(self.steam_indices.iter().map(|&idx| idx as u32));
        if !self.inst_staging.is_empty() {
            self.queue.write_buffer(&self.inst_buf, 0, bytemuck::cast_slice(&self.inst_staging));
        }

        // --- Stage 1: Real-Time Instanced Directional Sun Shadow Pass ---
        {
            let mut sp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow-pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            sp.set_pipeline(&self.shadow_pipeline);
            sp.set_bind_group(0, &self.frame_only_bg, &[]);
            sp.set_bind_group(1, &self.obj_bg, &[]);
            let mut run_start = 0usize;
            while run_start < self.shadow_indices.len() {
                let mesh = draws[self.shadow_indices[run_start]].mesh;
                let mut run_end = run_start + 1;
                while run_end < self.shadow_indices.len() && draws[self.shadow_indices[run_end]].mesh == mesh {
                    run_end += 1;
                }
                let m = &self.meshes[mesh as usize];
                sp.set_vertex_buffer(0, m.vb.slice(..));
                sp.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                sp.draw_indexed(0..m.index_count, 0, (shadow_base + run_start as u32)..(shadow_base + run_end as u32));
                run_start = run_end;
            }
            if !self.shadow_foliage_indices.is_empty() {
                sp.set_pipeline(&self.shadow_foliage_pipeline);
                sp.set_bind_group(0, &self.frame_only_bg, &[]);
                sp.set_bind_group(1, &self.obj_bg, &[]);
                let mut f_mesh: Option<MeshId> = None;
                let mut f_tex: Option<TexId> = None;
                let mut rs = 0usize;
                while rs < self.shadow_foliage_indices.len() {
                    let cmd = &draws[self.shadow_foliage_indices[rs]];
                    let mesh = cmd.mesh;
                    let tex = cmd.tex;
                    let mut re = rs + 1;
                    while re < self.shadow_foliage_indices.len() {
                        let c2 = &draws[self.shadow_foliage_indices[re]];
                        if c2.mesh != mesh || c2.tex != tex {
                            break;
                        }
                        re += 1;
                    }
                    let m = &self.meshes[mesh as usize];
                    if f_mesh != Some(mesh) {
                        sp.set_vertex_buffer(0, m.vb.slice(..));
                        sp.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                        f_mesh = Some(mesh);
                    }
                    if f_tex != Some(tex) {
                        sp.set_bind_group(2, &self.textures[tex as usize].bind_group, &[]);
                        f_tex = Some(tex);
                    }
                    sp.draw_indexed(0..m.index_count, 0, (shadow_foliage_base + rs as u32)..(shadow_foliage_base + re as u32));
                    rs = re;
                }
            }
        }

        // --- Stage 2a: Instanced Opaque HDR Scene + Early-Z Sky (single shared depth buffer!) ---
        {
            let (color_view, resolve_target) = if let Some(msaa) = &self.targets.msaa_color_view {
                (msaa, Some(&self.targets.hdr_view))
            } else {
                (&self.targets.hdr_view, None)
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hdr-opaque-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.04, g: 0.07, b: 0.14, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.depth_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Opaque Cook-Torrance PBR world with PCF shadows (instanced by mesh + tex)
            pass.set_pipeline(&self.world_pipeline);
            pass.set_bind_group(0, &self.world_frame_bg, &[]);
            pass.set_bind_group(1, &self.obj_bg, &[]);
            let mut last_mesh: Option<MeshId> = None;
            let mut last_tex: Option<TexId> = None;
            let mut run_start = 0usize;
            while run_start < self.opaque_indices.len() {
                let cmd = &draws[self.opaque_indices[run_start]];
                let mesh = cmd.mesh;
                let tex = cmd.tex;
                let mut run_end = run_start + 1;
                while run_end < self.opaque_indices.len() {
                    let c2 = &draws[self.opaque_indices[run_end]];
                    if c2.mesh != mesh || c2.tex != tex {
                        break;
                    }
                    run_end += 1;
                }
                let m = &self.meshes[mesh as usize];
                if last_mesh != Some(mesh) {
                    pass.set_vertex_buffer(0, m.vb.slice(..));
                    pass.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                    last_mesh = Some(mesh);
                }
                if last_tex != Some(tex) {
                    pass.set_bind_group(2, &self.textures[tex as usize].bind_group, &[]);
                    last_tex = Some(tex);
                }
                pass.draw_indexed(0..m.index_count, 0, (opaque_base + run_start as u32)..(opaque_base + run_end as u32));
                run_start = run_end;
            }

            // 3D hair-strand pine needles (ZERO discard -> writes Early-Z before alpha-tested fronds!)
            if !self.needle_hair_indices.is_empty() {
                pass.set_pipeline(&self.needle_hair_pipeline);
                pass.set_bind_group(0, &self.world_frame_bg, &[]);
                pass.set_bind_group(1, &self.obj_bg, &[]);
                let mut n_mesh: Option<MeshId> = None;
                let mut rs = 0usize;
                while rs < self.needle_hair_indices.len() {
                    let mesh = draws[self.needle_hair_indices[rs]].mesh;
                    let mut re = rs + 1;
                    while re < self.needle_hair_indices.len() && draws[self.needle_hair_indices[re]].mesh == mesh {
                        re += 1;
                    }
                    let m = &self.meshes[mesh as usize];
                    if n_mesh != Some(mesh) {
                        pass.set_vertex_buffer(0, m.vb.slice(..));
                        pass.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                        n_mesh = Some(mesh);
                    }
                    pass.draw_indexed(0..m.index_count, 0, (needle_hair_base + rs as u32)..(needle_hair_base + re as u32));
                    rs = re;
                }
            }

            // Alpha-tested 3D branching spruce foliage (separate pipeline keeps world.wgsl discard-free!)
            if !self.foliage_indices.is_empty() {
                pass.set_pipeline(&self.foliage_pipeline);
                pass.set_bind_group(0, &self.world_frame_bg, &[]);
                pass.set_bind_group(1, &self.obj_bg, &[]);
                let mut f_mesh: Option<MeshId> = None;
                let mut f_tex: Option<TexId> = None;
                let mut rs = 0usize;
                while rs < self.foliage_indices.len() {
                    let cmd = &draws[self.foliage_indices[rs]];
                    let mesh = cmd.mesh;
                    let tex = cmd.tex;
                    let mut re = rs + 1;
                    while re < self.foliage_indices.len() {
                        let c2 = &draws[self.foliage_indices[re]];
                        if c2.mesh != mesh || c2.tex != tex {
                            break;
                        }
                        re += 1;
                    }
                    let m = &self.meshes[mesh as usize];
                    if f_mesh != Some(mesh) {
                        pass.set_vertex_buffer(0, m.vb.slice(..));
                        pass.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                        f_mesh = Some(mesh);
                    }
                    if f_tex != Some(tex) {
                        pass.set_bind_group(2, &self.textures[tex as usize].bind_group, &[]);
                        f_tex = Some(tex);
                    }
                    pass.draw_indexed(0..m.index_count, 0, (foliage_base + rs as u32)..(foliage_base + re as u32));
                    rs = re;
                }
            }

            // Early-Z sky dome (rejects ~65% of pixels behind buildings/terrain/cliffs!)
            pass.set_pipeline(&self.sky_pipeline);
            pass.set_bind_group(0, &self.frame_only_bg, &[]);
            let sky = &self.meshes[MeshId::SkySphere as usize];
            pass.set_vertex_buffer(0, sky.vb.slice(..));
            pass.set_index_buffer(sky.ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..sky.index_count, 0, 0..1);
        }

        // --- Stage 2b: Ocean + Translucent + Lightning (read-only depth lets water sample scene depth!) ---
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hdr-water-trans-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.hdr_view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.depth_view,
                    depth_ops: None,
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Physically based Gerstner ocean with scene-depth absorption, contact foam & shadows
            pass.set_pipeline(&self.water_pipeline);
            pass.set_bind_group(0, &self.world_frame_bg, &[]);
            pass.set_bind_group(1, &self.targets.bg_ssao, &[]);
            let ocean = &self.meshes[MeshId::Ocean as usize];
            pass.set_vertex_buffer(0, ocean.vb.slice(..));
            pass.set_index_buffer(ocean.ib.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..ocean.index_count, 0, 0..1);

            // Translucent glass, starlight beam, glowing halos, snowfield & soft particles (instanced contiguous runs)
            pass.set_pipeline(&self.translucent_pipeline);
            pass.set_bind_group(0, &self.world_frame_bg, &[]);
            pass.set_bind_group(1, &self.obj_bg, &[]);
            let mut last_tmesh: Option<MeshId> = None;
            let mut last_ttex: Option<TexId> = None;
            let mut run_start = 0usize;
            while run_start < self.trans_indices.len() {
                let cmd = &draws[self.trans_indices[run_start]];
                let mesh = cmd.mesh;
                let tex = cmd.tex;
                let mut run_end = run_start + 1;
                while run_end < self.trans_indices.len() {
                    let c2 = &draws[self.trans_indices[run_end]];
                    if c2.mesh != mesh || c2.tex != tex {
                        break;
                    }
                    run_end += 1;
                }
                let m = &self.meshes[mesh as usize];
                if last_tmesh != Some(mesh) {
                    pass.set_vertex_buffer(0, m.vb.slice(..));
                    pass.set_index_buffer(m.ib.slice(..), wgpu::IndexFormat::Uint32);
                    last_tmesh = Some(mesh);
                }
                if last_ttex != Some(tex) {
                    pass.set_bind_group(2, &self.textures[tex as usize].bind_group, &[]);
                    last_ttex = Some(tex);
                }
                pass.draw_indexed(0..m.index_count, 0, (trans_base + run_start as u32)..(trans_base + run_end as u32));
                run_start = run_end;
            }

            // Standalone additive fractal plasma lightning ribbons (1 single instanced draw!)
            if !self.lightning_indices.is_empty() {
                pass.set_pipeline(&self.lightning_pipeline);
                pass.set_bind_group(0, &self.frame_only_bg, &[]);
                pass.set_bind_group(1, &self.obj_bg, &[]);
                let quad = &self.meshes[MeshId::Plane as usize];
                pass.set_vertex_buffer(0, quad.vb.slice(..));
                pass.set_index_buffer(quad.ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..quad.index_count, 0, lightning_base..(lightning_base + self.lightning_indices.len() as u32));
            }
        }

        // --- Stage 2c: Half-Res Volumetric Soft-Particle Steam (1 single instanced draw!) + Composite ---
        if !self.steam_indices.is_empty() {
            {
                let mut stp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("steam-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.steam_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                stp.set_pipeline(&self.steam_pipeline);
                stp.set_bind_group(0, &self.world_frame_bg, &[]);
                stp.set_bind_group(1, &self.obj_bg, &[]);
                stp.set_bind_group(2, &self.targets.bg_ssao, &[]);
                let steam_quad = &self.meshes[MeshId::Plane as usize];
                stp.set_vertex_buffer(0, steam_quad.vb.slice(..));
                stp.set_index_buffer(steam_quad.ib.slice(..), wgpu::IndexFormat::Uint32);
                stp.draw_indexed(0..steam_quad.index_count, 0, steam_base..(steam_base + self.steam_indices.len() as u32));
            }
            {
                let mut sbp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("steam-blit-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.targets.hdr_view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                sbp.set_pipeline(&self.steam_blit_pipeline);
                sbp.set_bind_group(0, &self.targets.bg_steam_blit, &[]);
                sbp.draw(0..3, 0..1);
            }
        }

        // --- Stage 3: Bloom Bright-Pass (hdr -> half-res bloom_a) ---
        let run_fs = |enc: &mut wgpu::CommandEncoder, label: &str, pipe: &wgpu::RenderPipeline, bg: &wgpu::BindGroup, dst: &wgpu::TextureView| {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: dst,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            p.set_pipeline(pipe);
            p.set_bind_group(0, bg, &[]);
            p.draw(0..3, 0..1);
        };

        // --- Stage 2b: Half-Res SSAO + Separable Depth-Aware Bilateral Blur ---
        run_fs(encoder, "ssao-raw", &self.ssao_pipeline, &self.targets.bg_ssao, &self.targets.ssao_a_view);
        run_fs(encoder, "ssao-blur-h", &self.ssao_blur_pipeline, &self.targets.bg_ssao_blur_h, &self.targets.ssao_b_view);
        run_fs(encoder, "ssao-blur-v", &self.ssao_blur_pipeline, &self.targets.bg_ssao_blur_v, &self.targets.ssao_a_view);

        run_fs(encoder, "bloom-bright", &self.bright_pipeline, &self.targets.bg_bright, &self.targets.bloom_a_view);
        // --- Stage 4: 2-Octave Pyramidal Gaussian Blur (half-res + quarter-res) ---
        run_fs(encoder, "bloom-blur-h", &self.blur_pipeline, &self.targets.bg_blur_h, &self.targets.bloom_b_view);
        run_fs(encoder, "bloom-blur-v", &self.blur_pipeline, &self.targets.bg_blur_v, &self.targets.bloom_a_view);
        run_fs(encoder, "bloom-wide-h1", &self.blur_pipeline, &self.targets.bg_wide_h1, &self.targets.bloom_c_view);
        run_fs(encoder, "bloom-wide-v", &self.blur_pipeline, &self.targets.bg_wide_v, &self.targets.bloom_d_view);
        run_fs(encoder, "bloom-wide-h2", &self.blur_pipeline, &self.targets.bg_wide_h2, &self.targets.bloom_c_view);
    }
}
