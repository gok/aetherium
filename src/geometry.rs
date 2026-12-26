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

#[allow(clippy::too_many_arguments)]
fn push_smooth_quad_uv(
    verts: &mut Vec<Vertex>,
    idx: &mut Vec<u32>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    n0: Vec3,
    n1: Vec3,
    n2: Vec3,
    n3: Vec3,
    uv0: [f32; 2],
    uv1: [f32; 2],
    uv2: [f32; 2],
    uv3: [f32; 2],
) {
    let base = verts.len() as u32;
    verts.push(Vertex { position: p0.to_array(), normal: n0.to_array(), uv: uv0 });
    verts.push(Vertex { position: p1.to_array(), normal: n1.to_array(), uv: uv1 });
    verts.push(Vertex { position: p2.to_array(), normal: n2.to_array(), uv: uv2 });
    verts.push(Vertex { position: p3.to_array(), normal: n3.to_array(), uv: uv3 });
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// Average accumulated (pre-normalized) normals across the UV wrap seam on stack/slice grids.
fn weld_grid_seam_normals(verts: &mut [Vertex], stacks: u32, slices: u32) {
    let stride = (slices + 1) as usize;
    for st in 0..=stacks as usize {
        let i0 = st * stride;
        let i1 = i0 + slices as usize;
        let avg = Vec3::from_array(verts[i0].normal) + Vec3::from_array(verts[i1].normal);
        let arr = avg.to_array();
        verts[i0].normal = arr;
        verts[i1].normal = arr;
    }
}

/// Endpoint-preserving Chaikin corner-cutting subdivision for smooth sweeping curved conduits.
pub fn smooth_polyline(points: &[Vec3], iterations: usize) -> Vec<Vec3> {
    if points.len() < 3 || iterations == 0 {
        return points.to_vec();
    }
    let mut cur = points.to_vec();
    for _ in 0..iterations {
        let mut next = Vec::with_capacity(cur.len() * 2);
        next.push(cur[0]);
        for w in cur.windows(2) {
            next.push(w[0].lerp(w[1], 0.25));
            next.push(w[0].lerp(w[1], 0.75));
        }
        next.push(*cur.last().unwrap());
        cur = next;
    }
    cur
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
    // Top cap (skip degenerate zero-area fan for pointed cones)
    if r_top > 1e-4 {
        let tc = v.len() as u32;
        v.push(Vertex { position: [0.0, h, 0.0], normal: [0.0, 1.0, 0.0], uv: [0.5, 0.5] });
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * TAU;
            v.push(Vertex { position: [a.cos() * r_top, h, a.sin() * r_top], normal: [0.0, 1.0, 0.0], uv: [0.5 + a.cos() * 0.5, 0.5 + a.sin() * 0.5] });
        }
        for s in 0..segs {
            i.extend_from_slice(&[tc, tc + 2 + s, tc + 1 + s]);
        }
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

    // Front & back annular faces + smooth-normal outer/inner rims with involute tooth taper
    let sub = 1u32;
    for s in 0..segs {
        let u0 = s as f32 / segs as f32;
        let u1 = (s + 1) as f32 / segs as f32;
        let a0 = u0 * TAU;
        let a1 = u1 * TAU;
        let da = a1 - a0;
        let phase = s % 4;
        let is_tooth = phase == 1 || phase == 2;
        let r = if is_tooth { outer_r } else { body_r };
        let oa0 = if phase == 1 { a0 + da * 0.08 } else { a0 };
        let oa1 = if phase == 2 { a1 - da * 0.08 } else { a1 };

        for k in 0..sub {
            let t0 = k as f32 / sub as f32;
            let t1 = (k + 1) as f32 / sub as f32;
            let ia0 = a0 + (a1 - a0) * t0;
            let ia1 = a0 + (a1 - a0) * t1;
            let sa0 = oa0 + (oa1 - oa0) * t0;
            let sa1 = oa0 + (oa1 - oa0) * t1;
            let su0 = u0 + (u1 - u0) * t0;
            let su1 = u0 + (u1 - u0) * t1;

            let p0_in = Vec3::new(ia0.cos() * inner_r, ia0.sin() * inner_r, half_t);
            let p1_in = Vec3::new(ia1.cos() * inner_r, ia1.sin() * inner_r, half_t);
            let p0_out = Vec3::new(sa0.cos() * r, sa0.sin() * r, half_t);
            let p1_out = Vec3::new(sa1.cos() * r, sa1.sin() * r, half_t);
            push_quad_uv(
                &mut v, &mut i, p0_in, p0_out, p1_out, p1_in, Vec3::Z,
                planar_uv(p0_in), planar_uv(p0_out), planar_uv(p1_out), planar_uv(p1_in),
            );

            let b0_in = Vec3::new(ia0.cos() * inner_r, ia0.sin() * inner_r, -half_t);
            let b1_in = Vec3::new(ia1.cos() * inner_r, ia1.sin() * inner_r, -half_t);
            let b0_out = Vec3::new(sa0.cos() * r, sa0.sin() * r, -half_t);
            let b1_out = Vec3::new(sa1.cos() * r, sa1.sin() * r, -half_t);
            push_quad_uv(
                &mut v, &mut i, b0_in, b1_in, b1_out, b0_out, Vec3::NEG_Z,
                planar_uv(b0_in), planar_uv(b1_in), planar_uv(b1_out), planar_uv(b0_out),
            );

            // Smooth outer rim
            let no0 = Vec3::new(sa0.cos(), sa0.sin(), 0.0);
            let no1 = Vec3::new(sa1.cos(), sa1.sin(), 0.0);
            push_smooth_quad_uv(
                &mut v, &mut i, b0_out, b1_out, p1_out, p0_out, no0, no1, no1, no0,
                strip_uv(su0 * 2.0, -half_t), strip_uv(su1 * 2.0, -half_t), strip_uv(su1 * 2.0, half_t), strip_uv(su0 * 2.0, half_t),
            );
            // Smooth inner rim
            let ni0 = -Vec3::new(ia0.cos(), ia0.sin(), 0.0);
            let ni1 = -Vec3::new(ia1.cos(), ia1.sin(), 0.0);
            push_smooth_quad_uv(
                &mut v, &mut i, b1_in, b0_in, p0_in, p1_in, ni1, ni0, ni0, ni1,
                strip_uv(su1 * 2.0, -half_t), strip_uv(su0 * 2.0, -half_t), strip_uv(su0 * 2.0, half_t), strip_uv(su1 * 2.0, half_t),
            );
        }

        // Tapered tooth flanks (outward normal = (sb0 - s0) x (s1 - s0))
        if phase == 1 {
            let s0 = Vec3::new(a0.cos() * body_r, a0.sin() * body_r, half_t);
            let s1 = Vec3::new(oa0.cos() * outer_r, oa0.sin() * outer_r, half_t);
            let sb0 = Vec3::new(a0.cos() * body_r, a0.sin() * body_r, -half_t);
            let sb1 = Vec3::new(oa0.cos() * outer_r, oa0.sin() * outer_r, -half_t);
            let fn_ = (sb0 - s0).cross(s1 - s0).normalize_or_zero();
            push_quad_uv(
                &mut v, &mut i, sb0, sb1, s1, s0, fn_,
                strip_uv(0.0, -half_t), strip_uv(0.25, -half_t), strip_uv(0.25, half_t), strip_uv(0.0, half_t),
            );
        } else if phase == 2 {
            let s0 = Vec3::new(oa1.cos() * outer_r, oa1.sin() * outer_r, half_t);
            let s1 = Vec3::new(a1.cos() * body_r, a1.sin() * body_r, half_t);
            let sb0 = Vec3::new(oa1.cos() * outer_r, oa1.sin() * outer_r, -half_t);
            let sb1 = Vec3::new(a1.cos() * body_r, a1.sin() * body_r, -half_t);
            let fn_ = (sb0 - s0).cross(s1 - s0).normalize_or_zero();
            push_quad_uv(
                &mut v, &mut i, sb0, sb1, s1, s0, fn_,
                strip_uv(0.25, -half_t), strip_uv(0.0, -half_t), strip_uv(0.0, half_t), strip_uv(0.25, half_t),
            );
        }
    }

    // Precision-machined solid center axle hub (smooth 32-segment rim) + 6 clean non-overlapping radial spokes
    let hub_r = radius * 0.22;
    let hub_segs = 32u32;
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
        let n0 = Vec3::new(a0.cos(), a0.sin(), 0.0);
        let n1 = Vec3::new(a1.cos(), a1.sin(), 0.0);
        push_smooth_quad_uv(
            &mut v, &mut i,
            Vec3::new(a0.cos() * hub_r, a0.sin() * hub_r, -hub_half),
            Vec3::new(a1.cos() * hub_r, a1.sin() * hub_r, -hub_half),
            Vec3::new(a1.cos() * hub_r, a1.sin() * hub_r, hub_half),
            Vec3::new(a0.cos() * hub_r, a0.sin() * hub_r, hub_half),
            n0, n1, n1, n0,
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
    make_terrain_mesh_with(size, segs, |x, z| get_terrain_height(x, z, false))
}

pub fn make_terrain_mesh_with(size: f32, segs: u32, height_fn: impl Fn(f32, f32) -> f32) -> MeshData {
    let mut v = Vec::new();
    let mut i = Vec::new();
    let step = size / segs as f32;
    let half = size * 0.5;
    let eps = 0.5;

    for rz in 0..=segs {
        for rx in 0..=segs {
            let x = -half + rx as f32 * step;
            let z = -half + rz as f32 * step;
            let y = height_fn(x, z);
            let hx = height_fn(x + eps, z) - height_fn(x - eps, z);
            let hz = height_fn(x, z + eps) - height_fn(x, z - eps);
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
    make_ocean_mesh_with(size, segs, |x, z| get_terrain_height(x, z, false))
}

pub fn make_ocean_mesh_with(size: f32, segs: u32, height_fn: impl Fn(f32, f32) -> f32) -> MeshData {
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
            let shore_depth = (-height_fn(x, z)).max(0.0);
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
    let smoothed = if (3..=10).contains(&points.len()) {
        smooth_polyline(points, 2)
    } else {
        points.to_vec()
    };
    let mut prev_side = Vec3::ZERO;
    for (pi, &p) in smoothed.iter().enumerate() {
        let dir = if pi == 0 {
            (smoothed[1] - smoothed[0]).normalize_or(Vec3::X)
        } else if pi == smoothed.len() - 1 {
            (smoothed[pi] - smoothed[pi - 1]).normalize_or(Vec3::X)
        } else {
            let d0 = (smoothed[pi] - smoothed[pi - 1]).normalize_or(Vec3::X);
            let d1 = (smoothed[pi + 1] - smoothed[pi]).normalize_or(d0);
            (d0 + d1).normalize_or(d1)
        };
        let side = if pi == 0 {
            let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            dir.cross(up).normalize()
        } else {
            // Parallel-transport frame via Gram-Schmidt so curved elbows never twist
            let proj = prev_side - dir * prev_side.dot(dir);
            if proj.length_squared() > 1e-6 {
                proj.normalize()
            } else {
                let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
                dir.cross(up).normalize()
            }
        };
        prev_side = side;
        let binorm = side.cross(dir).normalize();
        let u = pi as f32 / (smoothed.len() - 1) as f32;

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
    for pi in 0..(smoothed.len() as u32 - 1) {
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
    let (stacks, slices) = (18u32, 28u32);
    let mut base = make_sphere(stacks, slices);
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
    weld_grid_seam_normals(&mut base.vertices, stacks, slices);
    for vert in &mut base.vertices {
        vert.normal = Vec3::from_array(vert.normal).normalize_or(Vec3::Y).to_array();
    }
    base
}

/// Realistic 11-bough feathery drooping coastal spruce whorl with scalloped valleys & concave underside.
pub fn make_pine_canopy(seed: u32) -> MeshData {
    let (stacks, slices) = (11u32, 26u32);
    let mut base = make_sphere(stacks, slices);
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
    weld_grid_seam_normals(&mut base.vertices, stacks, slices);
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
    make_tube_polyline(&pts, radius, 8)
}

/// Sculpted terraced basalt sea-stack rising from [-0.5..0.5] height with wind-eroded strata.
pub fn make_sea_stack(seed: u32) -> MeshData {
    let stacks = 16u32;
    let slices = 28u32;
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
    weld_grid_seam_normals(&mut v, stacks, slices);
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
    let segs = 28u32;
    let rings = 10u32;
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

/// Shared 14-whorl organic tiered coastal spruce & Yule tree layout:
/// `(y_base, n_boughs, bough_len, droop, ang_off, frond_width)`.
pub const SPRUCE_WHORLS: [(f32, u32, f32, f32, f32, f32); 14] = [
    (1.18, 10, 2.62, 0.54, 0.00, 1.32),
    (1.66, 10, 2.48, 0.50, 0.34, 1.26),
    (2.14, 10, 2.28, 0.45, 0.72, 1.20),
    (2.64,  9, 2.08, 0.40, 0.21, 1.14),
    (3.12,  9, 1.88, 0.35, 0.58, 1.06),
    (3.60,  8, 1.68, 0.31, 0.96, 0.98),
    (4.06,  8, 1.48, 0.26, 0.30, 0.92),
    (4.52,  8, 1.28, 0.22, 0.78, 0.84),
    (4.96,  7, 1.08, 0.18, 0.14, 0.76),
    (5.38,  7, 0.90, 0.14, 0.64, 0.68),
    (5.78,  6, 0.72, 0.10, 0.26, 0.60),
    (6.16,  6, 0.56, 0.07, 0.82, 0.52),
    (6.52,  5, 0.42, 0.04, 0.40, 0.44),
    (6.88,  5, 0.30, 0.02, 0.95, 0.36),
];

#[inline]
fn spruce_hash(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737);
    x ^= x >> 22;
    (x & 0x00ff_ffff) as f32 / 16_777_215.0
}

/// Deterministic organic per-bough parameters: `(ang, len, y0, droop)`.
pub fn spruce_bough_spec(whorl_idx: usize, bough_idx: u32) -> (f32, f32, f32, f32) {
    let (y_base, n_boughs, bough_len, droop, ang_off, _) = SPRUCE_WHORLS[whorl_idx];
    let sd = (whorl_idx as u32).wrapping_mul(977).wrapping_add(bough_idx.wrapping_mul(131)).wrapping_add(17);
    let h0 = spruce_hash(sd);
    let h1 = spruce_hash(sd.wrapping_add(11));
    let h2 = spruce_hash(sd.wrapping_add(23));
    let h3 = spruce_hash(sd.wrapping_add(37));
    let ang = ang_off + (bough_idx as f32 / n_boughs.max(1) as f32) * TAU + (h0 - 0.5) * 0.32;
    let len = bough_len * (0.78 + h1 * 0.42);
    let y0 = y_base + (h2 - 0.5) * 0.28;
    let dr = droop * (0.85 + h3 * 0.35);
    (ang, len, y0, dr)
}

/// Exact world-local point along a J-hook Sitka spruce bough (`t` in `0.0..=1.0+`).
pub fn spruce_bough_point(whorl_idx: usize, bough_idx: u32, t: f32) -> Vec3 {
    let (ang, len, y0, droop) = spruce_bough_spec(whorl_idx, bough_idx);
    let r_trunk = 0.24 * (1.0 - (y0 / 7.4).clamp(0.0, 1.0)) + 0.04;
    let r = r_trunk + t * len;
    let tc = t.max(0.0);
    let y = y0 - droop * tc.powf(1.42) + (droop * 0.42) * tc * tc * tc;
    Vec3::new(ang.cos() * r, y, ang.sin() * r)
}

fn push_curved_frond(
    v: &mut Vec<Vertex>,
    i: &mut Vec<u32>,
    spine_pts: &[Vec3],
    side_dir: Vec3,
    up_dir: Vec3,
    half_width: f32,
    cup_drop: f32,
) {
    let n_rows = spine_pts.len();
    if n_rows < 2 {
        return;
    }
    let base_idx = v.len() as u32;
    let n_local = up_dir.normalize_or(Vec3::Y);
    for (row, &p) in spine_pts.iter().enumerate() {
        let rt = row as f32 / (n_rows - 1) as f32;
        let uv_v = 1.0 - rt; // 1.0 at base, 0.0 at tip
        let hw = half_width * (0.86 + 0.24 * (rt * std::f32::consts::PI).sin());
        let drop = up_dir * (-cup_drop * (0.45 + 0.55 * rt));
        let p_left = p - side_dir * hw + drop;
        let p_mid = p + up_dir * (cup_drop * 0.28);
        let p_right = p + side_dir * hw + drop;
        for (pos, uv_u, side_tilt) in [(p_left, 0.0_f32, -0.22_f32), (p_mid, 0.5_f32, 0.0_f32), (p_right, 1.0_f32, 0.22_f32)] {
            let n_macro = Vec3::new(pos.x, (pos.y - 1.0).max(0.0) * 0.25 + 0.55, pos.z).normalize_or(Vec3::Y);
            let local_bent = (n_local + side_dir * side_tilt).normalize_or(n_local);
            let n = (n_macro * 0.68 + local_bent * 0.32).normalize_or(Vec3::Y);
            v.push(Vertex {
                position: pos.to_array(),
                normal: n.to_array(),
                uv: [uv_u, uv_v],
            });
        }
    }
    for row in 0..(n_rows as u32 - 1) {
        let a = base_idx + row * 3;
        let b = a + 3;
        i.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
        i.extend_from_slice(&[a + 1, a + 2, b + 2, a + 1, b + 2, b + 1]);
    }
}

fn push_tapered_tube(
    v: &mut Vec<Vertex>,
    i: &mut Vec<u32>,
    pts: &[Vec3],
    r0: f32,
    r1: f32,
    sides: u32,
) {
    let n_pts = pts.len();
    if n_pts < 2 {
        return;
    }
    let base_idx = v.len() as u32;
    let denom = (n_pts - 1) as f32;
    for (k, &p) in pts.iter().enumerate() {
        let kt = k as f32 / denom;
        let tang = if k == 0 {
            pts[1] - pts[0]
        } else if k + 1 == n_pts {
            pts[k] - pts[k - 1]
        } else {
            pts[k + 1] - pts[k - 1]
        }
        .normalize_or(Vec3::X);
        let ref_up = if tang.y.abs() > 0.92 { Vec3::X } else { Vec3::Y };
        let right = tang.cross(ref_up).normalize_or(Vec3::Z);
        let up = right.cross(tang).normalize_or(Vec3::Y);
        let rad = r0 + (r1 - r0) * kt;
        for s in 0..sides {
            let a = (s as f32 / sides as f32) * TAU;
            let n = right * a.cos() + up * a.sin();
            v.push(Vertex {
                position: (p + n * rad).to_array(),
                normal: n.to_array(),
                uv: [s as f32 / sides as f32, kt * 2.0],
            });
        }
    }
    for k in 0..(n_pts as u32 - 1) {
        let a_base = base_idx + k * sides;
        let b_base = a_base + sides;
        for s in 0..sides {
            let sn = (s + 1) % sides;
            i.extend_from_slice(&[a_base + s, a_base + sn, b_base + sn, a_base + s, b_base + sn, b_base + s]);
        }
    }
}

fn emit_needle_blade(
    v: &mut Vec<Vertex>,
    i: &mut Vec<u32>,
    base_p: Vec3,
    dir: Vec3,
    side: Vec3,
    len: f32,
    hw: f32,
    seed: f32,
) {
    let tip_p = base_p + dir * len;
    let base_idx = v.len() as u32;
    let t_arr = dir.to_array();
    v.push(Vertex {
        position: (base_p - side * hw).to_array(),
        normal: t_arr,
        uv: [0.0, seed],
    });
    v.push(Vertex {
        position: (base_p + side * hw).to_array(),
        normal: t_arr,
        uv: [0.0, seed],
    });
    v.push(Vertex {
        position: tip_p.to_array(),
        normal: t_arr,
        uv: [1.0, seed],
    });
    i.extend_from_slice(&[base_idx, base_idx + 1, base_idx + 2]);
}

fn push_pine_cone(v: &mut Vec<Vertex>, i: &mut Vec<u32>, anchor: Vec3, scale: f32) {
    let sides = 5u32;
    let rings: [(f32, f32); 3] = [(0.0_f32, 0.016), (-0.055, 0.042), (-0.112, 0.030)];
    let base_idx = v.len() as u32;
    for (ri, &(dy, rad)) in rings.iter().enumerate() {
        for s in 0..sides {
            let a = (s as f32 / sides as f32) * TAU + (ri as f32 * 0.38);
            let ca = a.cos();
            let sa = a.sin();
            v.push(Vertex {
                position: [anchor.x + ca * rad * scale, anchor.y + dy * scale, anchor.z + sa * rad * scale],
                normal: Vec3::new(ca, -0.18, sa).normalize_or(Vec3::Y).to_array(),
                uv: [s as f32 / sides as f32, ri as f32 * 0.45],
            });
        }
    }
    let tip_idx = v.len() as u32;
    v.push(Vertex {
        position: [anchor.x, anchor.y - 0.148 * scale, anchor.z],
        normal: [0.0, -1.0, 0.0],
        uv: [0.5, 1.0],
    });
    for ri in 0..2u32 {
        let a_base = base_idx + ri * sides;
        let b_base = a_base + sides;
        for s in 0..sides {
            let sn = (s + 1) % sides;
            i.extend_from_slice(&[a_base + s, a_base + sn, b_base + sn, a_base + s, b_base + sn, b_base + s]);
        }
    }
    let low_base = base_idx + 2 * sides;
    for s in 0..sides {
        let sn = (s + 1) % sides;
        i.extend_from_slice(&[low_base + s, low_base + sn, tip_idx]);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_needle_hair_sleeve(
    nv: &mut Vec<Vertex>,
    ni: &mut Vec<u32>,
    nv_mid: &mut Vec<Vertex>,
    ni_mid: &mut Vec<u32>,
    nv_lo: &mut Vec<Vertex>,
    ni_lo: &mut Vec<u32>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    t_start: f32,
    t_end: f32,
    count: u32,
    whorl_idx: usize,
    rad_off_min: f32,
    rad_off_max: f32,
    len_min: f32,
    len_max: f32,
    hw_min: f32,
    hw_max: f32,
    splay_min_deg: f32,
    splay_span_deg: f32,
    seed_base: u32,
) {
    let w_t = (whorl_idx as f32 / 13.0).clamp(0.0, 1.0);
    let whorl_scale = 1.0 + (0.62 - 1.0) * w_t;
    for k in 0..count {
        let sd = seed_base.wrapping_add(k.wrapping_mul(73));
        let h0 = spruce_hash(sd);
        let h1 = spruce_hash(sd.wrapping_add(11));
        let h2 = spruce_hash(sd.wrapping_add(23));
        let h3 = spruce_hash(sd.wrapping_add(37));
        let h4 = spruce_hash(sd.wrapping_add(53));
        let u = t_start + (t_end - t_start) * ((k as f32 + h0 * 0.85) / count.max(1) as f32).clamp(0.0, 1.0);
        // Quadratic Bezier evaluation & tangent along the real woody branch curve
        let omp = 1.0 - u;
        let axis_p = p0 * (omp * omp) + p1 * (2.0 * omp * u) + p2 * (u * u);
        let tang = ((p1 - p0) * (2.0 * omp) + (p2 - p1) * (2.0 * u)).normalize_or(Vec3::X);
        let ref_up = if tang.y.abs() > 0.92 { Vec3::X } else { Vec3::Y };
        let right = tang.cross(ref_up).normalize_or(Vec3::Z);
        let up = right.cross(tang).normalize_or(Vec3::Y);

        // Botanical Fibonacci golden-angle phyllotaxis spiral (zero clumping or bald gaps)
        let roll = k as f32 * 2.3999632 + (h1 - 0.5) * 0.42;
        let radial = right * roll.cos() + up * roll.sin();
        let splay = (splay_min_deg + h2 * splay_span_deg).to_radians();
        let dir = (tang * splay.cos() + radial * splay.sin()).normalize_or(radial);

        let rad_off = rad_off_min + (rad_off_max - rad_off_min) * h3;
        let base_p = axis_p + radial * rad_off;
        let len = (len_min + (len_max - len_min) * h4) * whorl_scale;
        let hw = (hw_min + (hw_max - hw_min) * h0) * (0.76 + 0.24 * whorl_scale);

        // Alternate blade width plane around needle axis so strands read crisp from every angle
        let side_ref = if dir.y.abs() > 0.90 { right } else { Vec3::Y };
        let side0 = dir.cross(side_ref).normalize_or(right);
        let side1 = dir.cross(side0).normalize_or(up);
        let blade_ang = (k as f32 * 1.13 + h2) * std::f32::consts::PI;
        let side = (side0 * blade_ang.cos() + side1 * blade_ang.sin()).normalize_or(side0);

        emit_needle_blade(nv, ni, base_p, dir, side, len, hw, h4);
        if k % 3 == 0 {
            emit_needle_blade(nv_mid, ni_mid, base_p, dir, side, len * 1.06, hw * 1.40, h4);
        }
        if k % 9 == 0 {
            emit_needle_blade(nv_lo, ni_lo, base_p, dir, side, len * 1.12, hw * 1.95, h4);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_needle_tip_rosette(
    nv: &mut Vec<Vertex>,
    ni: &mut Vec<u32>,
    nv_mid: &mut Vec<Vertex>,
    ni_mid: &mut Vec<u32>,
    nv_lo: &mut Vec<Vertex>,
    ni_lo: &mut Vec<u32>,
    tip_p: Vec3,
    prev_p: Vec3,
    count: u32,
    whorl_idx: usize,
    seed_base: u32,
) {
    let w_t = (whorl_idx as f32 / 13.0).clamp(0.0, 1.0);
    let whorl_scale = 1.0 + (0.64 - 1.0) * w_t;
    let tang = (tip_p - prev_p).normalize_or(Vec3::X);
    let ref_up = if tang.y.abs() > 0.92 { Vec3::X } else { Vec3::Y };
    let right = tang.cross(ref_up).normalize_or(Vec3::Z);
    let up = right.cross(tang).normalize_or(Vec3::Y);

    for k in 0..count {
        let sd = seed_base.wrapping_add(k.wrapping_mul(101)).wrapping_add(5003);
        let h0 = spruce_hash(sd);
        let h1 = spruce_hash(sd.wrapping_add(13));
        let h2 = spruce_hash(sd.wrapping_add(29));
        let roll = k as f32 * 2.3999632 + (h0 - 0.5) * 0.35;
        let radial = right * roll.cos() + up * roll.sin();
        let cone = (16.0 + h1 * 38.0).to_radians();
        let dir = (tang * cone.cos() + radial * cone.sin()).normalize_or(tang);
        let len = (0.062 + 0.056 * h2) * whorl_scale;
        let hw = (0.0045 + 0.0028 * h0) * (0.78 + 0.22 * whorl_scale);
        let base_p = tip_p + radial * (0.006 + 0.015 * h1) - tang * (0.022 * h0);

        let side_ref = if dir.y.abs() > 0.90 { right } else { Vec3::Y };
        let side0 = dir.cross(side_ref).normalize_or(right);
        let side1 = dir.cross(side0).normalize_or(up);
        let blade_ang = (k as f32 * 1.37 + h1) * std::f32::consts::PI;
        let side = (side0 * blade_ang.cos() + side1 * blade_ang.sin()).normalize_or(side0);

        let fresh_seed = 0.55 + 0.45 * h2;
        emit_needle_blade(nv, ni, base_p, dir, side, len, hw, fresh_seed);
        if k % 3 == 0 {
            emit_needle_blade(nv_mid, ni_mid, base_p, dir, side, len * 1.06, hw * 1.40, fresh_seed);
        }
        if k % 9 == 0 {
            emit_needle_blade(nv_lo, ni_lo, base_p, dir, side, len * 1.12, hw * 1.95, fresh_seed);
        }
    }
}

/// Photorealistic 14-whorl 3-level branching spruce tree for unit scale (`sc = 1.0`):
/// Returns `(trunk_limbs_cones, bottlebrush_foliage, needles_hi, needles_mid, needles_lo)`.
pub fn make_spruce_tree() -> (MeshData, MeshData, MeshData, MeshData, MeshData) {
    // --- Gnarled buttressed trunk, 3-level woody limbs & hanging pine cones ---
    let mut tv = Vec::new();
    let mut ti = Vec::new();
    let rings = 12u32;
    let sides = 14u32;
    for r in 0..=rings {
        let vt = r as f32 / rings as f32;
        let y = -0.35 + vt * 7.63; // -0.35 .. 7.28
        let taper = (1.0 - vt).max(0.0);
        let base_rad = 0.032 + 0.25 * taper.powf(0.86);
        let flare_w = if y < 1.15 { ((1.15 - y) / 1.50).clamp(0.0, 1.0).powi(2) } else { 0.0 };
        let curve_x = (vt * 4.5).sin() * 0.04;
        let curve_z = (vt * 3.1).cos() * 0.025;
        for s in 0..=sides {
            let u = s as f32 / sides as f32;
            let a = u * TAU;
            let lobe = 1.0 + flare_w * (0.42 + 0.28 * (a * 5.0).cos());
            let rad = base_rad * lobe;
            let ca = a.cos();
            let sa = a.sin();
            tv.push(Vertex {
                position: [ca * rad + curve_x, y, sa * rad + curve_z],
                normal: Vec3::new(ca, 0.08, sa).normalize_or(Vec3::Y).to_array(),
                uv: [u * 2.5, vt * 6.0],
            });
        }
    }
    let stride = sides + 1;
    for r in 0..rings {
        for s in 0..sides {
            let a = r * stride + s;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            ti.extend_from_slice(&[a, b, d, a, d, c]);
        }
    }

    // (pts, whorl_idx, seed_id, sleeve_cnt, tip_rosette_cnt, kind: 0=primary, 1=secondary, 2=tertiary_droop)
    let mut branch_segs: Vec<([Vec3; 3], usize, u32, u32, u32, u8)> = Vec::with_capacity(960);

    let sub_ang_rad = 42.0_f32.to_radians();
    for w in 0..SPRUCE_WHORLS.len() {
        let (_, n_boughs, _, _, _, _) = SPRUCE_WHORLS[w];
        let r_start = (0.056 - w as f32 * 0.003).max(0.022);
        let r_end = 0.010_f32;
        let p_sleeve = (160.0 - (w as f32 / 13.0) * 80.0).round() as u32;
        for b in 0..n_boughs {
            let (ang, parent_len, _, _) = spruce_bough_spec(w, b);
            let p_a = spruce_bough_point(w, b, 0.0);
            let p_b = spruce_bough_point(w, b, 0.48);
            let p_c = spruce_bough_point(w, b, 0.98);
            let sd_p = (w as u32).wrapping_mul(1999).wrapping_add(b.wrapping_mul(277)).wrapping_add(5);
            branch_segs.push(([p_a, p_b, p_c], w, sd_p, p_sleeve, 20, 0));

            if w < 12 {
                let limb_pts = [
                    p_a - Vec3::Y * 0.04,
                    spruce_bough_point(w, b, 0.24) - Vec3::Y * 0.04,
                    p_b - Vec3::Y * 0.04,
                    spruce_bough_point(w, b, 0.72) - Vec3::Y * 0.04,
                ];
                push_tapered_tube(&mut tv, &mut ti, &limb_pts, r_start, r_end, 5);
            }

            // Hanging sculpted spruce pine cones tucked beneath whorls 3..10
            if (3..=10).contains(&w) && (w as u32 + b) % 3 == 0 {
                let cone_anchor = spruce_bough_point(w, b, 0.54 + 0.16 * spruce_hash(sd_p + 19)) - Vec3::Y * 0.055;
                let cone_sc = 0.90 + 0.35 * spruce_hash(sd_p + 29);
                push_pine_cone(&mut tv, &mut ti, cone_anchor, cone_sc);
            }

            // Level-3 drooping feathery tertiary spruce shootlets off primary limbs (whorls 0..7)
            if w < 7 {
                for (ti_i, &t_drop) in [0.56_f32, 0.82_f32].iter().enumerate() {
                    let origin = spruce_bough_point(w, b, t_drop);
                    let side_sign = if (b + ti_i as u32) % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
                    let sd_t = sd_p.wrapping_add((ti_i as u32) * 149 + 7001);
                    let drop_ang = ang + side_sign * (0.28 + 0.18 * spruce_hash(sd_t));
                    let out_dir = Vec3::new(drop_ang.cos(), 0.0, drop_ang.sin());
                    let d_len = 0.28 + 0.16 * spruce_hash(sd_t + 3);
                    let d_drop = 0.24 + 0.14 * spruce_hash(sd_t + 7);
                    let t0 = origin;
                    let t1 = t0 + out_dir * (d_len * 0.52) - Vec3::Y * (d_drop * 0.44);
                    let t2 = t0 + out_dir * d_len - Vec3::Y * d_drop;
                    branch_segs.push(([t0, t1, t2], w, sd_t, 58, 10, 2));
                }
            }

            // Extended forked secondary woody sub-branches up to whorl 11
            let (t_forks, sub_sleeve, sub_tip): (&[f32], u32, u32) = if w < 5 {
                (&[0.22, 0.48, 0.74], 96, 16)
            } else if w < 9 {
                (&[0.30, 0.62], 74, 14)
            } else if w < 11 {
                (&[0.45], 52, 10)
            } else {
                (&[], 0, 0)
            };
            for (pi, &t_fork) in t_forks.iter().enumerate() {
                let origin = spruce_bough_point(w, b, t_fork);
                for (si, &sign) in [-1.0_f32, 1.0_f32].iter().enumerate() {
                    let sd_s = sd_p.wrapping_add((pi as u32) * 89 + (si as u32) * 41 + 313);
                    let sub_frac = 0.36 + 0.16 * spruce_hash(sd_s) - (pi as f32 * 0.055);
                    let sub_len = (parent_len * sub_frac).max(0.24);
                    let sub_ang = ang + sign * sub_ang_rad + (spruce_hash(sd_s + 7) - 0.5) * 0.14;
                    let dir = Vec3::new(sub_ang.cos(), 0.0, sub_ang.sin());
                    let s0 = origin - Vec3::Y * 0.025;
                    let s1 = s0 + dir * (sub_len * 0.52) - Vec3::Y * (sub_len * 0.06);
                    let s2 = s0 + dir * sub_len - Vec3::Y * (sub_len * 0.16);
                    push_tapered_tube(&mut tv, &mut ti, &[s0, s1, s2], 0.020, 0.008, 4);
                    let sp0 = origin;
                    let sp1 = s1 + Vec3::Y * 0.025;
                    let sp2 = s2 + Vec3::Y * 0.025;
                    branch_segs.push(([sp0, sp1, sp2], w, sd_s, sub_sleeve, sub_tip, 1));

                    // Outer secondary bough drooping tertiary shootlet (whorls 0..7)
                    if w < 7 && pi >= 1 {
                        let mid = sp0 * 0.1225 + sp1 * 0.455 + sp2 * 0.4225; // u=0.65
                        let sd_td = sd_s.wrapping_add(901);
                        let d_ang = sub_ang + sign * 0.22;
                        let out_dir = Vec3::new(d_ang.cos(), 0.0, d_ang.sin());
                        let d_len = 0.26 + 0.14 * spruce_hash(sd_td);
                        let d_drop = 0.22 + 0.14 * spruce_hash(sd_td + 5);
                        branch_segs.push((
                            [mid, mid + out_dir * (d_len * 0.52) - Vec3::Y * (d_drop * 0.44), mid + out_dir * d_len - Vec3::Y * d_drop],
                            w,
                            sd_td,
                            52,
                            10,
                            2,
                        ));
                    }
                }
            }
        }
    }

    // --- Slim interior 3D bottlebrush core (outer silhouette is pure 3D swaying needles!) ---
    let mut fv = Vec::new();
    let mut fi = Vec::new();
    let roll_rad = 58.0_f32.to_radians();
    let sub_frond_tilt = 32.0_f32.to_radians();

    for w in 0..SPRUCE_WHORLS.len() {
        let (_, n_boughs, _, _, _, frond_width) = SPRUCE_WHORLS[w];
        for b in 0..n_boughs {
            let (ang, _, _, _) = spruce_bough_spec(w, b);
            let fwd = Vec3::new(ang.cos(), 0.0, ang.sin());
            let side = Vec3::new(-ang.sin(), 0.0, ang.cos());

            let p_main = [
                spruce_bough_point(w, b, 0.06),
                spruce_bough_point(w, b, 0.38),
                spruce_bough_point(w, b, 0.72),
                spruce_bough_point(w, b, 1.02),
            ];
            let axis = (p_main[3] - p_main[0]).normalize_or(fwd);
            let up_main = side.cross(axis).normalize_or(Vec3::Y);
            let up_main = if up_main.y < 0.0 { -up_main } else { up_main };

            push_curved_frond(&mut fv, &mut fi, &p_main, side, up_main, frond_width * 0.35, 0.10 * frond_width);
            for &sign in &[-1.0_f32, 1.0_f32] {
                let roll = sign * roll_rad;
                let rc = roll.cos();
                let rs = roll.sin();
                let r_side = (side * rc + up_main * rs).normalize_or(side);
                let r_up = (up_main * rc - side * rs).normalize_or(up_main);
                push_curved_frond(&mut fv, &mut fi, &p_main, r_side, r_up, frond_width * 0.30, 0.05 * frond_width);
            }

            if w < 8 {
                for &sign in &[-1.0_f32, 1.0_f32] {
                    let yaw_off = sign * 0.56;
                    let rot_yaw = glam::Mat3::from_rotation_y(yaw_off);
                    let p_base = spruce_bough_point(w, b, 0.30);
                    let p_mid = spruce_bough_point(w, b, 0.60);
                    let p_tip = spruce_bough_point(w, b, 0.86);
                    let p_sub = [
                        p_base,
                        p_base + rot_yaw * (p_mid - p_base),
                        p_base + rot_yaw * (p_tip - p_base),
                    ];
                    let s_axis = (p_sub[2] - p_sub[0]).normalize_or(fwd);
                    let s_side_flat = Vec3::new(-s_axis.z, 0.0, s_axis.x).normalize_or(side);
                    let s_up_flat = s_side_flat.cross(s_axis).normalize_or(Vec3::Y);
                    let s_up_flat = if s_up_flat.y < 0.0 { -s_up_flat } else { s_up_flat };
                    let roll = sign * sub_frond_tilt;
                    let rc = roll.cos();
                    let rs = roll.sin();
                    let s_side = (s_side_flat * rc + s_up_flat * rs).normalize_or(s_side_flat);
                    let s_up = (s_up_flat * rc - s_side_flat * rs).normalize_or(s_up_flat);
                    push_curved_frond(&mut fv, &mut fi, &p_sub, s_side, s_up, frond_width * 0.27, 0.05 * frond_width);
                }
            }
        }
    }

    // Crown apex leader tuft
    for k in 0..5u32 {
        let a = (k as f32 / 5.0) * TAU + 0.35;
        let lean = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos());
        let p_top = [
            Vec3::new(lean.x * 0.03, 6.72, lean.z * 0.03),
            Vec3::new(lean.x * 0.05, 7.12, lean.z * 0.05),
            Vec3::new(lean.x * 0.02, 7.50, lean.z * 0.02),
        ];
        push_curved_frond(&mut fv, &mut fi, &p_top, side, lean, 0.22, 0.025);
    }

    // --- ~83K Hero, ~27.6K Mid, ~9.2K Low razor-fine 3D needle blades ---
    let mut nv: Vec<Vertex> = Vec::with_capacity(260_000);
    let mut ni: Vec<u32> = Vec::with_capacity(260_000);
    let mut nv_mid: Vec<Vertex> = Vec::with_capacity(90_000);
    let mut ni_mid: Vec<u32> = Vec::with_capacity(90_000);
    let mut nv_lo: Vec<Vertex> = Vec::with_capacity(32_000);
    let mut ni_lo: Vec<u32> = Vec::with_capacity(32_000);

    for &(pts, w, sd, sleeve_cnt, tip_cnt, kind) in &branch_segs {
        let (t0, t1, rmin, rmax, lmin, lmax, hwmin, hwmax, smin, sspan) = match kind {
            0 => (0.12, 1.02, 0.015, 0.062, 0.078, 0.146, 0.0048, 0.0084, 34.0, 34.0),
            1 => (0.08, 1.02, 0.012, 0.044, 0.075, 0.138, 0.0046, 0.0078, 34.0, 34.0),
            _ => (0.06, 1.02, 0.008, 0.028, 0.060, 0.112, 0.0044, 0.0074, 28.0, 38.0),
        };
        push_needle_hair_sleeve(
            &mut nv, &mut ni, &mut nv_mid, &mut ni_mid, &mut nv_lo, &mut ni_lo,
            pts[0], pts[1], pts[2], t0, t1, sleeve_cnt, w, rmin, rmax, lmin, lmax, hwmin, hwmax, smin, sspan, sd,
        );
        push_needle_tip_rosette(
            &mut nv, &mut ni, &mut nv_mid, &mut ni_mid, &mut nv_lo, &mut ni_lo,
            pts[2], pts[1], tip_cnt, w, sd.wrapping_add(777),
        );
    }

    // 1,600 dense ultra-fine crown apex leader needle hairs + 32 tip rosette needles
    push_needle_hair_sleeve(
        &mut nv, &mut ni, &mut nv_mid, &mut ni_mid, &mut nv_lo, &mut ni_lo,
        Vec3::new(0.0, 6.72, 0.0), Vec3::new(0.0, 7.14, 0.0), Vec3::new(0.0, 7.54, 0.0),
        0.02, 1.0, 1600, 13, 0.008, 0.036, 0.062, 0.112, 0.0042, 0.0068, 22.0, 34.0, 99991,
    );
    push_needle_tip_rosette(
        &mut nv, &mut ni, &mut nv_mid, &mut ni_mid, &mut nv_lo, &mut ni_lo,
        Vec3::new(0.0, 7.54, 0.0), Vec3::new(0.0, 7.14, 0.0), 32, 13, 99997,
    );

    (
        MeshData { vertices: tv, indices: ti },
        MeshData { vertices: fv, indices: fi },
        MeshData { vertices: nv, indices: ni },
        MeshData { vertices: nv_mid, indices: ni_mid },
        MeshData { vertices: nv_lo, indices: ni_lo },
    )
}

/// Bough-draped Christmas light garland for a unit (`sc=1.0`) 14-whorl branching spruce (`SPRUCE_WHORLS`).
/// Returns `(cord_mesh, bulbs_mesh)`:
/// - `cord_mesh`: dark insulated wire catenary-swagged between real outer boughs across 9 loops.
/// - `bulbs_mesh`: 210 jewel-toned teardrop bulbs hung evenly along the wire with saturated RGB in `normal`.
pub fn make_tree_light_garland() -> (MeshData, MeshData) {
    let loops: [(usize, u32, f32); 9] = [
        (0, 32, 0.86),
        (1, 30, 0.86),
        (2, 28, 0.86),
        (4, 26, 0.86),
        (5, 24, 0.85),
        (7, 22, 0.85),
        (9, 20, 0.84),
        (11, 16, 0.84),
        (12, 12, 0.84),
    ];

    let mut cord_pts: Vec<Vec3> = Vec::new();
    let mut loop_polylines: Vec<Vec<Vec3>> = Vec::with_capacity(loops.len());
    for (li, &(whorl_idx, _, t_anchor)) in loops.iter().enumerate() {
        let n_boughs = SPRUCE_WHORLS[whorl_idx].1;
        let mut anchors: Vec<(f32, Vec3)> = (0..n_boughs)
            .map(|b| {
                let p = spruce_bough_point(whorl_idx, b, t_anchor) + Vec3::Y * 0.045;
                (p.z.atan2(p.x), p)
            })
            .collect();
        anchors.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut lp: Vec<Vec3> = Vec::with_capacity(anchors.len() * 4 + 1);
        for ai in 0..anchors.len() {
            let p0 = anchors[ai].1;
            let p1 = anchors[(ai + 1) % anchors.len()].1;
            for sub in 0..4u32 {
                let u = sub as f32 / 4.0;
                let mut p = p0.lerp(p1, u);
                p.y -= 0.07 * (u * std::f32::consts::PI).sin();
                lp.push(p);
            }
        }
        if let Some(&first) = lp.first() {
            lp.push(first);
        }

        if li > 0 {
            if let (Some(&prev), Some(&first)) = (cord_pts.last(), lp.first()) {
                for r_step in 1..=2 {
                    let u = r_step as f32 / 3.0;
                    cord_pts.push(prev.lerp(first, u));
                }
            }
        }
        cord_pts.extend_from_slice(&lp);
        loop_polylines.push(lp);
    }
    let cord_mesh = make_tube_polyline(&cord_pts, 0.017, 5);

    let cols: [[f32; 3]; 5] = [
        [1.00, 0.02, 0.01], // Ruby
        [0.01, 0.96, 0.08], // Emerald
        [1.00, 0.50, 0.01], // Golden Amber
        [0.02, 0.24, 1.00], // Sapphire
        [0.96, 0.03, 0.66], // Berry Magenta
    ];
    let total_bulbs: u32 = loops.iter().map(|&(_, n, _)| n).sum();
    let sides = 6u32;
    let mut bv = Vec::with_capacity((total_bulbs * (sides * 3 + 1)) as usize);
    let mut bi = Vec::with_capacity((total_bulbs * (sides * 2 + sides) * 3) as usize);

    let mut k = 0u32;
    for (&(_, n_bulbs, _), lp) in loops.iter().zip(loop_polylines.iter()) {
        if lp.len() < 2 {
            continue;
        }
        let mut cum: Vec<f32> = Vec::with_capacity(lp.len());
        cum.push(0.0);
        for s in 1..lp.len() {
            cum.push(cum[s - 1] + lp[s].distance(lp[s - 1]));
        }
        let total_len = (*cum.last().unwrap()).max(1e-4);

        for bi_idx in 0..n_bulbs {
            let target_d = (bi_idx as f32 / n_bulbs as f32) * total_len;
            let mut seg_i = 0usize;
            while seg_i + 1 < cum.len() && cum[seg_i + 1] < target_d {
                seg_i += 1;
            }
            let d0 = cum[seg_i];
            let d1 = cum[(seg_i + 1).min(cum.len() - 1)];
            let u = ((target_d - d0) / (d1 - d0).max(1e-5)).clamp(0.0, 1.0);
            let wire_pt = lp[seg_i].lerp(lp[(seg_i + 1).min(lp.len() - 1)], u);
            let anchor = wire_pt - Vec3::Y * 0.035;
            let col = cols[(k % 5) as usize];
            let phase = (k as f32 * 1.17) % TAU;
            k += 1;

            // 3 rings + bottom tip for a hanging 6-sided teardrop bulb (r_belly=0.058, height~0.115)
            let r_top = bv.len() as u32;
            let ring_defs = [(0.036_f32, 0.016_f32, 0.0_f32), (0.004, 0.058, 0.72), (-0.038, 0.046, 1.0)];
            for &(dy, rad, core) in &ring_defs {
                for s in 0..sides {
                    let sa = (s as f32 / sides as f32) * TAU;
                    bv.push(Vertex {
                        position: [anchor.x + sa.cos() * rad, anchor.y + dy, anchor.z + sa.sin() * rad],
                        normal: col,
                        uv: [phase, core],
                    });
                }
            }
            let tip_idx = bv.len() as u32;
            bv.push(Vertex {
                position: [anchor.x, anchor.y - 0.079, anchor.z],
                normal: col,
                uv: [phase, 0.32],
            });

            for ring in 0..2u32 {
                let a_base = r_top + ring * sides;
                let b_base = a_base + sides;
                for s in 0..sides {
                    let sn = (s + 1) % sides;
                    bi.extend_from_slice(&[a_base + s, a_base + sn, b_base + sn, a_base + s, b_base + sn, b_base + s]);
                }
            }
            let low_base = r_top + 2 * sides;
            for s in 0..sides {
                let sn = (s + 1) % sides;
                bi.extend_from_slice(&[low_base + s, low_base + sn, tip_idx]);
            }
        }
    }

    (cord_mesh, MeshData { vertices: bv, indices: bi })
}
/// Each flake's 4 corners share `position = base_offset` and encode `(corner_x, corner_y, size)` in `normal`.
pub fn make_snowfield(count: u32) -> MeshData {
    let mut v = Vec::with_capacity((count * 4) as usize);
    let mut i = Vec::with_capacity((count * 6) as usize);
    let hash = |n: u32| -> f32 {
        let mut x = n.wrapping_mul(747796405).wrapping_add(2891336453);
        x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737);
        x = (x >> 22) ^ x;
        (x as f32) / (u32::MAX as f32)
    };
    let corners = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let uvs = [[0.0_f32, 1.0_f32], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    for k in 0..count {
        let ox = hash(k * 4 + 1) * 34.0;
        let oy = hash(k * 4 + 2) * 16.0;
        let oz = hash(k * 4 + 3) * 34.0;
        let sz = 0.028 + hash(k * 4 + 4) * 0.034;
        let base = v.len() as u32;
        for c in 0..4 {
            v.push(Vertex {
                position: [ox, oy, oz],
                normal: [corners[c].0, corners[c].1, sz],
                uv: uvs[c],
            });
        }
        i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    MeshData { vertices: v, indices: i }
}
