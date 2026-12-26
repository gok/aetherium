use glam::{Mat4, Vec3};

use crate::realm::{MapNode, MapPath, Realm, RealmId, RealmMapSpec};
use crate::renderer::{DrawCmd, FrameUniform};
use crate::scene::{cableway_gondola_pos, skiff_cruise_pose, Interactable, WorldScene};
use crate::state::{GameState, InteractAction, RideState, RELIC_META};
use crate::world::{
    get_region_name, get_surface_kind, get_terrain_height, is_walkable, SurfaceKind,
};

pub struct ClockworkIsleRealm {
    scene: WorldScene,
}

impl Default for ClockworkIsleRealm {
    fn default() -> Self {
        Self::new()
    }
}

impl ClockworkIsleRealm {
    pub fn new() -> Self {
        Self {
            scene: WorldScene::new(),
        }
    }
}

impl Realm for ClockworkIsleRealm {
    fn id(&self) -> RealmId {
        RealmId::ClockworkIsle
    }

    fn spawn_pose(&self) -> (Vec3, f32) {
        (Vec3::new(0.0, get_terrain_height(0.0, 35.0, false) + 1.75, 35.0), 0.0)
    }

    fn conduit_labels(&self) -> [&'static str; 4] {
        ["STEAM", "HARMONIC", "CELESTIAL", "CHRONO"]
    }

    fn terrain_height(&self, x: f32, z: f32, bridge_lowered: bool) -> f32 {
        get_terrain_height(x, z, bridge_lowered)
    }

    fn is_walkable(&self, x: f32, z: f32, bridge_lowered: bool) -> bool {
        is_walkable(x, z, bridge_lowered, &self.scene.obstacles, &self.scene.walls)
    }

    fn surface_kind(&self, x: f32, z: f32, bridge_lowered: bool) -> SurfaceKind {
        get_surface_kind(x, z, bridge_lowered)
    }

