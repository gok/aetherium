use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

use crate::world::get_terrain_height;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex {
    pub const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: 12,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: 24,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32x2,
            },
        ],
    };
}

pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

fn push_quad(verts: &mut Vec<Vertex>, idx: &mut Vec<u32>, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, n: Vec3) {
    let base = verts.len() as u32;
    verts.push(Vertex { position: p0.to_array(), normal: n.to_array(), uv: [0.0, 1.0] });
    verts.push(Vertex { position: p1.to_array(), normal: n.to_array(), uv: [1.0, 1.0] });
    verts.push(Vertex { position: p2.to_array(), normal: n.to_array(), uv: [1.0, 0.0] });
    verts.push(Vertex { position: p3.to_array(), normal: n.to_array(), uv: [0.0, 0.0] });
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn push_quad_uv(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u32>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    n: Vec3,
    uv0: [f32; 2],
    uv1: [f32; 2],
    uv2: [f32; 2],
    uv3: [f32; 2],
) {
    let base = verts.len() as u32;
    verts.push(Vertex { position: p0.to_array(), normal: n.to_array(), uv: uv0 });
    verts.push(Vertex { position: p1.to_array(), normal: n.to_array(), uv: uv1 });
    verts.push(Vertex { position: p2.to_array(), normal: n.to_array(), uv: uv2 });
    verts.push(Vertex { position: p3.to_array(), normal: n.to_array(), uv: uv3 });
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub fn make_box() -> MeshData {
    let mut v = Vec::with_capacity(24);
    let mut i = Vec::with_capacity(36);
    let h = 0.5;
    // +Z
    push_quad(&mut v, &mut i, Vec3::new(-h, -h, h), Vec3::new(h, -h, h), Vec3::new(h, h, h), Vec3::new(-h, h, h), Vec3::Z);
    // -Z
    push_quad(&mut v, &mut i, Vec3::new(h, -h, -h), Vec3::new(-h, -h, -h), Vec3::new(-h, h, -h), Vec3::new(h, h, -h), Vec3::NEG_Z);
    // +X
    push_quad(&mut v, &mut i, Vec3::new(h, -h, h), Vec3::new(h, -h, -h), Vec3::new(h, h, -h), Vec3::new(h, h, h), Vec3::X);
    // -X
    push_quad(&mut v, &mut i, Vec3::new(-h, -h, -h), Vec3::new(-h, -h, h), Vec3::new(-h, h, h), Vec3::new(-h, h, -h), Vec3::NEG_X);
    // +Y
    push_quad(&mut v, &mut i, Vec3::new(-h, h, h), Vec3::new(h, h, h), Vec3::new(h, h, -h), Vec3::new(-h, h, -h), Vec3::Y);
    // -Y
    push_quad(&mut v, &mut i, Vec3::new(-h, -h, -h), Vec3::new(h, -h, -h), Vec3::new(h, -h, h), Vec3::new(-h, -h, h), Vec3::NEG_Y);
    MeshData { vertices: v, indices: i }
}

pub fn make_plane() -> MeshData {
    let mut v = Vec::with_capacity(4);
    let mut i = Vec::with_capacity(6);
    push_quad(
        &mut v,
        &mut i,
        Vec3::new(-0.5, -0.5, 0.0),
        Vec3::new(0.5, -0.5, 0.0),
        Vec3::new(0.5, 0.5, 0.0),
        Vec3::new(-0.5, 0.5, 0.0),
        Vec3::Z,
    );
    MeshData { vertices: v, indices: i }
}

pub fn make_cylinder(segs: u32, r_top: f32, r_bot: f32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    let h = 0.5;
    let slope = (r_bot - r_top) / 1.0;

    for s in 0..=segs {
        let u = s as f32 / segs as f32;
        let a = u * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        let n = Vec3::new(ca, slope, sa).normalize();
        v.push(Vertex { position: [ca * r_top, h, sa * r_top], normal: n.to_array(), uv: [u, 0.0] });
        v.push(Vertex { position: [ca * r_bot, -h, sa * r_bot], normal: n.to_array(), uv: [u, 1.0] });
    }
    for s in 0..segs {
        let b = s * 2;
        i.extend_from_slice(&[b, b + 2, b + 1, b + 1, b + 2, b + 3]);
    }
    // Top cap
    let tc = v.len() as u32;
    v.push(Vertex { position: [0.0, h, 0.0], normal: [0.0, 1.0, 0.0], uv: [0.5, 0.5] });
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        v.push(Vertex { position: [a.cos() * r_top, h, a.sin() * r_top], normal: [0.0, 1.0, 0.0], uv: [0.5 + a.cos() * 0.5, 0.5 + a.sin() * 0.5] });
    }
    for s in 0..segs {
        i.extend_from_slice(&[tc, tc + 2 + s, tc + 1 + s]);
    }
    // Bottom cap
    let bc = v.len() as u32;
    v.push(Vertex { position: [0.0, -h, 0.0], normal: [0.0, -1.0, 0.0], uv: [0.5, 0.5] });
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        v.push(Vertex { position: [a.cos() * r_bot, -h, a.sin() * r_bot], normal: [0.0, -1.0, 0.0], uv: [0.5 + a.cos() * 0.5, 0.5 + a.sin() * 0.5] });
    }
    for s in 0..segs {
        i.extend_from_slice(&[bc, bc + 1 + s, bc + 2 + s]);
    }
    MeshData { vertices: v, indices: i }
}

