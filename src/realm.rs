use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3};

use crate::renderer::{DrawCmd, FrameUniform, MeshId};
use crate::scene::Interactable;
use crate::state::{GameState, InteractAction, RideState};
use crate::textures::TexId;
use crate::world::{Obstacle, SurfaceKind, WallSegment};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RealmId {
    ClockworkIsle,
    SolarisAtoll,
}

impl RealmId {
    pub const ALL: [RealmId; 2] = [Self::ClockworkIsle, Self::SolarisAtoll];

    pub fn id_str(self) -> &'static str {
        match self {
            Self::ClockworkIsle => "clockwork-isle",
            Self::SolarisAtoll => "solaris-atoll",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "clockwork-isle" | "clockwork" => Some(Self::ClockworkIsle),
            "solaris-atoll" | "solaris" => Some(Self::SolarisAtoll),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::ClockworkIsle => "Clockwork Isle",
            Self::SolarisAtoll => "Solaris Sun-Atoll",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::ClockworkIsle => "A Steampunk Winter's Tale · Yule Edition",
            Self::SolarisAtoll => "A Sunlit Desert Sandstone Archipelago",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            Self::ClockworkIsle => "Three winters ago, Master Artificer Aldous Vance vanished into the twilight, leaving the Clockwork Isle suspended at the edge of dusk. Walk its silent piers, study its forgotten instruments, and uncover what still sleeps beneath the copper spires.",
            Self::SolarisAtoll => "Across a turquoise lagoon of warm sandstone mesas and swaying palms, the Solar Architects left four slumbering sun-mechanisms guarding the Sunken Sun-Vault. Follow the breeze, listen to the desert chimes, and wake the Golden Obelisk.",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Self::ClockworkIsle => "⚙️",
            Self::SolarisAtoll => "☀️",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&r| r == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BiomeAtmosphere {
    pub sky_top: [f32; 4],       // rgb = zenith, w = star_density (0=day, 1=twilight, 2=space)
    pub sky_mid: [f32; 4],       // rgb = mid sky, w = cloud_cover
    pub sky_hor: [f32; 4],       // rgb = horizon, w = aurora_enabled (0=off, 1=on)
    pub water_deep: [f32; 4],    // rgb = deep water, w = snow_cover (0=none, 1=winter)
    pub water_shallow: [f32; 4], // rgb = shallow water, w = wet_shore
    pub terrain_rock: [f32; 4],  // rgb = cliff rock tint, w = sand_tint_mix (0=winter turf, 1=desert sand)
}

impl BiomeAtmosphere {
    pub fn clockwork_winter(dawn: f32) -> Self {
        let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
        Self {
            sky_top: [
                lerp(0.025, 0.16, dawn),
                lerp(0.06, 0.38, dawn),
                lerp(0.16, 0.72, dawn),
                1.0,
            ],
            sky_mid: [
                lerp(0.16, 0.21, dawn) * (1.0 - dawn) + 0.76 * dawn,
                lerp(0.21, 0.50, dawn),
                lerp(0.38, 0.42, dawn),
                1.0,
            ],
            sky_hor: [
                lerp(0.98, 1.32, dawn),
                lerp(0.56, 0.90, dawn),
                lerp(0.28, 0.50, dawn),
                1.0,
            ],
            water_deep: [0.008, 0.032, 0.082, 1.0],
            water_shallow: [0.045, 0.24, 0.28, 1.0],
            terrain_rock: [0.24, 0.22, 0.20, 0.0],
        }
    }

    pub fn solaris_desert(dawn: f32) -> Self {
        let d = dawn.clamp(0.0, 1.0);
        Self {
            sky_top: [0.10 + 0.05 * d, 0.36 + 0.08 * d, 0.72 + 0.06 * d, 0.08],
            sky_mid: [0.58 + 0.08 * d, 0.64 + 0.06 * d, 0.78 - 0.04 * d, 0.55],
            sky_hor: [1.18 + 0.12 * d, 0.84 + 0.10 * d, 0.48 + 0.08 * d, 0.0],
            water_deep: [0.015, 0.14, 0.24, 0.0],
            water_shallow: [0.08, 0.56, 0.58, 0.45],
            terrain_rock: [0.72, 0.46, 0.30, 1.0],
        }
    }
}

#[derive(Debug, Clone)]
pub struct MapPath {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub width: f32,
    pub color: [u8; 4],
}

#[derive(Debug, Clone)]
pub struct MapNode {
    pub pos: [f32; 2],
    pub radius: f32,
    pub label: &'static str,
    pub dot_color: [u8; 3],
    pub lit: bool,
}

#[derive(Debug, Clone)]
pub struct RealmMapSpec {
    pub bounds_min: [f32; 2],
    pub bounds_max: [f32; 2],
    pub water_bg: [u8; 3],
    pub land_fill: [u8; 3],
    pub paths: Vec<MapPath>,
    pub nodes: Vec<MapNode>,
    pub relic_coords: Vec<([f32; 2], bool)>,
    pub legend: Vec<([u8; 3], &'static str)>,
}

pub trait Realm {
    fn id(&self) -> RealmId;
    fn spawn_pose(&self) -> (Vec3, f32);
    fn conduit_labels(&self) -> [&'static str; 4];
    fn terrain_height(&self, x: f32, z: f32, bridge_lowered: bool) -> f32;
    fn is_walkable(&self, x: f32, z: f32, bridge_lowered: bool) -> bool;
    fn surface_kind(&self, x: f32, z: f32, bridge_lowered: bool) -> SurfaceKind;
    fn region_name(&self, x: f32, z: f32) -> &'static str;
    fn interactables(&self) -> &[Interactable];
    fn update_labels(&mut self, state: &GameState);
    fn step_animations(&mut self, dt: f32, state: &mut GameState);
    fn build_frame(
        &self,
        state: &GameState,
        t: f32,
        view_proj: Mat4,
        cam_pos: Vec3,
        hovered: Option<InteractAction>,
    ) -> (FrameUniform, Vec<DrawCmd>);
    fn map_spec(&self, state: &GameState) -> RealmMapSpec;
    fn cableway_pos(&self, progress: f32) -> Vec3;
    fn skiff_pose(&self, progress: f32, t: f32) -> (Vec3, f32);
    fn disembark_pose(&self, ride: RideState, bridge_lowered: bool) -> (Vec3, &'static str);
    fn organ_center(&self) -> [f32; 2];
    fn snowball_targets(&self) -> (Option<Vec3>, Option<Vec3>, Option<Vec3>);
    fn collide_snowball(&self, prev: Vec3, next: Vec3, bridge_lowered: bool) -> Option<(Vec3, Vec3)>;
}

/// Checks a moving snowball segment `prev -> next` against walls, pillar/building obstacles,
/// interactable AABBs, and finally terrain height. Returns `(hit_pos, outward_normal)`.
pub fn collide_snowball_geometry(
    prev: Vec3,
    next: Vec3,
    terrain_height: impl Fn(f32, f32) -> f32,
    obstacles: &[Obstacle],
    walls: &[WallSegment],
    interactables: &[Interactable],
) -> Option<(Vec3, Vec3)> {
    let seg = next - prev;
    let mid = (prev + next) * 0.5;
    let mut best: Option<(f32, Vec3, Vec3)> = None;
    let mut record = |frac: f32, pos: Vec3, norm: Vec3| {
        if norm.length_squared() < 1e-6 {
            return;
        }
        let n = norm.normalize();
        if best.map_or(true, |(bf, _, _)| frac < bf) {
            best = Some((frac, pos, n));
        }
    };

    // A. Walls & railings
    for w in walls {
        let dx = w.bx - w.ax;
        let dz = w.bz - w.az;
        let len_sq = (dx * dx + dz * dz).max(1e-6);
        let hit_r = w.radius + 0.22;
        for &(frac, pt) in &[(0.5_f32, mid), (1.0_f32, next)] {
            let st = (((pt.x - w.ax) * dx + (pt.z - w.az) * dz) / len_sq).clamp(0.0, 1.0);
            let px = w.ax + st * dx;
            let pz = w.az + st * dz;
            let dist = (pt.x - px).hypot(pt.z - pz);
            if dist < hit_r {
                let gy = terrain_height(px, pz);
                let wall_h = if w.radius >= 0.34 { 6.8 } else { 1.45 };
                if pt.y >= gy - 0.1 && pt.y <= gy + wall_h {
                    let mut n = Vec3::new(prev.x - px, 0.0, prev.z - pz).normalize_or_zero();
                    if n.length_squared() < 1e-6 {
                        let perp = Vec3::new(-dz, 0.0, dx).normalize_or_zero();
                        n = if perp.dot(prev - Vec3::new(px, prev.y, pz)) >= 0.0 {
                            perp
                        } else {
                            -perp
                        };
                    }
                    if n.length_squared() < 1e-6 {
                        n = Vec3::Z;
                    }
                    record(frac, Vec3::new(px, pt.y, pz) + n * (w.radius + 0.03), n);
                    break;
                }
            }
        }
    }

    // B. Circular obstacles (columns, spires, lighthouse, snowmen, pavilions)
    for o in obstacles {
        let hit_r = o.radius + 0.20;
        let h = (o.radius * 4.2).clamp(2.2, 13.0);
        for &(frac, pt) in &[(0.5_f32, mid), (1.0_f32, next)] {
            let dist = (pt.x - o.x).hypot(pt.z - o.z);
            if dist < hit_r {
                let gy = terrain_height(o.x, o.z);
                if pt.y >= gy - 0.1 && pt.y <= gy + h {
                    let mut n = Vec3::new(prev.x - o.x, 0.0, prev.z - o.z).normalize_or_zero();
                    if n.length_squared() < 1e-6 {
                        n = Vec3::new(pt.x - o.x, 0.0, pt.z - o.z).normalize_or_zero();
                    }
                    if n.length_squared() < 1e-6 {
                        n = Vec3::Z;
                    }
                    record(frac, Vec3::new(o.x, pt.y, o.z) + n * (o.radius + 0.03), n);
                    break;
                }
            }
        }
    }

    // C. Enabled interactable AABBs (consoles, lecterns, valves, organs, etc.)
    for item in interactables {
        if !item.enabled {
            continue;
        }
        let bmin = item.min - Vec3::splat(0.10);
        let bmax = item.max + Vec3::splat(0.10);
        let mut tmin = 0.0_f32;
        let mut tmax = 1.0_f32;
        let mut hit_normal = Vec3::Y;
        let mut hit = true;
        for axis in 0..3 {
            let d = seg[axis];
            let o = prev[axis];
            if d.abs() < 1e-6 {
                if o < bmin[axis] || o > bmax[axis] {
                    hit = false;
                    break;
                }
            } else {
                let inv = 1.0 / d;
                let mut t1 = (bmin[axis] - o) * inv;
                let mut t2 = (bmax[axis] - o) * inv;
                let mut n_sign = -1.0_f32;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                    n_sign = 1.0;
                }
                if t1 > tmin {
                    tmin = t1;
                    hit_normal = Vec3::ZERO;
                    hit_normal[axis] = n_sign;
                }
                tmax = tmax.min(t2);
                if tmin > tmax {
                    hit = false;
                    break;
                }
            }
        }
        if hit && (0.0..=1.0).contains(&tmin) {
            record(tmin, prev + seg * tmin + hit_normal * 0.015, hit_normal);
        }
    }

    if let Some((_, pos, norm)) = best {
        return Some((pos, norm));
    }

    // D. Terrain & decks
    let gy = terrain_height(next.x, next.z);
    if next.y <= gy + 0.10 && gy > 0.25 {
        let eps = 0.35_f32;
        let hx = terrain_height(next.x - eps, next.z) - terrain_height(next.x + eps, next.z);
        let hz = terrain_height(next.x, next.z - eps) - terrain_height(next.x, next.z + eps);
        let n = Vec3::new(hx, 2.0 * eps, hz).normalize_or_zero();
        let norm = if n.length_squared() < 1e-6 { Vec3::Y } else { n };
        return Some((Vec3::new(next.x, gy + 0.04, next.z), norm));
    }

    None
}

/// Shared draw emission for in-flight snowballs, surface splatter decals, burst puffs, and ocean splash ring.
pub fn push_snowball_fx_draws(draws: &mut Vec<DrawCmd>, state: &GameState, tint: [f32; 3]) {
    let tr = |p: Vec3, s: Vec3| Mat4::from_scale_rotation_translation(s, Quat::IDENTITY, p);

    for sb in &state.snowballs {
        draws.push(
            DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(sb.pos, Vec3::splat(0.20)))
                .color(tint[0], tint[1], tint[2], 1.0)
                .emissive(tint[0] * 0.85, tint[1] * 0.90, tint[2] * 0.95, 0.22)
                .pbr(0.0, 0.72)
                .no_shadow(),
        );
    }

    for splat in &state.snow_splats {
        let fade = (1.0 - ((splat.age - 21.0).max(0.0) / 3.0)).clamp(0.0, 1.0);
        if fade <= 0.02 {
            continue;
        }
        let n = splat.normal.normalize_or_zero();
        let n = if n.length_squared() < 1e-6 { Vec3::Y } else { n };
        let rot = if n.dot(Vec3::Y) < -0.999 {
            Quat::from_rotation_x(PI)
        } else {
            Quat::from_rotation_arc(Vec3::Y, n)
        };
        let r = splat.radius * fade;
        let center = splat.pos + n * 0.025;
        draws.push(
            DrawCmd::opaque(
                MeshId::SphereLo,
                TexId::White,
                Mat4::from_scale_rotation_translation(Vec3::new(r, 0.045 * fade, r), rot, center),
            )
            .color(tint[0], tint[1], tint[2], 1.0)
            .pbr(0.0, 0.82)
            .no_shadow(),
        );
        // 3 organic splatter satellite lobes oriented in the surface tangent plane
        let t_x = rot * Vec3::X;
        let t_z = rot * Vec3::Z;
        for lobe in 0..3 {
            let ang = splat.seed * 6.283 + lobe as f32 * (TAU / 3.0) + (lobe as f32 * 0.57).sin() * 0.55;
            let dist = r * (0.78 + ((splat.seed * 13.7 + lobe as f32 * 3.1).sin() * 0.5 + 0.5) * 0.52);
            let lr = r * (0.28 + ((splat.seed * 7.3 + lobe as f32 * 2.3).cos() * 0.5 + 0.5) * 0.20);
            let lp = center + t_x * (ang.cos() * dist) + t_z * (ang.sin() * dist);
            draws.push(
                DrawCmd::opaque(
                    MeshId::SphereLo,
                    TexId::White,
                    Mat4::from_scale_rotation_translation(Vec3::new(lr, 0.032 * fade, lr), rot, lp),
                )
                .color(tint[0], tint[1], tint[2], 1.0)
                .pbr(0.0, 0.82)
                .no_shadow(),
            );
        }
    }

    for p in &state.snow_particles {
        let u = (p.age / p.life.max(0.05)).clamp(0.0, 1.0);
        let s = p.size * (1.0 - u * u);
        if s <= 0.01 {
            continue;
        }
        draws.push(
            DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(p.pos, Vec3::splat(s)))
                .color(tint[0], tint[1], tint[2], 1.0)
                .emissive(tint[0], tint[1], tint[2], 0.35 * (1.0 - u))
                .pbr(0.0, 0.78)
                .no_shadow(),
        );
    }

    if let Some((sp, rem)) = state.splash_pos {
        let u = (1.0 - rem / 0.9).clamp(0.0, 1.0);
        let r = 0.4 + u * 2.4;
        draws.push(
            DrawCmd::opaque(
                MeshId::Torus,
                TexId::White,
                Mat4::from_scale_rotation_translation(Vec3::new(r, 0.35, r), Quat::IDENTITY, Vec3::new(sp.x, 0.22, sp.z)),
            )
            .color(0.92, 0.97, 1.0, (1.0 - u) * 0.85)
            .emissive(0.85, 0.94, 1.0, 1.1 * (1.0 - u))
            .unlit()
            .translucent(),
        );
    }
}

/// BFS grid flood-fill verifying every enabled interactable is reachable from spawn
/// when the bridge is lowered.
pub fn validate_realm_reachability(realm: &dyn Realm) -> Result<usize, String> {
    let step = 0.75_f32;
    let min_x = -48.0_f32;
    let max_x = 48.0_f32;
    let min_z = -54.0_f32;
    let max_z = 44.0_f32;
    let nx = ((max_x - min_x) / step).round() as usize + 1;
    let nz = ((max_z - min_z) / step).round() as usize + 1;

    let to_cell = |x: f32, z: f32| -> Option<(usize, usize)> {
        if x < min_x || x > max_x || z < min_z || z > max_z {
            return None;
        }
        let ix = ((x - min_x) / step).round() as usize;
        let iz = ((z - min_z) / step).round() as usize;
        if ix < nx && iz < nz {
            Some((ix, iz))
        } else {
            None
        }
    };
    let to_world = |ix: usize, iz: usize| -> (f32, f32) {
        (min_x + ix as f32 * step, min_z + iz as f32 * step)
    };

    let (spawn, _) = realm.spawn_pose();
    let Some(start_cell) = to_cell(spawn.x, spawn.z) else {
        return Err(format!("{}: spawn {:?} is outside validation grid", realm.id().title(), spawn));
    };

    let mut visited = vec![false; nx * nz];
    let mut queue = VecDeque::new();
    let mut reachable_pts = Vec::new();
    let idx = |ix: usize, iz: usize| iz * nx + ix;

    visited[idx(start_cell.0, start_cell.1)] = true;
    queue.push_back(start_cell);

    while let Some((ix, iz)) = queue.pop_front() {
        let (wx, wz) = to_world(ix, iz);
        reachable_pts.push((wx, wz));
        for &(dx, dz) in &[(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let nix = ix as isize + dx;
            let niz = iz as isize + dz;
            if nix < 0 || niz < 0 || nix >= nx as isize || niz >= nz as isize {
                continue;
            }
            let (ux, uz) = (nix as usize, niz as usize);
            let k = idx(ux, uz);
            if visited[k] {
                continue;
            }
            let (nwx, nwz) = to_world(ux, uz);
            if realm.is_walkable(nwx, nwz, true) {
                visited[k] = true;
                queue.push_back((ux, uz));
            }
        }
    }

    for item in realm.interactables() {
        if !item.enabled {
            continue;
        }
        let cx = (item.min.x + item.max.x) * 0.5;
        let cz = (item.min.z + item.max.z) * 0.5;
        let ok = reachable_pts
            .iter()
            .any(|&(rx, rz)| (rx - cx).hypot(rz - cz) <= 4.8);
        if !ok {
            return Err(format!(
                "{}: unreachable interactable '{}' at ({:.1}, {:.1})",
                realm.id().title(),
                item.label,
                cx,
                cz
            ));
        }
    }

    Ok(reachable_pts.len())
}