    fn region_name(&self, x: f32, z: f32) -> &'static str {
        get_region_name(x, z)
    }

    fn interactables(&self) -> &[Interactable] {
        &self.scene.interactables
    }

    fn update_labels(&mut self, state: &GameState) {
        self.scene.update_labels(state);
    }

    fn step_animations(&mut self, dt: f32, state: &mut GameState) {
        self.scene.step_animations(dt, state);
    }

    fn build_frame(
        &self,
        state: &GameState,
        t: f32,
        view_proj: Mat4,
        cam_pos: Vec3,
        hovered: Option<InteractAction>,
    ) -> (FrameUniform, Vec<DrawCmd>) {
        self.scene.build_frame(state, t, view_proj, cam_pos, hovered)
    }

    fn map_spec(&self, state: &GameState) -> RealmMapSpec {
        let stone = [122, 114, 98, 255];
        let bridge_col = if state.bridge_lowered {
            [198, 150, 68, 255]
        } else {
            [80, 90, 100, 90]
        };
        let paths = vec![
            MapPath { a: [-32.0, 4.0], b: [32.0, 4.0], width: 14.0, color: stone },
            MapPath { a: [0.0, 36.0], b: [0.0, 0.0], width: 14.0, color: stone },
            MapPath { a: [0.0, 0.0], b: [-22.0, -22.0], width: 12.0, color: stone },
            MapPath { a: [0.0, 0.0], b: [20.0, -20.0], width: 11.0, color: stone },
            MapPath { a: [2.5, 27.5], b: [14.2, 27.5], width: 8.0, color: stone },
            MapPath { a: [15.4, 29.8], b: [20.8, 35.8], width: 5.0, color: [84, 118, 118, 255] },
            MapPath { a: [0.0, -13.0], b: [0.0, -34.0], width: 10.0, color: bridge_col },
            MapPath {
                a: [-32.0, 4.0],
                b: [0.0, 0.0],
                width: if state.foundry_solved { 4.0 } else { 2.0 },
                color: if state.foundry_solved { [255, 184, 77, 255] } else { [88, 60, 38, 255] },
            },
            MapPath {
                a: [32.0, 4.0],
                b: [0.0, 0.0],
                width: if state.conservatory_solved { 4.0 } else { 2.0 },
                color: if state.conservatory_solved { [59, 224, 164, 255] } else { [42, 82, 68, 255] },
            },
            MapPath {
                a: [-22.0, -22.0],
                b: [0.0, 0.0],
                width: if state.observatory_solved { 4.0 } else { 2.0 },
                color: if state.observatory_solved { [92, 179, 255, 255] } else { [46, 68, 98, 255] },
            },
        ];
        let nodes = vec![
            MapNode { pos: [0.0, 0.0], radius: 34.0, label: "Plaza", dot_color: [240, 207, 133], lit: true },
            MapNode { pos: [-32.0, 4.0], radius: 26.0, label: "Foundry", dot_color: [255, 184, 77], lit: state.foundry_solved },
            MapNode { pos: [32.0, 4.0], radius: 26.0, label: "Organ", dot_color: [59, 224, 164], lit: state.conservatory_solved },
            MapNode { pos: [-22.0, -22.0], radius: 24.0, label: "Observatory", dot_color: [92, 179, 255], lit: state.observatory_solved },
            MapNode { pos: [20.0, -20.0], radius: 20.0, label: "Lookout", dot_color: [233, 217, 180], lit: false },
            MapNode { pos: [14.2, 27.5], radius: 16.0, label: "Lighthouse", dot_color: [255, 184, 77], lit: true },
            MapNode { pos: [20.8, 35.8], radius: 12.0, label: "Grotto", dot_color: [59, 224, 164], lit: true },
            MapNode { pos: [0.0, -42.0], radius: 25.0, label: "Sanctum", dot_color: [240, 207, 133], lit: state.bridge_lowered },
        ];
        let relic_coords = RELIC_META
            .iter()
            .enumerate()
            .map(|(i, &(_, _, pos))| (pos, state.collected_relics[i]))
            .collect();
        let legend = vec![
            ([255, 184, 77], "West: Boiler Foundry"),
            ([59, 224, 164], "East: Resonance Conservatory"),
            ([92, 179, 255], "NW: Celestial Observatory"),
            ([233, 217, 180], "NE: Artificer's Lookout"),
            ([240, 207, 133], "North: Chrono-Vault Sanctum"),
        ];
        RealmMapSpec {
            bounds_min: [-48.0, -56.0],
            bounds_max: [48.0, 44.0],
            water_bg: [20, 36, 52],
            land_fill: [86, 98, 66],
            paths,
            nodes,
            relic_coords,
            legend,
        }
    }

    fn cableway_pos(&self, progress: f32) -> Vec3 {
        cableway_gondola_pos(progress)
    }

    fn skiff_pose(&self, progress: f32, t: f32) -> (Vec3, f32) {
        skiff_cruise_pose(progress, t)
    }

    fn disembark_pose(&self, ride: RideState, bridge_lowered: bool) -> (Vec3, &'static str) {
        match ride {
            RideState::Cableway { progress, .. } => {
                if progress < 0.5 {
                    let y = get_terrain_height(-16.4, -17.0, bridge_lowered);
                    (Vec3::new(-16.4, y + 1.75, -17.0), "Stepped off the gondola onto the Observatory Terrace.")
                } else {
                    let y = get_terrain_height(16.0, -17.2, bridge_lowered);
                    (Vec3::new(16.0, y + 1.75, -17.2), "Stepped off the gondola onto the Artificer's Lookout.")
                }
            }
            RideState::SkiffCruise { .. } => {
                let y = get_terrain_height(-1.6, 31.5, bridge_lowered);
                (Vec3::new(-1.6, y + 1.75, 31.5), "Moored the steam skiff back along the Arrival Pier.")
            }
            RideState::Walking => (self.spawn_pose().0, ""),
        }
    }

    fn organ_center(&self) -> [f32; 2] {
        [32.0, 4.0]
    }

    fn snowball_targets(&self) -> (Option<Vec3>, Option<Vec3>, Option<Vec3>) {
        (
            Some(Vec3::new(5.2, 2.6, 20.6)),
            Some(Vec3::new(16.8, 4.1, 29.2)),
            Some(Vec3::new(-4.2, 5.5, 10.6)),
        )
    }

    fn collide_snowball(&self, prev: Vec3, next: Vec3, bridge_lowered: bool) -> Option<(Vec3, Vec3)> {
        crate::realm::collide_snowball_geometry(
            prev,
            next,
            |x, z| get_terrain_height(x, z, bridge_lowered),
            &self.scene.obstacles,
            &self.scene.walls,
            &self.scene.interactables,
        )
    }
}