pub fn make_sphere(stacks: u32, slices: u32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    for st in 0..=stacks {
        let vf = st as f32 / stacks as f32;
        let phi = vf * PI;
        for sl in 0..=slices {
            let uf = sl as f32 / slices as f32;
            let theta = uf * TAU;
            let n = Vec3::new(phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin());
            v.push(Vertex { position: (n * 0.5).to_array(), normal: n.to_array(), uv: [uf, vf] });
        }
    }
    let stride = slices + 1;
    for st in 0..stacks {
        for sl in 0..slices {
            let a = st * stride + sl;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    MeshData { vertices: v, indices: i }
}

pub fn make_torus(major_r: f32, minor_r: f32, major_segs: u32, minor_segs: u32, arc: f32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    for ms in 0..=major_segs {
        let uf = ms as f32 / major_segs as f32;
        let u = uf * arc;
        let (cu, su) = (u.cos(), u.sin());
        for ns in 0..=minor_segs {
            let vf = ns as f32 / minor_segs as f32;
            let w = vf * TAU;
            let (cw, sw) = (w.cos(), w.sin());
            let pos = Vec3::new((major_r + minor_r * cw) * cu, minor_r * sw, (major_r + minor_r * cw) * su);
            let center = Vec3::new(major_r * cu, 0.0, major_r * su);
            let n = (pos - center).normalize();
            v.push(Vertex { position: pos.to_array(), normal: n.to_array(), uv: [uf, vf] });
        }
    }
    let stride = minor_segs + 1;
    for ms in 0..major_segs {
        for ns in 0..minor_segs {
            let a = ms * stride + ns;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    MeshData { vertices: v, indices: i }
}

/// Vertical half-torus arch standing on y=0 in the XY plane, spanning (-major_r,0,0) -> (0,+major_r,0) -> (+major_r,0,0).
pub fn make_arch_torus(major_r: f32, minor_r: f32, major_segs: u32, minor_segs: u32) -> MeshData {
    let mut m = make_torus(major_r, minor_r, major_segs, minor_segs, std::f32::consts::PI);
    for vert in &mut m.vertices {
        // Rotate -90 deg around X: (x, y, z) -> (x, z, -y) so the arch rises over +Y
        let [x, y, z] = vert.position;
        vert.position = [x, z, -y];
        let [nx, ny, nz] = vert.normal;
        vert.normal = [nx, nz, -ny];
    }
    m
}

/// Open-ended cone (no caps) for soft volumetric light beams: apex at y=+0.5 (uv.y=0), wide mouth at y=-0.5 (uv.y=1).
pub fn make_open_cone(segs: u32) -> MeshData {
    let mut v = Vec::with_capacity((segs as usize + 1) * 2);
    let mut i = Vec::with_capacity(segs as usize * 6);
    let h = 0.5;
    let r_bot = 0.5;
    let slope = r_bot;
    for s in 0..=segs {
        let u = s as f32 / segs as f32;
        let a = u * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        let n = Vec3::new(ca, slope, sa).normalize();
        v.push(Vertex { position: [0.0, h, 0.0], normal: n.to_array(), uv: [u, 0.0] });
        v.push(Vertex { position: [ca * r_bot, -h, sa * r_bot], normal: n.to_array(), uv: [u, 1.0] });
    }
    for s in 0..segs {
        let b = s * 2;
        i.extend_from_slice(&[b, b + 2, b + 1, b + 1, b + 2, b + 3]);
    }
    MeshData { vertices: v, indices: i }
}

pub fn make_toothed_gear(radius: f32, thickness: f32, teeth: u32) -> MeshData {
    // Build extruded toothed ring + inner hub + 6 radial spokes with continuous machined-metal UVs
    // and properly oriented outward tooth-flank normals.
    let mut v = Vec::new();
    let mut i = Vec::new();
    let half_t = thickness * 0.5;
    let inner_r = radius * 0.62;
    let body_r = radius * 0.85;
    let outer_r = radius;
    let segs = teeth * 4;
    // Map planar XY continuously centered at 0.50 for spotless seamless brushed-metal gears
    let planar_uv = |p: Vec3| -> [f32; 2] {
        [p.x / radius.max(0.01) * 0.20 + 0.50, p.y / radius.max(0.01) * 0.20 + 0.50]
    };
    let strip_uv = |u_coord: f32, z_coord: f32| -> [f32; 2] {
        [0.08 + (u_coord.rem_euclid(1.0)) * 0.34, 0.25 + z_coord * 0.45]
    };

    // Front & back annular faces + outer teeth walls
    for s in 0..segs {
        let u0 = s as f32 / segs as f32;
        let u1 = (s + 1) as f32 / segs as f32;
        let a0 = u0 * TAU;
        let a1 = u1 * TAU;
        let phase = s % 4;
        let r0 = if phase == 1 || phase == 2 { outer_r } else { body_r };
        let r1 = if phase == 1 || phase == 2 { outer_r } else { body_r };

        let p0_in = Vec3::new(a0.cos() * inner_r, a0.sin() * inner_r, half_t);
        let p1_in = Vec3::new(a1.cos() * inner_r, a1.sin() * inner_r, half_t);
        let p0_out = Vec3::new(a0.cos() * r0, a0.sin() * r0, half_t);
        let p1_out = Vec3::new(a1.cos() * r1, a1.sin() * r1, half_t);
        push_quad_uv(
            &mut v, &mut i, p0_in, p0_out, p1_out, p1_in, Vec3::Z,
            planar_uv(p0_in), planar_uv(p0_out), planar_uv(p1_out), planar_uv(p1_in),
        );

        let b0_in = Vec3::new(a0.cos() * inner_r, a0.sin() * inner_r, -half_t);
        let b1_in = Vec3::new(a1.cos() * inner_r, a1.sin() * inner_r, -half_t);
        let b0_out = Vec3::new(a0.cos() * r0, a0.sin() * r0, -half_t);
        let b1_out = Vec3::new(a1.cos() * r1, a1.sin() * r1, -half_t);
        push_quad_uv(
            &mut v, &mut i, b0_in, b1_in, b1_out, b0_out, Vec3::NEG_Z,
            planar_uv(b0_in), planar_uv(b1_in), planar_uv(b1_out), planar_uv(b0_out),
        );

        // Outer rim
        let n_out = Vec3::new(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.0).normalize();
        push_quad_uv(
            &mut v, &mut i, b0_out, b1_out, p1_out, p0_out, n_out,
            strip_uv(u0 * 2.0, -half_t), strip_uv(u1 * 2.0, -half_t), strip_uv(u1 * 2.0, half_t), strip_uv(u0 * 2.0, half_t),
        );
        // Inner rim
        let n_in = -n_out;
        push_quad_uv(
            &mut v, &mut i, b1_in, b0_in, p0_in, p1_in, n_in,
            strip_uv(u1 * 2.0, -half_t), strip_uv(u0 * 2.0, -half_t), strip_uv(u0 * 2.0, half_t), strip_uv(u1 * 2.0, half_t),
        );

        // Tooth flanks when radius steps up or down (outward normal = (sb0 - s0) x (s1 - s0))
        if phase == 1 {
            let s0 = Vec3::new(a0.cos() * body_r, a0.sin() * body_r, half_t);
            let s1 = Vec3::new(a0.cos() * outer_r, a0.sin() * outer_r, half_t);
            let sb0 = Vec3::new(a0.cos() * body_r, a0.sin() * body_r, -half_t);
            let sb1 = Vec3::new(a0.cos() * outer_r, a0.sin() * outer_r, -half_t);
            let fn_ = (sb0 - s0).cross(s1 - s0).normalize_or_zero();
            push_quad_uv(
                &mut v, &mut i, sb0, sb1, s1, s0, fn_,
                strip_uv(0.0, -half_t), strip_uv(0.25, -half_t), strip_uv(0.25, half_t), strip_uv(0.0, half_t),
            );
        } else if phase == 2 {
            let s0 = Vec3::new(a1.cos() * outer_r, a1.sin() * outer_r, half_t);
            let s1 = Vec3::new(a1.cos() * body_r, a1.sin() * body_r, half_t);
            let sb0 = Vec3::new(a1.cos() * outer_r, a1.sin() * outer_r, -half_t);
            let sb1 = Vec3::new(a1.cos() * body_r, a1.sin() * body_r, -half_t);
            let fn_ = (sb0 - s0).cross(s1 - s0).normalize_or_zero();
            push_quad_uv(
                &mut v, &mut i, sb0, sb1, s1, s0, fn_,
                strip_uv(0.25, -half_t), strip_uv(0.0, -half_t), strip_uv(0.0, half_t), strip_uv(0.25, half_t),
            );
        }
    }

    // Precision-machined solid center axle hub + 6 clean non-overlapping radial spokes
    let hub_r = radius * 0.22;
    let hub_segs = 20u32;
    let hub_half = thickness * 0.78;
    let f_center = v.len() as u32;
    v.push(Vertex { position: [0.0, 0.0, hub_half], normal: [0.0, 0.0, 1.0], uv: [0.25, 0.25] });
    for s in 0..=hub_segs {
        let a = (s as f32 / hub_segs as f32) * TAU;
        let p = Vec3::new(a.cos() * hub_r, a.sin() * hub_r, hub_half);
        v.push(Vertex {
            position: p.to_array(),
            normal: [0.0, 0.0, 1.0],
            uv: planar_uv(p),
        });
    }
    for s in 0..hub_segs {
        i.extend_from_slice(&[f_center, f_center + 1 + s, f_center + 2 + s]);
    }
    let b_center = v.len() as u32;
    v.push(Vertex { position: [0.0, 0.0, -hub_half], normal: [0.0, 0.0, -1.0], uv: [0.25, 0.25] });
    for s in 0..=hub_segs {
        let a = (s as f32 / hub_segs as f32) * TAU;
        let p = Vec3::new(a.cos() * hub_r, a.sin() * hub_r, -hub_half);
        v.push(Vertex {
            position: p.to_array(),
            normal: [0.0, 0.0, -1.0],
            uv: planar_uv(p),
        });
    }
    for s in 0..hub_segs {
        i.extend_from_slice(&[b_center, b_center + 2 + s, b_center + 1 + s]);
    }
    for s in 0..hub_segs {
        let u0 = s as f32 / hub_segs as f32;
        let u1 = (s + 1) as f32 / hub_segs as f32;
        let a0 = u0 * TAU;
        let a1 = u1 * TAU;
        let n_out = Vec3::new(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.0).normalize();
        push_quad_uv(
            &mut v, &mut i,
            Vec3::new(a0.cos() * hub_r, a0.sin() * hub_r, -hub_half),
            Vec3::new(a1.cos() * hub_r, a1.sin() * hub_r, -hub_half),
            Vec3::new(a1.cos() * hub_r, a1.sin() * hub_r, hub_half),
            Vec3::new(a0.cos() * hub_r, a0.sin() * hub_r, hub_half),
            n_out,
            strip_uv(u0, -hub_half), strip_uv(u1, -hub_half), strip_uv(u1, hub_half), strip_uv(u0, hub_half),
        );
    }

    let sw = radius * 0.075;
    let st = thickness * 0.44;
    for sp in 0..6 {
        let a = (sp as f32 / 6.0) * TAU;
        let dir = Vec3::new(a.cos(), a.sin(), 0.0);
        let perp = Vec3::new(-a.sin(), a.cos(), 0.0);
        let r0 = hub_r * 0.88;
        let r1 = inner_r * 1.03;
        let p0 = dir * r0 - perp * sw;
        let p1 = dir * r1 - perp * sw;
        let p2 = dir * r1 + perp * sw;
        let p3 = dir * r0 + perp * sw;
        let zf = Vec3::Z * st;
        let zb = Vec3::NEG_Z * st;
        push_quad_uv(
            &mut v, &mut i, p0 + zf, p1 + zf, p2 + zf, p3 + zf, Vec3::Z,
            planar_uv(p0), planar_uv(p1), planar_uv(p2), planar_uv(p3),
        );
        push_quad_uv(
            &mut v, &mut i, p1 + zb, p0 + zb, p3 + zb, p2 + zb, Vec3::NEG_Z,
            planar_uv(p1), planar_uv(p0), planar_uv(p3), planar_uv(p2),
        );
        push_quad_uv(
            &mut v, &mut i, p0 + zb, p1 + zb, p1 + zf, p0 + zf, -perp,
            strip_uv(0.0, -st), strip_uv(0.5, -st), strip_uv(0.5, st), strip_uv(0.0, st),
        );
        push_quad_uv(
            &mut v, &mut i, p2 + zb, p3 + zb, p3 + zf, p2 + zf, perp,
            strip_uv(0.5, -st), strip_uv(0.0, -st), strip_uv(0.0, st), strip_uv(0.5, st),
        );
    }

    MeshData { vertices: v, indices: i }
}

pub fn make_terrain_mesh(size: f32, segs: u32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    let step = size / segs as f32;
    let half = size * 0.5;
    let eps = 0.5;

    for rz in 0..=segs {
        for rx in 0..=segs {
            let x = -half + rx as f32 * step;
            let z = -half + rz as f32 * step;
            let y = get_terrain_height(x, z, false);
            let hx = get_terrain_height(x + eps, z, false) - get_terrain_height(x - eps, z, false);
            let hz = get_terrain_height(x, z + eps, false) - get_terrain_height(x, z - eps, false);
            let n = Vec3::new(-hx, 2.0 * eps, -hz).normalize();
            let uv = Vec2::new((rx as f32 / segs as f32) * 14.0, (rz as f32 / segs as f32) * 14.0);
            v.push(Vertex { position: [x, y, z], normal: n.to_array(), uv: uv.to_array() });
        }
    }
    let stride = segs + 1;
    for rz in 0..segs {
        for rx in 0..segs {
            let a = rz * stride + rx;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    MeshData { vertices: v, indices: i }
}

pub fn make_ocean_mesh(size: f32, segs: u32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    let half = size * 0.5;
    for rz in 0..=segs {
        let wz = (rz as f32 / segs as f32) * 2.0 - 1.0;
        let z = (wz * 0.34 + wz * wz * wz * 0.66) * half;
        for rx in 0..=segs {
            let ux = (rx as f32 / segs as f32) * 2.0 - 1.0;
            let x = (ux * 0.34 + ux * ux * ux * 0.66) * half;
            // Encode local water depth above terrain in uv.x and radial distance in uv.y
            let shore_depth = (-get_terrain_height(x, z, false)).max(0.0);
            let radial = x.hypot(z);
            v.push(Vertex {
                position: [x, 0.0, z],
                normal: [0.0, 1.0, 0.0],
                uv: [shore_depth, radial],
            });
        }
    }
    let stride = segs + 1;
    for rz in 0..segs {
        for rx in 0..segs {
            let a = rz * stride + rx;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    MeshData { vertices: v, indices: i }
}

pub fn make_tube_polyline(points: &[Vec3], radius: f32, radial_segs: u32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    if points.len() < 2 {
        return MeshData { vertices: v, indices: i };
    }
    for (pi, &p) in points.iter().enumerate() {
        let dir = if pi == 0 {
            (points[1] - points[0]).normalize()
        } else if pi == points.len() - 1 {
            (points[pi] - points[pi - 1]).normalize()
        } else {
            ((points[pi + 1] - points[pi]).normalize() + (points[pi] - points[pi - 1]).normalize()).normalize()
        };
        let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let side = dir.cross(up).normalize();
        let binorm = side.cross(dir).normalize();
        let u = pi as f32 / (points.len() - 1) as f32;

        for s in 0..=radial_segs {
            let vf = s as f32 / radial_segs as f32;
            let a = vf * TAU;
            let n = side * a.cos() + binorm * a.sin();
            v.push(Vertex {
                position: (p + n * radius).to_array(),
                normal: n.to_array(),
                uv: [u, vf],
            });
        }
    }
    let stride = radial_segs + 1;
    for pi in 0..(points.len() as u32 - 1) {
        for s in 0..radial_segs {
            let a = pi * stride + s;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    MeshData { vertices: v, indices: i }
}

/// Flat circular disc facing +Z (radius 0.5, UVs [0..1]) for true round analog gauges.
pub fn make_disc(segs: u32) -> MeshData {
    let mut v = Vec::with_capacity(segs as usize + 2);
    let mut i = Vec::with_capacity(segs as usize * 3);
    v.push(Vertex { position: [0.0, 0.0, 0.0], normal: [0.0, 0.0, 1.0], uv: [0.5, 0.5] });
    for s in 0..=segs {
        let a = (s as f32 / segs as f32) * TAU;
        let (ca, sa) = (a.cos(), a.sin());
        v.push(Vertex {
            position: [ca * 0.5, sa * 0.5, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.5 + ca * 0.5, 0.5 - sa * 0.5],
        });
    }
    for s in 0..segs {
        i.extend_from_slice(&[0, 1 + s, 2 + s]);
    }
    MeshData { vertices: v, indices: i }
}

/// High-tessellation smooth-normal organic coastal boulder (no blocky facets!).
pub fn make_boulder(seed: u32) -> MeshData {
    let mut base = make_sphere(14, 20);
    let fseed = seed as f32 * 1.37;
    for vert in &mut base.vertices {
        let d = Vec3::from_array(vert.position).normalize_or_zero();
        let n1 = (d.x * 2.8 + fseed).sin() * (d.y * 2.5 - fseed * 0.5).cos();
        let n2 = (d.z * 4.1 + d.x * 2.3 + fseed * 1.7).sin() * 0.5 + (d.y * 5.2 - d.z * 3.1).cos() * 0.5;
        let n3 = (d.x * 7.5 + d.y * 6.8 + d.z * 6.2 + fseed).sin();
        let r = 0.44 + n1 * 0.11 + n2 * 0.055 + n3 * 0.018;
        vert.position = [d.x * r * 1.2, d.y * r * 0.78, d.z * r * 1.06];
        vert.normal = [0.0, 0.0, 0.0];
    }
    // Accumulate smooth averaged normals across shared vertices
    for tri in base.indices.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let p0 = Vec3::from_array(base.vertices[i0].position);
        let p1 = Vec3::from_array(base.vertices[i1].position);
        let p2 = Vec3::from_array(base.vertices[i2].position);
        let fn_ = (p1 - p0).cross(p2 - p0);
        for ii in [i0, i1, i2] {
            let cur = Vec3::from_array(base.vertices[ii].normal) + fn_;
            base.vertices[ii].normal = cur.to_array();
        }
    }
    for vert in &mut base.vertices {
        vert.normal = Vec3::from_array(vert.normal).normalize_or(Vec3::Y).to_array();
    }
    base
}

/// Realistic 11-bough feathery drooping coastal spruce whorl with scalloped valleys & concave underside.
pub fn make_pine_canopy(seed: u32) -> MeshData {
    let mut base = make_sphere(10, 22);
    let fseed = seed as f32 * 1.13;
    for vert in &mut base.vertices {
        let d = Vec3::from_array(vert.position).normalize_or_zero();
        let angle = d.z.atan2(d.x);
        // 11 deep irregular drooping spruce boughs + secondary spiky frond serrations
        let bough_wave = (angle * 11.0 + fseed).sin() * 0.5 + 0.5;
        let bough = bough_wave.powf(0.75);
        let sub_bough = (angle * 23.0 - fseed * 1.7).cos() * 0.10;
        let height_t = (d.y * 0.5 + 0.5).clamp(0.0, 1.0); // 0 underside, 1 tip
        let skirt = (1.0 - height_t).powf(0.68);
        let valley = 0.54 + 0.56 * bough + sub_bough;
        let rad = (0.06 + 0.58 * skirt) * valley;
        // Feathery outer bough tips droop downward; bottom hemisphere pulls upward into concave shadow
        let droop = bough * 0.20 * skirt;
        let concave = if height_t < 0.28 { (0.28 - height_t) * 0.42 } else { 0.0 };
        let y = (height_t - 0.30) * 0.86 - droop + concave;
        vert.position = [d.x * rad, y, d.z * rad];
        vert.normal = [0.0, 0.0, 0.0];
    }
    for tri in base.indices.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let p0 = Vec3::from_array(base.vertices[i0].position);
        let p1 = Vec3::from_array(base.vertices[i1].position);
        let p2 = Vec3::from_array(base.vertices[i2].position);
        let fn_ = (p1 - p0).cross(p2 - p0);
        for ii in [i0, i1, i2] {
            let cur = Vec3::from_array(base.vertices[ii].normal) + fn_;
            base.vertices[ii].normal = cur.to_array();
        }
    }
    for vert in &mut base.vertices {
        vert.normal = Vec3::from_array(vert.normal).normalize_or(Vec3::Y).to_array();
    }
    base
}

/// Unit-span sagging catenary brass power cable (x in [-0.5, 0.5], y dips by -sag at x=0).
pub fn make_catenary(sag: f32, radius: f32, segs: u32) -> MeshData {
    let mut pts = Vec::with_capacity(segs as usize + 1);
    for s in 0..=segs {
        let u = s as f32 / segs as f32;
        let x = u - 0.5;
        let y = -sag * (1.0 - 4.0 * x * x);
        pts.push(Vec3::new(x, y, 0.0));
    }
    make_tube_polyline(&pts, radius, 6)
}

/// Sculpted terraced basalt sea-stack rising from [-0.5..0.5] height with wind-eroded strata.
pub fn make_sea_stack(seed: u32) -> MeshData {
    let stacks = 14u32;
    let slices = 22u32;
    let fseed = seed as f32 * 1.93;
    let mut v = Vec::with_capacity(((stacks + 1) * (slices + 1)) as usize);
    let mut i = Vec::with_capacity((stacks * slices * 6) as usize);

    for st in 0..=stacks {
        let h = st as f32 / stacks as f32; // 0 = broad base, 1 = jagged crag peak
        let y = h - 0.5;
        // Broad grounded base tapering with horizontal geological strata ledges into a rugged crag plateau
        let strata_ledge = (h * 11.0 + fseed * 0.4).sin() * 0.045 + (h * 21.0).cos() * 0.02;
        let base_taper = (1.0 - h * 0.56).max(0.18).powf(0.62);
        let peak_pinch = 1.0 - smooth_step_f32(0.84, 1.0, h) * 0.36;
        // Subtle twin-peak windward lean near top
        let lean_x = (h * h) * (0.09 * fseed.cos());
        let lean_z = (h * h) * (0.08 * fseed.sin());

        for sl in 0..=slices {
            let u = sl as f32 / slices as f32;
            let ang = u * TAU;
            let ca = ang.cos();
            let sa = ang.sin();
            let ridge1 = (ang * 3.0 + fseed + h * 1.6).sin() * 0.14;
            let ridge2 = (ang * 5.0 - h * 2.8 + fseed * 0.7).cos() * 0.08;
            let ridge3 = (ang * 9.0 + h * 6.5).sin() * 0.032;
            let crag_notch = (ang * 2.0 + fseed * 1.3).cos() * 0.12 * smooth_step_f32(0.55, 0.95, h);
            let r = (0.50 * base_taper * peak_pinch + strata_ledge) * (1.0 + ridge1 + ridge2 + ridge3)
                .max(0.25);
            let vy = y + crag_notch;
            v.push(Vertex {
                position: [ca * r + lean_x, vy, sa * r + lean_z],
                normal: [0.0, 0.0, 0.0],
                uv: [u * 2.0, h * 2.0],
            });
        }
    }

    let stride = slices + 1;
    for st in 0..stacks {
        for sl in 0..slices {
            let a = st * stride + sl;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    // Cap top gently so no hollow hole appears from above
    let top_center_idx = v.len() as u32;
    let top_h = 0.54;
    v.push(Vertex {
        position: [0.09 * fseed.cos(), top_h, 0.08 * fseed.sin()],
        normal: [0.0, 1.0, 0.0],
        uv: [0.5, 0.5],
    });
    let top_ring = stacks * stride;
    for sl in 0..slices {
        i.extend_from_slice(&[top_center_idx, top_ring + sl + 1, top_ring + sl]);
    }

    // Smooth averaged normals across all faces
    for tri in i.chunks_exact(3) {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let p0 = Vec3::from_array(v[i0].position);
        let p1 = Vec3::from_array(v[i1].position);
        let p2 = Vec3::from_array(v[i2].position);
        let fn_ = (p1 - p0).cross(p2 - p0);
        for ii in [i0, i1, i2] {
            let cur = Vec3::from_array(v[ii].normal) + fn_;
            v[ii].normal = cur.to_array();
        }
    }
    for vert in &mut v {
        vert.normal = Vec3::from_array(vert.normal).normalize_or(Vec3::Y).to_array();
    }
    MeshData { vertices: v, indices: i }
}

#[inline]
fn smooth_step_f32(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-5)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Bulged wooden harbor barrel centered at origin (height 1.0, max diameter ~0.78).
pub fn make_barrel() -> MeshData {
    let segs = 16u32;
    let rings = 6u32;
    let mut v = Vec::with_capacity(((rings + 1) * (segs + 1) + (segs + 2) * 2) as usize);
    let mut i = Vec::with_capacity((rings * segs * 6 + segs * 6) as usize);

    for r in 0..=rings {
        let vt = r as f32 / rings as f32;
        let y = vt - 0.5;
        let bulge = 1.0 - (vt * 2.0 - 1.0).powi(2);
        let rad = 0.30 + 0.095 * bulge;
        let slope = 0.095 * (-4.0 * (vt * 2.0 - 1.0));
        for s in 0..=segs {
            let u = s as f32 / segs as f32;
            let a = u * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            let n = Vec3::new(ca, -slope * 0.5, sa).normalize_or(Vec3::Y);
            v.push(Vertex {
                position: [ca * rad, y, sa * rad],
                normal: n.to_array(),
                uv: [u * 2.0, vt],
            });
        }
    }
    let stride = segs + 1;
    for r in 0..rings {
        for s in 0..segs {
            let a = r * stride + s;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            i.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    // Top & bottom flat lids
    for &(y_lid, ny, flip) in &[(0.48_f32, 1.0_f32, false), (-0.48_f32, -1.0_f32, true)] {
        let center_idx = v.len() as u32;
        v.push(Vertex { position: [0.0, y_lid, 0.0], normal: [0.0, ny, 0.0], uv: [0.5, 0.5] });
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            v.push(Vertex {
                position: [ca * 0.30, y_lid, sa * 0.30],
                normal: [0.0, ny, 0.0],
                uv: [0.5 + ca * 0.45, 0.5 + sa * 0.45],
            });
        }
        for s in 0..segs {
            if flip {
                i.extend_from_slice(&[center_idx, center_idx + 1 + s, center_idx + 2 + s]);
            } else {
                i.extend_from_slice(&[center_idx, center_idx + 2 + s, center_idx + 1 + s]);
            }
        }
    }
    MeshData { vertices: v, indices: i }
}
