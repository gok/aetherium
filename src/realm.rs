use std::collections::VecDeque;

use glam::{Mat4, Vec3};

use crate::renderer::{DrawCmd, FrameUniform};
use crate::scene::Interactable;
use crate::state::{GameState, InteractAction, RideState};
use crate::world::SurfaceKind;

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
