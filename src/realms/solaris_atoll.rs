use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec3};

use crate::realm::{BiomeAtmosphere, MapNode, MapPath, Realm, RealmId, RealmMapSpec};
use crate::renderer::{DrawCmd, FrameUniform, MeshId};
use crate::scene::Interactable;
use crate::state::{
    GameState, InteractAction, RideState, WeatherMode, LIGHTHOUSE_TINTS, ORGAN_NOTES,
    ORGAN_TIMBRES, VALVE_NAMES, YULE_COLORS,
};
use crate::textures::TexId;
use crate::world::{Obstacle, SurfaceKind};

const SOLARIS_RELICS: [[f32; 2]; 5] = [
    [13.5, 22.8],
    [-31.2, -3.4],
    [31.0, -3.4],
    [-23.2, -23.8],
    [22.4, -22.2],
];

const SOLARIS_CYLINDERS: [[f32; 2]; 4] = [
    [-2.0, 32.8],
    [-25.5, 6.2],
    [18.2, -22.4],
    [14.8, 28.0],
];

const PALM_TREES: &[(f32, f32, f32, f32)] = &[
    // First 4 are the coastal sentinel jewel-lantern palms for the Oasis Prism bonus puzzle
    (-10.5, 7.6, 1.05, 0.4),
    (10.5, 7.6, 1.02, -0.5),
    (-18.2, -11.5, 1.12, 0.8),
    (17.5, -11.2, 1.08, -0.9),
    // Scenic archipelago palms
    (-10.2, -7.8, 1.00, 1.3),
    (10.2, -7.8, 0.96, -1.2),
    (-34.0, 7.5, 1.15, 0.3),
    (-22.8, 8.8, 0.92, -0.6),
    (34.2, 7.2, 1.12, -0.4),
    (22.4, 8.6, 0.94, 0.7),
    (-26.8, -24.0, 1.08, 1.1),
    (24.2, -15.5, 0.95, -0.8),
    (-6.8, -45.2, 1.06, 0.5),
    (6.8, -45.2, 1.04, -0.5),
];

fn seg_proj(x: f32, z: f32, ax: f32, az: f32, bx: f32, bz: f32) -> (f32, f32) {
    let dx = bx - ax;
    let dz = bz - az;
    let len_sq = (dx * dx + dz * dz).max(1e-6);
    let t = (((x - ax) * dx + (z - az) * dz) / len_sq).clamp(0.0, 1.0);
    let px = ax + t * dx;
    let pz = az + t * dz;
    (t, (x - px).hypot(z - pz))
}

fn plateau(x: f32, z: f32, cx: f32, cz: f32, r: f32, edge: f32, height: f32) -> f32 {
    let d = (x - cx).hypot(z - cz);
    if d <= r {
        return height;
    }
    if d >= r + edge {
        return -3.2;
    }
    let t = 1.0 - (d - r) / edge;
    let s = t * t * (3.0 - 2.0 * t);
    -3.2 + (height + 3.2) * s
}

pub fn solaris_terrain_height(x: f32, z: f32, bridge_lowered: bool) -> f32 {
    let mut h = -3.2_f32;

    h = h.max(plateau(x, z, 0.0, 0.0, 13.2, 4.6, 3.8)); // Central Sun-Dial Plaza
    h = h.max(plateau(x, z, -28.0, 2.0, 10.5, 4.5, 3.8)); // West Tidal Sluice Cistern
    h = h.max(plateau(x, z, 28.0, 2.0, 10.5, 4.5, 3.8)); // East Wind-Chime Pavilion
    h = h.max(plateau(x, z, -20.0, -20.0, 9.5, 4.8, 6.2)); // NW Heliostat Mesa
    h = h.max(plateau(x, z, 19.0, -19.0, 8.5, 4.4, 5.2)); // NE Palm Cliff Lookout
    h = h.max(plateau(x, z, 0.0, -39.0, 10.0, 4.8, 3.8)); // North Sunken Sun-Vault
    h = h.max(plateau(x, z, 13.5, 25.5, 4.5, 3.4, 2.5)); // East Coral Beacon Islet

    // West & East arched causeways
    if (-20.5..=-9.5).contains(&x) && (-0.5..=4.5).contains(&z) {
        h = h.max(3.8);
    }
    if (9.5..=20.5).contains(&x) && (-0.5..=4.5).contains(&z) {
        h = h.max(3.8);
    }

    // South Sandstone Stair Ramp (Pier z=22 y=1.5 -> Plaza z=12 y=3.8)
    if (-3.6..=3.6).contains(&x) && (11.2..=22.4).contains(&z) {
        let t = ((22.0 - z) / 10.0).clamp(0.0, 1.0);
        h = h.max(1.5 + t * 2.3);
    }

    // Sun-Bleached Pier
    if (-3.4..=3.4).contains(&x) && (21.8..=36.2).contains(&z) {
        h = h.max(1.5);
    }

    // Driftwood Coral Trestle: Pier (x=2.6 y=1.5) -> Coral Beacon Islet (x=9.6 y=2.5)
    if (2.4..=9.8).contains(&x) && (24.4..=27.1).contains(&z) {
        let t = ((x - 2.6) / 7.0).clamp(0.0, 1.0);
        h = h.max(1.5 + t * 1.0);
    }

    // NW diagonal sandstone ramp: (-8.5, -8.5) y=3.8 -> (-15.5, -15.5) y=6.2
    let (nw_t, nw_d) = seg_proj(x, z, -8.5, -8.5, -15.5, -15.5);
    if nw_d <= 3.2 {
        h = h.max(3.8 + nw_t * 2.4);
    }

    // NE diagonal sandstone ramp: (8.5, -8.5) y=3.8 -> (14.5, -14.5) y=5.2
    let (ne_t, ne_d) = seg_proj(x, z, 8.5, -8.5, 14.5, -14.5);
    if ne_d <= 3.0 {
        h = h.max(3.8 + ne_t * 1.4);
    }

    // Carve lagoon channel north of Central Plaza
    if x > -8.0 && x < 8.0 && z < -13.6 && z > -29.8 {
        if bridge_lowered && x.abs() <= 2.6 {
            return 3.9;
        }
        let ex = (8.0 - x.abs()).min(2.6) / 2.6;
        let ez = (z + 13.6).abs().min((z + 29.8).abs()).min(2.2) / 2.2;
        let carve = ex.min(ez).clamp(0.0, 1.0);
        h = h * (1.0 - carve) + -2.8 * carve;
    }

    if bridge_lowered && x.abs() <= 2.6 && (-31.0..=-12.5).contains(&z) {
        h = h.max(3.9);
    }

    h
}

pub struct SolarisAtollRealm {
    obstacles: Vec<Obstacle>,
    interactables: Vec<Interactable>,
    organ_lever_kick: f32,
    align_lever_kick: f32,
    bleed_lever_kick: f32,
}

impl Default for SolarisAtollRealm {
    fn default() -> Self {
        Self::new()
    }
}

impl SolarisAtollRealm {
    pub fn new() -> Self {
        let mut obstacles = Vec::new();
        let mut interactables = Vec::new();

        let mut add_obs = |x: f32, z: f32, r: f32| {
            obstacles.push(Obstacle { x, z, radius: r });
        };
        let mut add_int = |center: Vec3, half: Vec3, label: &str, hint: &str, action: InteractAction| {
            interactables.push(Interactable {
                min: center - half,
                max: center + half,
                label: label.to_string(),
                hint: hint.to_string(),
                action,
                enabled: true,
            });
        };

        let hy = |x: f32, z: f32| solaris_terrain_height(x, z, false);

        // Central Golden Sun Obelisk pedestal
        add_obs(0.0, 0.0, 1.75);

        // 4 Sun-Dial conduit plinths around obelisk
        for &(bx, bz) in &[(-3.3_f32, 1.6_f32), (3.3, 1.6), (-2.2, -2.8), (2.2, -2.8)] {
            add_obs(bx, bz, 0.55);
        }

        // Pier: Page I lectern, Harbor Signal Mast (Telegraph), Steam Skiff mooring bell, Wax Cylinder #0
        add_obs(1.5, 29.8, 0.45);
        add_int(
            Vec3::new(1.5, hy(1.5, 29.8) + 1.1, 29.8),
            Vec3::new(0.65, 0.75, 0.65),
            "Sun-Bleached Leaf I",
            "Read the architect's scroll",
            InteractAction::CollectPage(0),
        );
        add_obs(-1.8, 26.2, 0.48);
        add_int(
            Vec3::new(-1.8, hy(-1.8, 26.2) + 1.2, 26.2),
            Vec3::new(0.7, 0.9, 0.7),
            "Tidal Semaphore Mast",
            "Read the harbor watch signal",
            InteractAction::InspectTelegraph,
        );
        add_int(
            Vec3::new(-2.4, hy(-2.4, 30.8) + 1.0, 30.8),
            Vec3::new(0.7, 0.9, 0.7),
            "Sun-Sail Skiff Bell",
            "Board the lagoon cruise",
            InteractAction::BoardSteamSkiff,
        );
        add_int(
            Vec3::new(SOLARIS_CYLINDERS[0][0], hy(SOLARIS_CYLINDERS[0][0], SOLARIS_CYLINDERS[0][1]) + 0.55, SOLARIS_CYLINDERS[0][1]),
            Vec3::new(0.55, 0.65, 0.55),
            "Wax Cylinder",
            "Collect melody cylinder",
            InteractAction::CollectCylinder(0),
        );

        // Coral Beacon Islet (East Lighthouse): Page VII, Fresnel prism console, Bronze Bell, Relic #0, Cylinder #3
        add_obs(13.5, 25.5, 1.45);
        add_int(
            Vec3::new(11.3, hy(11.3, 24.4) + 1.1, 24.4),
            Vec3::new(0.65, 0.75, 0.65),
            "Coral Beacon Log VII",
            "Read the keeper's notes",
            InteractAction::CollectPage(6),
        );
        add_int(
            Vec3::new(11.8, hy(11.8, 26.6) + 1.0, 26.6),
            Vec3::new(0.65, 0.75, 0.65),
            "Solar Fresnel Prism",
            "Shift the beacon tint",
            InteractAction::CycleLighthouseTint,
        );
        add_int(
            Vec3::new(15.2, hy(15.2, 27.6) + 1.6, 27.6),
            Vec3::new(0.75, 0.95, 0.75),
            "Coral Harbor Bell",
            "Toll the bronze bell",
            InteractAction::RingLighthouseBell,
        );
        add_int(
            Vec3::new(SOLARIS_RELICS[0][0], hy(SOLARIS_RELICS[0][0], SOLARIS_RELICS[0][1]) + 0.85, SOLARIS_RELICS[0][1]),
            Vec3::new(0.65, 0.85, 0.65),
            "Mariner's Escapement",
            "Recover relic",
            InteractAction::CollectRelic(0),
        );
        add_int(
            Vec3::new(SOLARIS_CYLINDERS[3][0], hy(SOLARIS_CYLINDERS[3][0], SOLARIS_CYLINDERS[3][1]) + 0.55, SOLARIS_CYLINDERS[3][1]),
            Vec3::new(0.55, 0.65, 0.55),
            "Wax Cylinder",
            "Collect melody cylinder",
            InteractAction::CollectCylinder(3),
        );

        // Central Sun-Dial Plaza: Tide Chronometer, Phonograph + Track Switch, Oasis Prisms (4), Sun-Keeper's Coffer, Desert Falcon, Weather Vane, Sky Mortar, Master Bridge Lever
        add_obs(6.2, 7.6, 0.85);
        add_int(
            Vec3::new(5.3, hy(5.3, 7.6) + 1.35, 7.6),
            Vec3::new(0.5, 0.55, 0.5),
            "Tide Hour Dial",
            "Advance hour",
            InteractAction::CycleChronoHour,
        );
        add_int(
            Vec3::new(6.2, hy(6.2, 8.4) + 1.35, 8.4),
            Vec3::new(0.5, 0.55, 0.5),
            "Tide Quarter Dial",
            "Advance quarter",
            InteractAction::CycleChronoQuarter,
        );
        add_int(
            Vec3::new(7.1, hy(7.1, 7.6) + 1.35, 7.6),
            Vec3::new(0.5, 0.55, 0.5),
            "Moon Phase Dial",
            "Advance moon tide",
            InteractAction::CycleChronoTide,
        );
        add_int(
            Vec3::new(6.2, hy(6.2, 6.7) + 1.15, 6.7),
            Vec3::new(0.55, 0.65, 0.55),
            "Chime Tide Clock",
            "Test alignment",
            InteractAction::TestChronometer,
        );

        add_obs(5.6, -2.0, 0.62);
        add_int(
            Vec3::new(5.6, hy(5.6, -2.0) + 1.25, -2.0),
            Vec3::new(0.65, 0.75, 0.65),
            "Brass Courtyard Phonograph",
            "Spin wax cylinder",
            InteractAction::PlayPhonograph,
        );
        add_int(
            Vec3::new(5.6, hy(5.6, -1.0) + 0.9, -1.0),
            Vec3::new(0.55, 0.6, 0.55),
            "Cylinder Rack",
            "Cycle melody",
            InteractAction::CyclePhonographTrack,
        );

        // Oasis Sun-Prisms (bonus puzzle matching the 4 coastal palms) + Sun-Keeper's Coffer
        for slot in 0..4 {
            let a = (slot as f32 / 4.0) * TAU + 0.4;
            let px = -7.6 + a.cos() * 2.0;
            let pz = -1.6 + a.sin() * 2.0;
            add_int(
                Vec3::new(px, hy(px, pz) + 1.0, pz),
                Vec3::new(0.52, 0.65, 0.52),
                "Oasis Sun-Prism",
                "Rotate prism tint",
                InteractAction::CycleYuleDial(slot),
            );
        }
        add_obs(-7.6, -1.6, 0.75);
        add_int(
            Vec3::new(-7.6, hy(-7.6, -1.6) + 1.1, -1.6),
            Vec3::new(0.68, 0.75, 0.68),
            "Sun-Keeper's Coffer",
            "Inspect clasped coffer",
            InteractAction::InspectYuleBox,
        );

        // Weather-Machine Vane, Brass Desert Falcon (hints), Brass Sky Mortar (fireworks)
        add_obs(-8.8, -5.8, 0.65);
        add_int(
            Vec3::new(-8.8, hy(-8.8, -5.8) + 1.25, -5.8),
            Vec3::new(0.65, 0.85, 0.65),
            "Barometric Wind Vane",
            "Shift lagoon weather",
            InteractAction::CycleWeather,
        );
        add_obs(-4.2, 9.6, 0.48);
        add_int(
            Vec3::new(-4.2, hy(-4.2, 9.6) + 1.45, 9.6),
            Vec3::new(0.62, 0.85, 0.62),
            "Brass Desert Falcon",
            "Listen for a whispered clue",
            InteractAction::InteractClockworkOwl,
        );
        add_obs(3.8, 9.6, 0.62);
        add_int(
            Vec3::new(3.8, hy(3.8, 9.6) + 1.1, 9.6),
            Vec3::new(0.68, 0.85, 0.68),
            "Solar Sky Mortar",
            "Launch sky blooms",
            InteractAction::LaunchSolsticeFireworks,
        );

        // Master Bridge Lever (North edge of Central Plaza)
        add_obs(0.0, -11.4, 0.55);
        add_int(
            Vec3::new(0.0, hy(0.0, -11.4) + 1.15, -11.4),
            Vec3::new(0.75, 0.95, 0.75),
            "Causeway Bridge Lever",
            "Lower the northern sun-bridge",
            InteractAction::PullMasterIgnition,
        );

        // West Tidal Sluice Cistern (-28, 2): 4 sluice valves, bleed lever, Page III, Relic #1, Cylinder #1
        for i in 0..4 {
            let vz = -1.6 + i as f32 * 2.4;
            let vx = -30.5;
            add_int(
                Vec3::new(vx, hy(vx, vz) + 1.15, vz),
                Vec3::new(0.65, 0.75, 0.65),
                "Sluice Wheel",
                "Toggle sluice gate",
                InteractAction::ToggleValve(i),
            );
        }
        add_int(
            Vec3::new(-25.8, hy(-25.8, -1.8) + 1.05, -1.8),
            Vec3::new(0.65, 0.85, 0.65),
            "Drain Spillway Lever",
            "Reset all sluice wheels",
            InteractAction::ResetValves,
        );
        add_int(
            Vec3::new(-24.8, hy(-24.8, 5.4) + 1.05, 5.4),
            Vec3::new(0.65, 0.75, 0.65),
            "Cairn Scroll III",
            "Read weathered leaf",
            InteractAction::CollectPage(2),
        );
        add_int(
            Vec3::new(SOLARIS_RELICS[1][0], hy(SOLARIS_RELICS[1][0], SOLARIS_RELICS[1][1]) + 0.85, SOLARIS_RELICS[1][1]),
            Vec3::new(0.65, 0.85, 0.65),
            "Crucible Mainspring",
            "Recover relic",
            InteractAction::CollectRelic(1),
        );
        add_int(
            Vec3::new(SOLARIS_CYLINDERS[1][0], hy(SOLARIS_CYLINDERS[1][0], SOLARIS_CYLINDERS[1][1]) + 0.55, SOLARIS_CYLINDERS[1][1]),
            Vec3::new(0.55, 0.65, 0.55),
            "Wax Cylinder",
            "Collect melody cylinder",
            InteractAction::CollectCylinder(1),
        );

        // East Wind-Chime Pavilion (28, 2): 4 bronze chimes, chord lever, timbre stop, Page II, Relic #2
        for i in 0..4 {
            let pz = -1.6 + i as f32 * 2.4;
            let px = 30.6;
            add_int(
                Vec3::new(px, hy(px, pz) + 1.35, pz),
                Vec3::new(0.65, 0.95, 0.65),
                "Wind-Chime Tube",
                "Tune chime pitch",
                InteractAction::CycleOrganPipe(i),
            );
        }
        add_int(
            Vec3::new(25.8, hy(25.8, -1.8) + 1.1, -1.8),
            Vec3::new(0.65, 0.85, 0.65),
            "Resonance Strike Lever",
            "Sound the four chimes",
            InteractAction::TestOrganChord,
        );
        add_int(
            Vec3::new(27.8, hy(27.8, -2.6) + 1.0, -2.6),
            Vec3::new(0.58, 0.65, 0.58),
            "Timbre Stop",
            "Cycle instrument voice",
            InteractAction::CycleOrganTimbre,
        );
        add_int(
            Vec3::new(24.8, hy(24.8, 5.4) + 1.05, 5.4),
            Vec3::new(0.65, 0.75, 0.65),
            "Cairn Scroll II",
            "Read weathered leaf",
            InteractAction::CollectPage(1),
        );
        add_int(
            Vec3::new(SOLARIS_RELICS[2][0], hy(SOLARIS_RELICS[2][0], SOLARIS_RELICS[2][1]) + 0.85, SOLARIS_RELICS[2][1]),
            Vec3::new(0.65, 0.85, 0.65),
            "Harmonic Pinion",
            "Recover relic",
            InteractAction::CollectRelic(2),
        );

        // NW Heliostat Mesa (-20, -20): 3 astrolabe dials, align lever, Page V, Relic #3
        for i in 0..3 {
            let rx = -21.8 + i as f32 * 1.8;
            let rz = -17.6;
            add_int(
                Vec3::new(rx, hy(rx, rz) + 1.1, rz),
                Vec3::new(0.55, 0.72, 0.55),
                "Heliostat Mirror Ring",
                "Rotate mirror bearing",
                InteractAction::RotateAstrolabe(i),
            );
        }
        add_int(
            Vec3::new(-18.2, hy(-18.2, -16.8) + 1.1, -16.8),
            Vec3::new(0.65, 0.85, 0.65),
            "Heliostat Lock Lever",
            "Test mirror alignment",
            InteractAction::AlignAstrolabe,
        );
        add_int(
            Vec3::new(-23.2, hy(-23.2, -17.2) + 1.05, -17.2),
            Vec3::new(0.65, 0.75, 0.65),
            "Cairn Scroll V",
            "Read weathered leaf",
            InteractAction::CollectPage(4),
        );
        add_int(
            Vec3::new(SOLARIS_RELICS[3][0], hy(SOLARIS_RELICS[3][0], SOLARIS_RELICS[3][1]) + 0.85, SOLARIS_RELICS[3][1]),
            Vec3::new(0.65, 0.85, 0.65),
            "Sidereal Balance Wheel",
            "Recover relic",
            InteractAction::CollectRelic(3),
        );

        // NE Palm Cliff Lookout (19, -19): Brass Spyglass, Page IV, Relic #4, Cylinder #2
        add_obs(19.0, -19.0, 0.55);
        add_int(
            Vec3::new(19.0, hy(19.0, -19.0) + 1.2, -19.0),
            Vec3::new(0.7, 0.9, 0.7),
            "Solar Cliff Spyglass",
            "Peer through the brass lens",
            InteractAction::OpenSpyglass,
        );
        add_int(
            Vec3::new(16.6, hy(16.6, -16.8) + 1.05, -16.8),
            Vec3::new(0.65, 0.75, 0.65),
            "Cairn Scroll IV",
            "Read weathered leaf",
            InteractAction::CollectPage(3),
        );
        add_int(
            Vec3::new(SOLARIS_RELICS[4][0], hy(SOLARIS_RELICS[4][0], SOLARIS_RELICS[4][1]) + 0.85, SOLARIS_RELICS[4][1]),
            Vec3::new(0.65, 0.85, 0.65),
            "Solstice Star-Gear",
            "Recover relic",
            InteractAction::CollectRelic(4),
        );
        add_int(
            Vec3::new(SOLARIS_CYLINDERS[2][0], hy(SOLARIS_CYLINDERS[2][0], SOLARIS_CYLINDERS[2][1]) + 0.55, SOLARIS_CYLINDERS[2][1]),
            Vec3::new(0.55, 0.65, 0.55),
            "Wax Cylinder",
            "Collect melody cylinder",
            InteractAction::CollectCylinder(2),
        );

        // North Sunken Sun-Vault Sanctum (0, -39): 4 Seal Resonators + Linking Engine
        let vault_coords = [(-3.4_f32, -35.6_f32), (3.4, -35.6), (-3.4, -42.4), (3.4, -42.4)];
        for (slot, &(vx, vz)) in vault_coords.iter().enumerate() {
            add_obs(vx, vz, 0.62);
            add_int(
                Vec3::new(vx, hy(vx, vz) + 1.15, vz),
                Vec3::new(0.68, 0.85, 0.68),
                "Sun-Vault Seal",
                "Cycle seal numeral",
                InteractAction::CycleVaultSeal(slot),
            );
        }
        add_obs(0.0, -39.0, 1.35);
        add_int(
            Vec3::new(0.0, hy(0.0, -39.0) + 1.6, -39.0),
            Vec3::new(1.2, 1.3, 1.2),
            "Solaris Linking Engine",
            "Awaken the threshold",
            InteractAction::ActivateLinkingEngine,
        );

        Self {
            obstacles,
            interactables,
            organ_lever_kick: 0.0,
            align_lever_kick: 0.0,
            bleed_lever_kick: 0.0,
        }
    }
}

impl Realm for SolarisAtollRealm {
    fn id(&self) -> RealmId {
        RealmId::SolarisAtoll
    }

    fn spawn_pose(&self) -> (Vec3, f32) {
        (Vec3::new(0.0, solaris_terrain_height(0.0, 34.0, false) + 1.75, 34.0), 0.0)
    }

    fn conduit_labels(&self) -> [&'static str; 4] {
        ["SLUICE", "CHIMES", "HELIOSTAT", "TIDE"]
    }

    fn terrain_height(&self, x: f32, z: f32, bridge_lowered: bool) -> f32 {
        solaris_terrain_height(x, z, bridge_lowered)
    }

    fn is_walkable(&self, x: f32, z: f32, bridge_lowered: bool) -> bool {
        for o in &self.obstacles {
            if (x - o.x).hypot(z - o.z) < o.radius {
                return false;
            }
        }
        if x.abs() <= 2.9 && (21.8..=35.6).contains(&z) {
            return true;
        }
        if (2.4..=9.8).contains(&x) && (24.4..=27.1).contains(&z) {
            return true;
        }
        if (x - 13.5).hypot(z - 25.5) <= 4.0 {
            return true;
        }
        if x.abs() <= 2.8 && (11.2..=22.4).contains(&z) {
            return true;
        }
        if x.hypot(z) <= 12.6 {
            return true;
        }
        if (-20.5..=-9.5).contains(&x) && (0.2..=3.8).contains(&z) {
            return true;
        }
        if (x + 28.0).hypot(z - 2.0) <= 9.8 {
            return true;
        }
        if (9.5..=20.5).contains(&x) && (0.2..=3.8).contains(&z) {
            return true;
        }
        if (x - 28.0).hypot(z - 2.0) <= 9.8 {
            return true;
        }
        if seg_proj(x, z, -8.5, -8.5, -15.5, -15.5).1 <= 2.3 {
            return true;
        }
        if (x + 20.0).hypot(z + 20.0) <= 8.8 {
            return true;
        }
        if seg_proj(x, z, 8.5, -8.5, 14.5, -14.5).1 <= 2.1 {
            return true;
        }
        if (x - 19.0).hypot(z + 19.0) <= 7.8 {
            return true;
        }
        if bridge_lowered && x.abs() <= 2.3 && (-31.2..=-12.2).contains(&z) {
            return true;
        }
        if x.hypot(z + 39.0) <= 9.3 {
            return true;
        }
        false
    }

    fn surface_kind(&self, x: f32, z: f32, bridge_lowered: bool) -> SurfaceKind {
        if (x.abs() <= 3.4 && z >= 21.8)
            || ((2.4..=9.8).contains(&x) && (24.4..=27.1).contains(&z))
            || (bridge_lowered && x.abs() <= 2.6 && (-31.0..=-12.5).contains(&z))
        {
            SurfaceKind::Wood
        } else {
            SurfaceKind::SnowStone
        }
    }

    fn region_name(&self, x: f32, z: f32) -> &'static str {
        if (x - 13.5).hypot(z - 25.5) < 5.5 {
            "Coral Beacon Islet"
        } else if x > 2.4 && x < 9.8 && z > 23.8 && z < 27.6 {
            "Driftwood Trestle"
        } else if z > 22.0 {
            "Sun-Bleached Pier"
        } else if z > 11.5 && x.abs() < 4.5 {
            "Sandstone Steps"
        } else if (x + 28.0).hypot(z - 2.0) < 11.2 {
            "Tidal Sluice Cistern"
        } else if x < -10.0 && x > -20.0 && z > -1.0 && z < 5.0 {
            "West Arched Causeway"
        } else if (x - 28.0).hypot(z - 2.0) < 11.2 {
            "Wind-Chime Pavilion"
        } else if x > 10.0 && x < 20.0 && z > -1.0 && z < 5.0 {
            "East Coral Causeway"
        } else if (x + 20.0).hypot(z + 20.0) < 10.5 {
            "Heliostat Mesa"
        } else if (x - 19.0).hypot(z + 19.0) < 9.5 {
            "Palm Cliff Lookout"
        } else if z < -29.0 {
            "Sunken Sun-Vault"
        } else if z < -12.5 && x.abs() < 3.5 {
            "Golden Causeway Bridge"
        } else {
            "Sun-Dial Plaza"
        }
    }

    fn interactables(&self) -> &[Interactable] {
        &self.interactables
    }

    fn update_labels(&mut self, state: &GameState) {
        for item in &mut self.interactables {
            match item.action {
                InteractAction::ToggleValve(i) => {
                    let st = if state.foundry_valves[i] { "OPEN" } else { "SHUT" };
                    item.label = format!("Sluice {} ({st})", VALVE_NAMES[i].1);
                }
                InteractAction::CycleOrganPipe(i) => {
                    let note = ORGAN_NOTES[state.organ_stops[i]].0;
                    item.label = format!("Chime {} ({note})", i + 1);
                }
                InteractAction::CycleOrganTimbre => {
                    item.label = format!("Timbre: {}", ORGAN_TIMBRES[state.organ_timbre]);
                }
                InteractAction::CycleYuleDial(slot) => {
                    let cname = YULE_COLORS[state.yule_dials[slot].min(4)].0;
                    item.label = format!("Oasis Prism {} ({cname})", slot + 1);
                }
                InteractAction::CycleLighthouseTint => {
                    item.label = format!("Solar Prism: {}", LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].0);
                }
                InteractAction::CollectRelic(i) => {
                    item.enabled = !state.collected_relics[i];
                }
                InteractAction::CollectCylinder(i) => {
                    item.enabled = !state.collected_cylinders[i];
                }
                InteractAction::CycleWeather => {
                    item.label = format!("Wind Vane: {}", state.weather.name());
                }
                InteractAction::ActivateLinkingEngine => {
                    item.label = if state.awakened {
                        "Solaris Threshold (Awake)".into()
                    } else if state.vault_unlocked {
                        "Solaris Linking Engine".into()
                    } else {
                        "Sealed Sun-Vault Core".into()
                    };
                }
                _ => {}
            }
        }
    }

    fn step_animations(&mut self, dt: f32, state: &mut GameState) {
        let target_ang = if state.bridge_lowered { 0.0 } else { 1.32 };
        state.bridge_angle += (target_ang - state.bridge_angle) * (dt * 2.2).min(1.0);
        let target_dawn = if state.awakened {
            1.0
        } else {
            state.conduits_lit_count() as f32 * 0.08
        };
        state.dawn_blend += (target_dawn - state.dawn_blend) * (dt * 0.65).min(1.0);
        for p in &mut state.organ_pulse {
            *p = (*p - dt * 1.4).max(0.0);
        }
        for vb in &mut state.valve_burst {
            *vb = (*vb - dt * 1.6).max(0.0);
        }
        state.owl_react_timer = (state.owl_react_timer - dt).max(0.0);
        state.whistle_timer = (state.whistle_timer - dt).max(0.0);
        state.bell_swing_timer = (state.bell_swing_timer - dt).max(0.0);
        state.phono_spin_timer = (state.phono_spin_timer - dt).max(0.0);
        state.fireworks_timer = (state.fireworks_timer - dt).max(0.0);
        state.orrery_ripple_timer = (state.orrery_ripple_timer - dt).max(0.0);
        state.pneumatic_timer = (state.pneumatic_timer - dt).max(0.0);
        state.shutter_flash = (state.shutter_flash - dt * 2.4).max(0.0);
        state.camera_shake = (state.camera_shake - dt * 1.8).max(0.0);
        if let Some((_, ref mut life)) = state.splash_pos {
            *life -= dt * 1.8;
            if *life <= 0.0 {
                state.splash_pos = None;
            }
        }
        self.organ_lever_kick = (self.organ_lever_kick - dt * 2.8).max(0.0);
        self.align_lever_kick = (self.align_lever_kick - dt * 2.8).max(0.0);
        self.bleed_lever_kick = (self.bleed_lever_kick - dt * 2.8).max(0.0);
    }

    fn build_frame(
        &self,
        state: &GameState,
        t: f32,
        view_proj: Mat4,
        cam_pos: Vec3,
        hovered: Option<InteractAction>,
    ) -> (FrameUniform, Vec<DrawCmd>) {
        let dawn = match state.weather {
            WeatherMode::GoldenMist => state.dawn_blend.max(0.62),
            _ => state.dawn_blend,
        };
        let sun_dir = Vec3::new(0.58, 0.56 + dawn * 0.14, -0.46).normalize();
        let light_target = Vec3::new(0.0, 3.8, -2.0);
        let light_view = Mat4::look_at_rh(light_target + sun_dir * 82.0, light_target, Vec3::Y);
        let light_proj = Mat4::orthographic_rh(-60.0, 60.0, -60.0, 60.0, 8.0, 175.0);
        let light_view_proj = light_proj * light_view;

        let mut pl_pos = [[0.0f32; 4]; 20];
        let mut pl_col = [[0.0f32; 4]; 20];
        let lamp_flicker = 1.0 + (t * 3.2).sin() * 0.04;
        let lights: [(Vec3, f32, [f32; 3], f32); 20] = [
            (Vec3::new(0.0, 4.8, 32.0), 16.0, [1.0, 0.80, 0.44], 1.15 * lamp_flicker),
            (Vec3::new(0.0, 5.4, 22.0), 15.0, [1.0, 0.82, 0.48], 1.05),
            (Vec3::new(0.0, 6.8, 12.0), 16.0, [1.0, 0.82, 0.50], 1.15),
            // 4 Conduit plinth lights
            (Vec3::new(-3.3, 6.4, 1.6), 15.0, [1.0, 0.72, 0.28], if state.foundry_solved { 2.8 } else { 0.35 }),
            (Vec3::new(3.3, 6.4, 1.6), 15.0, [0.23, 0.92, 0.68], if state.conservatory_solved { 2.8 } else { 0.35 }),
            (Vec3::new(-2.2, 6.4, -2.8), 15.0, [0.36, 0.76, 1.0], if state.observatory_solved { 2.8 } else { 0.35 }),
            (Vec3::new(2.2, 6.4, -2.8), 15.0, [0.80, 0.50, 1.0], if state.chrono_solved { 2.8 } else { 0.35 }),
            // Dynamic Storm Lantern slot
            if state.lantern_on {
                (Vec3::new(cam_pos.x, cam_pos.y - 0.2, cam_pos.z), 12.0, [1.0, 0.80, 0.42], 1.45)
            } else {
                (Vec3::new(-7.6, 5.8, -1.6), 12.0, [1.0, 0.84, 0.46], 1.2)
            },
            (Vec3::new(-15.0, 7.6, 2.0), 14.0, [1.0, 0.78, 0.40], 1.0),
            (Vec3::new(15.0, 7.6, 2.0), 14.0, [1.0, 0.78, 0.40], 1.0),
            (Vec3::new(-28.0, 6.5, 2.0), 16.0, [0.22, 0.88, 0.86], if state.foundry_solved { 2.6 } else { 1.2 }),
            (Vec3::new(-28.0, 5.5, 2.0), 12.0, [1.0, 0.78, 0.42], 0.9),
            // Slot 12: Solar Mirror Lighthouse (mirrored in water.wgsl!)
            (Vec3::new(13.5, 13.0, 25.5), 42.0, LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].1, 4.8),
            (Vec3::new(28.0, 8.2, 2.0), 18.0, [0.28, 0.94, 0.70], if state.conservatory_solved { 2.6 } else { 1.1 }),
            (Vec3::new(28.0, 5.5, 2.0), 12.0, [1.0, 0.86, 0.56], 0.9),
            (Vec3::new(-20.0, 10.6, -20.0), 18.0, [0.46, 0.78, 1.0], if state.observatory_solved { 2.8 } else { 1.1 }),
            (Vec3::new(19.0, 8.2, -19.0), 14.0, [1.0, 0.82, 0.46], 1.0),
            (Vec3::new(0.0, 7.2, -10.5), 16.0, [1.0, 0.82, 0.44], 1.4),
            (Vec3::new(0.0, 7.8, -39.0), 24.0, [1.0, 0.88, 0.52], if state.awakened { 4.2 } else { 2.0 }),
            (Vec3::new(0.0, 7.2, -21.0), 14.0, [1.0, 0.80, 0.46], if state.bridge_lowered { 1.6 } else { 0.4 }),
        ];
        for (i, (pos, range, col, inten)) in lights.iter().enumerate() {
            pl_pos[i] = [pos.x, pos.y, pos.z, *range];
            pl_col[i] = [col[0], col[1], col[2], *inten];
        }

        let atm = BiomeAtmosphere::solaris_desert(dawn);
        let fog_dens = match state.weather {
            WeatherMode::Blizzard => 0.0110, // dusty desert haboob haze
            WeatherMode::GoldenMist => 0.0092,
            _ => 0.0046,
        };
        let frame = FrameUniform {
            view_proj: view_proj.to_cols_array_2d(),
            light_view_proj: light_view_proj.to_cols_array_2d(),
            camera_pos: [cam_pos.x, cam_pos.y, cam_pos.z, 1.0],
            sun_dir: [sun_dir.x, sun_dir.y, sun_dir.z, if state.weather == WeatherMode::Blizzard { 0.85 } else { 0.0 }],
            sun_color: [1.18, 0.96, 0.72, 3.1 + dawn * 0.7],
            sky_color: [0.46, 0.70, 0.98, 0.0],
            ground_color: [0.62, 0.48, 0.34, state.weather.wave_chop() * 0.72],
            fog_color: [0.58 + dawn * 0.14, 0.62 + dawn * 0.08, 0.66, 0.0],
            params: [t, dawn, fog_dens, 0.96],
            pl_pos_range: pl_pos,
            pl_col_int: pl_col,
            biome_sky_top: atm.sky_top,
            biome_sky_mid: atm.sky_mid,
            biome_sky_hor: atm.sky_hor,
            biome_water_deep: atm.water_deep,
            biome_water_shallow: atm.water_shallow,
            biome_terrain_rock: atm.terrain_rock,
        };

        let mut draws = Vec::with_capacity(640);
        let hl = |d: DrawCmd, a: InteractAction| -> DrawCmd {
            if hovered == Some(a) {
                d.emissive(1.0, 0.90, 0.56, 0.92)
            } else {
                d
            }
        };
        let tr = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32| {
            Mat4::from_scale_rotation_translation(Vec3::new(sx, sy, sz), Quat::IDENTITY, Vec3::new(x, y, z))
        };
        let trr = |x: f32, y: f32, z: f32, rot: Quat, sx: f32, sy: f32, sz: f32| {
            Mat4::from_scale_rotation_translation(Vec3::new(sx, sy, sz), rot, Vec3::new(x, y, z))
        };
        let hy = |x: f32, z: f32| solaris_terrain_height(x, z, false);

        // Terrain & turquoise lagoon ocean
        draws.push(DrawCmd::opaque(MeshId::Terrain, TexId::Stone, Mat4::IDENTITY).pbr(0.0, 0.92).terrain());
        draws.push(
            DrawCmd::opaque(MeshId::Ocean, TexId::White, Mat4::IDENTITY)
                .color(0.08, 0.58, 0.62, 0.88)
                .translucent(),
        );

        // Sun-Bleached Driftwood Pier & Coral Trestle decks
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(0.0, 1.38, 29.0, 6.8, 0.28, 14.5)).color(0.86, 0.72, 0.54, 1.0).pbr(0.0, 0.82).uv_scale(2.5));
        for pz in [23.5_f32, 27.5, 31.5, 35.0] {
            for px in [-2.8_f32, 2.8] {
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Wood, tr(px, -0.1, pz, 0.24, 3.3, 0.24)).color(0.62, 0.48, 0.34, 1.0));
            }
        }
        draws.push(
            DrawCmd::opaque(
                MeshId::Box,
                TexId::Wood,
                trr(6.1, 1.88, 25.75, Quat::from_rotation_z(0.142), 7.6, 0.24, 2.7),
            )
            .color(0.84, 0.70, 0.52, 1.0)
            .pbr(0.0, 0.84),
        );

        // West & East arched sandstone causeways
        for &(cx, cz) in &[(-15.0_f32, 2.0_f32), (15.0, 2.0)] {
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(cx, 3.65, cz, 11.2, 0.34, 4.6)).color(0.92, 0.80, 0.62, 1.0).pbr(0.0, 0.84).uv_scale(2.0));
            draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Stone, trr(cx, 3.85, cz, Quat::from_rotation_y(FRAC_PI_2), 2.35, 3.0, 1.4)).color(0.94, 0.84, 0.68, 1.0).pbr(0.0, 0.82));
        }

        // North Golden Causeway Bridge (rotates down smoothly when bridge_lowered!)
        let b_rot = Quat::from_rotation_x(-state.bridge_angle);
        let b_mat = Mat4::from_translation(Vec3::new(0.0, 3.8, -12.6))
            * Mat4::from_quat(b_rot)
            * Mat4::from_translation(Vec3::new(0.0, 0.0, -9.2))
            * Mat4::from_scale(Vec3::new(5.2, 0.36, 18.6));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, b_mat).color(0.90, 0.74, 0.44, 1.0).pbr(0.28, 0.56));

        // Central Sun-Dial Plaza: Golden Sun Obelisk & rotating brass astrolabe halos
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(0.0, 3.92, 0.0, 12.6, 0.24, 12.6)).color(0.94, 0.84, 0.66, 1.0).pbr(0.0, 0.82).uv_scale(4.0));
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(0.0, 4.18, 0.0, 4.4, 0.32, 4.4)).color(0.88, 0.72, 0.52, 1.0).pbr(0.05, 0.74));
        // Obelisk shaft + glowing gold pyramidion
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(0.0, 7.6, 0.0, 1.25, 6.8, 1.25)).color(0.96, 0.88, 0.70, 1.0).pbr(0.12, 0.62));
        draws.push(
            DrawCmd::opaque(MeshId::Cone, TexId::Brass, tr(0.0, 12.2, 0.0, 1.15, 2.5, 1.15))
                .pbr(0.92, 0.18)
                .emissive(1.0, 0.78, 0.28, 0.45 + state.dawn_blend * 1.4),
        );
        // Rotating brass solar rings (clearing obelisk!)
        let ring_r = 2.65;
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(0.0, 11.4, 0.0, Quat::from_rotation_y(t * 0.45) * Quat::from_rotation_x(0.45), ring_r, ring_r * 0.045, ring_r)).pbr(0.92, 0.16));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(0.0, 11.4, 0.0, Quat::from_rotation_y(-t * 0.32) * Quat::from_rotation_z(0.62), ring_r + 0.55, ring_r * 0.04, ring_r + 0.55)).pbr(0.90, 0.18));

        // 4 Conduit Seal Plinths around the Golden Obelisk
        let beacon_defs: [(f32, f32, bool, [f32; 3], TexId); 4] = [
            (-3.3, 1.6, state.foundry_solved, [1.0, 0.72, 0.28], TexId::BeaconSeal0),
            (3.3, 1.6, state.conservatory_solved, [0.23, 0.92, 0.68], TexId::BeaconSeal1),
            (-2.2, -2.8, state.observatory_solved, [0.36, 0.76, 1.0], TexId::BeaconSeal2),
            (2.2, -2.8, state.chrono_solved, [0.80, 0.50, 1.0], TexId::BeaconSeal3),
        ];
        for &(bx, bz, lit, col, seal_tex) in &beacon_defs {
            let y0 = hy(bx, bz);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(bx, y0 + 0.95, bz, 0.48, 1.9, 0.48)).color(0.92, 0.80, 0.62, 1.0));
            draws.push(DrawCmd::opaque(MeshId::Box, seal_tex, tr(bx, y0 + 1.25, bz + 0.49, 0.52, 0.52, 0.04)).unlit());
            let orb_e = if lit { 2.4 } else { 0.18 };
            draws.push(
                DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(bx, y0 + 2.45 + (t * 2.0 + bx).sin() * 0.08, bz, Quat::from_rotation_y(t * 1.1), 0.34, 0.42, 0.34))
                    .color(col[0], col[1], col[2], 1.0)
                    .emissive(col[0], col[1], col[2], orb_e)
                    .no_shadow(),
            );
        }

        // West Tidal Sluice Cistern: turquoise oasis pool, colonnade arches, 4 valves, 3 gauges, bleed lever
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::White, tr(-28.0, 3.84, 2.0, 3.6, 0.08, 3.6)).color(0.10, 0.68, 0.72, 0.88).pbr(0.05, 0.12).translucent());
        for k in 0..8 {
            let a = (k as f32 / 8.0) * TAU;
            if k == 0 || k == 7 {
                continue; // keep east entrance wide open
            }
            let px = -28.0 + a.cos() * 7.8;
            let pz = 2.0 + a.sin() * 7.8;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(px, 6.2, pz, 0.46, 4.8, 0.46)).color(0.95, 0.86, 0.70, 1.0));
        }
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Stone, trr(-28.0, 8.6, 2.0, Quat::from_rotation_x(FRAC_PI_2), 7.8, 0.46, 7.8)).color(0.92, 0.78, 0.58, 1.0));
        for i in 0..4 {
            let vz = -1.6 + i as f32 * 2.4;
            let vx = -30.5;
            let vy = hy(vx, vz);
            let open = state.foundry_valves[i];
            let v_tex = [TexId::ValvePlaque0, TexId::ValvePlaque1, TexId::ValvePlaque2, TexId::ValvePlaque3][i];
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(vx - 0.6, vy + 0.9, vz, 0.4, 1.8, 0.8)).color(0.86, 0.70, 0.52, 1.0));
            draws.push(DrawCmd::opaque(MeshId::Box, v_tex, trr(vx - 0.38, vy + 1.52, vz, Quat::from_rotation_y(FRAC_PI_2), 0.78, 0.46, 0.04)).unlit());
            let wheel_rot = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(if open { 1.1 } else { 0.0 });
            draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(vx, vy + 1.08, vz, wheel_rot, 0.38, 0.08, 0.38)).color(if open { 1.0 } else { 0.72 }, if open { 0.78 } else { 0.46 }, 0.24, 1.0).pbr(0.85, 0.28), InteractAction::ToggleValve(i)));
        }
        for (gi, gtex) in [TexId::GaugeAlpha, TexId::GaugeBeta, TexId::GaugeGamma].iter().enumerate() {
            let gz = -0.4 + gi as f32 * 2.4;
            draws.push(DrawCmd::opaque(MeshId::Box, *gtex, trr(-31.8, 6.2, gz, Quat::from_rotation_y(FRAC_PI_2), 1.15, 1.15, 0.08)).unlit());
        }
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(-25.8, hy(-25.8, -1.8) + 1.0, -1.8, Quat::from_rotation_z(0.35 + self.bleed_lever_kick * 0.5), 0.08, 1.1, 0.08)).pbr(0.86, 0.24), InteractAction::ResetValves));

        // East Wind-Chime Pavilion: whitewashed dome roof, 4 bronze chimes, chord lever, timbre stop
        for k in 0..8 {
            if k == 4 || k == 3 {
                continue; // keep west entrance open
            }
            let a = (k as f32 / 8.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(28.0 + a.cos() * 7.8, 6.2, 2.0 + a.sin() * 7.8, 0.42, 4.8, 0.42)).color(0.96, 0.92, 0.84, 1.0));
        }
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Stone, tr(28.0, 8.8, 2.0, 7.6, 3.6, 7.6)).color(0.97, 0.94, 0.88, 1.0).pbr(0.0, 0.72));
        for i in 0..4 {
            let pz = -1.6 + i as f32 * 2.4;
            let px = 30.6;
            let py = hy(px, pz);
            let h = 1.6 + (state.organ_stops[i] as f32) * 0.42;
            let pulse = state.organ_pulse[i];
            let ptex = [TexId::PipePlaque0, TexId::PipePlaque1, TexId::PipePlaque2, TexId::PipePlaque3][i];
            draws.push(
                hl(
                    DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(px, py + 0.5 + h * 0.5, pz, 0.24, h, 0.24))
                        .pbr(0.90, 0.18)
                        .emissive(0.24, 0.92, 0.68, pulse * 1.4),
                    InteractAction::CycleOrganPipe(i),
                ),
            );
            draws.push(DrawCmd::opaque(MeshId::Box, ptex, trr(px - 0.5, py + 1.1, pz, Quat::from_rotation_y(-FRAC_PI_2), 0.72, 0.42, 0.04)).unlit());
        }
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(25.8, hy(25.8, -1.8) + 1.0, -1.8, Quat::from_rotation_z(-0.35 - self.organ_lever_kick * 0.5), 0.08, 1.1, 0.08)).pbr(0.86, 0.24), InteractAction::TestOrganChord));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Copper, tr(27.8, hy(27.8, -2.6) + 1.05, -2.6, 0.26, 0.26, 0.26)).pbr(0.86, 0.22), InteractAction::CycleOrganTimbre));

        // NW Heliostat Mesa: 3 rotating mirror rings, readout, align lever
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(-20.0, hy(-20.0, -20.0) + 0.6, -20.0, 2.2, 1.2, 2.2)).color(0.92, 0.80, 0.62, 1.0));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::AstrolabeReadout, tr(-20.0, hy(-20.0, -17.6) + 2.2, -18.2, 1.5, 0.9, 0.06)).unlit());
        for i in 0..3 {
            let rx = -21.8 + i as f32 * 1.8;
            let rz = -17.6;
            let ry = hy(rx, rz);
            let ang = state.astrolabe_steps[i] as f32 * (TAU / 8.0);
            draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(rx, ry + 0.95, rz, 0.36, 1.1, 0.36)).pbr(0.9, 0.2), InteractAction::RotateAstrolabe(i)));
            draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(-20.0, hy(-20.0, -20.0) + 2.9, -20.0, Quat::from_rotation_y(ang) * Quat::from_rotation_x(0.32 + i as f32 * 0.28), 2.4 - i as f32 * 0.52, 0.09, 2.4 - i as f32 * 0.52)).pbr(0.92, 0.16));
        }
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(-18.2, hy(-18.2, -16.8) + 1.0, -16.8, Quat::from_rotation_z(0.35 + self.align_lever_kick * 0.5), 0.08, 1.1, 0.08)).pbr(0.86, 0.22), InteractAction::AlignAstrolabe));

        // NE Palm Cliff Lookout: whitewashed gazebo + Brass Spyglass
        for k in 0..6 {
            let a = (k as f32 / 6.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(19.0 + a.cos() * 4.8, hy(19.0, -19.0) + 2.1, -19.0 + a.sin() * 4.8, 0.26, 4.2, 0.26)).color(0.97, 0.93, 0.86, 1.0));
        }
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Stone, tr(19.0, hy(19.0, -19.0) + 5.2, -19.0, 5.4, 2.2, 5.4)).color(0.96, 0.88, 0.74, 1.0));
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(19.0, hy(19.0, -19.0) + 1.35, -19.0, Quat::from_rotation_y(0.75) * Quat::from_rotation_x(1.38), 0.14, 1.25, 0.14)).pbr(0.92, 0.16), InteractAction::OpenSpyglass));

        // Central Plaza Tide Chronometer, Phonograph, Oasis Coffer + 4 Prisms, Weather Vane, Falcon, Sky Mortar, Bridge Lever
        let cy0 = hy(6.2, 7.6);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(6.2, cy0 + 0.85, 7.6, 0.72, 1.7, 0.72)).color(0.94, 0.82, 0.62, 1.0));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::ChronometerDial, tr(6.2, cy0 + 2.35, 7.6, 1.45, 1.45, 0.14)).unlit());
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(5.3, cy0 + 1.35, 7.6, 0.22, 0.22, 0.22)).pbr(0.9, 0.2), InteractAction::CycleChronoHour));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(6.2, hy(6.2, 8.4) + 1.35, 8.4, 0.22, 0.22, 0.22)).pbr(0.9, 0.2), InteractAction::CycleChronoQuarter));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Copper, tr(7.1, hy(7.1, 7.6) + 1.35, 7.6, 0.22, 0.22, 0.22)).pbr(0.9, 0.2), InteractAction::CycleChronoTide));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(6.2, hy(6.2, 6.7) + 1.25, 6.7, 0.24, 0.24, 0.24)).emissive(0.80, 0.50, 1.0, 0.7), InteractAction::TestChronometer));

        let py0 = hy(5.6, -2.0);
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(5.6, py0 + 0.55, -2.0, 0.85, 1.1, 0.85)).color(0.76, 0.54, 0.34, 1.0));
        draws.push(hl(DrawCmd::opaque(MeshId::OpenCone, TexId::Brass, trr(5.6, py0 + 1.45, -2.0, Quat::from_rotation_y(t * if state.phono_spin_timer > 0.0 { 2.5 } else { 0.0 }) * Quat::from_rotation_x(-0.55), 0.55, 0.75, 0.55)).pbr(0.92, 0.16), InteractAction::PlayPhonograph));
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(5.6, hy(5.6, -1.0) + 0.85, -1.0, 0.2, 0.38, 0.2)).pbr(0.88, 0.22).no_shadow(), InteractAction::CyclePhonographTrack));

        // Oasis Coffer & 4 Jewel Sun-Prisms
        let oy0 = hy(-7.6, -1.6);
        draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(-7.6, oy0 + 0.75, -1.6, 1.1, 0.75, 0.8)).pbr(0.86, 0.24), InteractAction::InspectYuleBox));
        for slot in 0..4 {
            let a = (slot as f32 / 4.0) * TAU + 0.4;
            let px = -7.6 + a.cos() * 2.0;
            let pz = -1.6 + a.sin() * 2.0;
            let col = YULE_COLORS[state.yule_dials[slot].min(4)].1;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(px, hy(px, pz) + 0.45, pz, 0.22, 0.9, 0.22)).color(0.94, 0.86, 0.72, 1.0));
            draws.push(hl(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(px, hy(px, pz) + 1.15, pz, Quat::from_rotation_y(t * 0.9 + slot as f32), 0.28, 0.36, 0.28)).color(col[0], col[1], col[2], 1.0).emissive(col[0], col[1], col[2], 1.6).no_shadow(), InteractAction::CycleYuleDial(slot)));
        }

        // Weather Vane, Desert Falcon, Sky Mortar, Bridge Lever
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(-8.8, hy(-8.8, -5.8) + 1.1, -5.8, 0.14, 2.2, 0.14)).pbr(0.9, 0.2), InteractAction::CycleWeather));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Copper, trr(-8.8, hy(-8.8, -5.8) + 2.25, -5.8, Quat::from_rotation_y(t * 0.9), 0.65, 0.12, 0.65)).pbr(0.88, 0.2));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(-4.2, hy(-4.2, 9.6) + 0.65, 9.6, 0.28, 1.3, 0.28)).color(0.92, 0.80, 0.62, 1.0));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(-4.2, hy(-4.2, 9.6) + 1.55 + (state.owl_react_timer * 10.0).sin().abs() * 0.12, 9.6, 0.32, 0.38, 0.28)).pbr(0.92, 0.16), InteractAction::InteractClockworkOwl));
        draws.push(hl(DrawCmd::opaque(MeshId::OpenCone, TexId::Copper, tr(3.8, hy(3.8, 9.6) + 0.95, 9.6, 0.45, 1.2, 0.45)).pbr(0.9, 0.22), InteractAction::LaunchSolsticeFireworks));
        draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(0.0, hy(0.0, -11.4) + 0.75, -11.4, 0.9, 1.5, 0.55)).pbr(0.85, 0.26), InteractAction::PullMasterIgnition));

        // East Coral Beacon Islet: Solar Mirror Lighthouse & sweeping beam
        let lh_tint = LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].1;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(13.5, 7.6, 25.5, 1.55, 10.2, 1.55)).color(0.97, 0.93, 0.86, 1.0).pbr(0.0, 0.72));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Copper, trr(13.5, 12.6, 25.5, Quat::from_rotation_x(FRAC_PI_2), 1.9, 0.18, 1.9)).pbr(0.88, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(13.5, 13.0, 25.5, 0.96, 0.96, 0.96)).color(lh_tint[0] * 0.85 + 0.15, lh_tint[1] * 0.85 + 0.15, lh_tint[2] * 0.85 + 0.15, 1.0).emissive(lh_tint[0], lh_tint[1], lh_tint[2], 3.8).unlit());
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, tr(13.5, 14.3, 25.5, 1.65, 1.4, 1.65)).pbr(0.88, 0.22));
        let lh_fc = (cam_pos.x - 13.5).atan2(cam_pos.z - 25.5);
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(13.5, 13.0, 25.5, Quat::from_rotation_y(lh_fc), 8.2, 8.2, 1.0)).color(lh_tint[0], lh_tint[1], lh_tint[2], 0.56).emissive(lh_tint[0], lh_tint[1], lh_tint[2], 1.75).unlit().translucent());
        for dir_sign in [1.0_f32, -1.0_f32] {
            let yaw = t * 0.55 + if dir_sign < 0.0 { PI } else { 0.0 };
            let beam_rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-FRAC_PI_2 - 0.14);
            let beam_dir = beam_rot * Vec3::new(0.0, -1.0, 0.0);
            let beam_len = 40.0_f32;
            let beam_pos = Vec3::new(13.5, 13.0, 25.5) + beam_dir * (beam_len * 0.5);
            draws.push(
                DrawCmd::opaque(MeshId::OpenCone, TexId::White, trr(beam_pos.x, beam_pos.y, beam_pos.z, beam_rot, 12.2, beam_len, 12.2))
                    .color(lh_tint[0], lh_tint[1], lh_tint[2], 0.38)
                    .emissive(lh_tint[0], lh_tint[1], lh_tint[2], 2.35)
                    .volumetric(),
            );
        }
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(11.8, hy(11.8, 26.6) + 0.95, 26.6, 0.34, 0.34, 0.34)).emissive(lh_tint[0], lh_tint[1], lh_tint[2], 1.4), InteractAction::CycleLighthouseTint));
        draws.push(hl(DrawCmd::opaque(MeshId::OpenCone, TexId::Brass, trr(15.2, hy(15.2, 27.6) + 1.6, 27.6, Quat::from_rotation_z((state.bell_swing_timer * 7.0).sin() * 0.28 * (state.bell_swing_timer / 3.2).min(1.0)), 0.45, 0.65, 0.45)).pbr(0.92, 0.18), InteractAction::RingLighthouseBell));

        // Telegraph mast on Pier
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(-1.8, hy(-1.8, 26.2) + 1.2, 26.2, 0.14, 2.4, 0.14)).pbr(0.88, 0.22), InteractAction::InspectTelegraph));
        // Docked Sun-Sail Steam Skiff
        let (sk_pos, sk_yaw) = self.skiff_pose(if let RideState::SkiffCruise { progress } = state.ride { progress } else { 0.0 }, t);
        let sk_rot = Quat::from_rotation_y(sk_yaw);
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(sk_pos.x, sk_pos.y + 0.15, sk_pos.z, sk_rot, 1.8, 0.55, 4.2)).color(0.82, 0.62, 0.38, 1.0));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::White, trr(sk_pos.x, sk_pos.y + 2.0, sk_pos.z, sk_rot * Quat::from_rotation_x(FRAC_PI_2), 1.6, 2.4, 1.0)).color(0.98, 0.92, 0.78, 1.0).pbr(0.0, 0.85));

        // North Sunken Sun-Vault Sanctum: 4 Seal Resonators + Solaris Linking Engine
        let vault_coords = [(-3.4_f32, -35.6_f32), (3.4, -35.6), (-3.4, -42.4), (3.4, -42.4)];
        for (slot, &(vx, vz)) in vault_coords.iter().enumerate() {
            let vy = hy(vx, vz);
            let vtex = [TexId::VaultSeal0, TexId::VaultSeal1, TexId::VaultSeal2, TexId::VaultSeal3][slot];
            draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(vx, vy + 0.95, vz, 0.52, 1.9, 0.52)).color(0.94, 0.86, 0.70, 1.0), InteractAction::CycleVaultSeal(slot)));
            draws.push(DrawCmd::opaque(MeshId::Box, vtex, tr(vx, vy + 1.35, vz + 0.53, 0.62, 0.62, 0.04)).unlit());
        }
        draws.push(hl(DrawCmd::opaque(MeshId::Octahedron, TexId::Brass, trr(0.0, hy(0.0, -39.0) + 1.85 + (t * 1.4).sin() * 0.14, -39.0, Quat::from_rotation_y(t * 0.7), 1.05, 1.55, 1.05)).emissive(1.0, 0.84, 0.36, if state.awakened { 3.2 } else if state.vault_unlocked { 1.8 } else { 0.4 }), InteractAction::ActivateLinkingEngine));

        // 7 Lore Leaf Lecterns (Pages I-V, VII)
        for &(lx, lz, idx) in &[
            (1.5_f32, 29.8_f32, 0usize),
            (24.8, 5.4, 1),
            (-24.8, 5.4, 2),
            (16.6, -16.8, 3),
            (-23.2, -17.2, 4),
            (11.3, 24.4, 6),
        ] {
            let ly = hy(lx, lz);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(lx, ly + 0.55, lz, 0.24, 1.1, 0.24)).color(0.90, 0.78, 0.60, 1.0));
            draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::White, trr(lx, ly + 1.18, lz, Quat::from_rotation_x(-0.42), 0.55, 0.05, 0.42)).color(0.95, 0.88, 0.72, 1.0).emissive(1.0, 0.90, 0.62, if state.collected_pages[idx] { 0.08 } else { 0.42 }).no_shadow(), InteractAction::CollectPage(idx)));
        }

        // 5 Recoverable Clockwork Relics (golden gears floating above plinths)
        for (ri, &[rx, rz]) in SOLARIS_RELICS.iter().enumerate() {
            if !state.collected_relics[ri] {
                let ry = hy(rx, rz) + 1.0 + (t * 2.2 + ri as f32).sin() * 0.14;
                draws.push(hl(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(rx, ry, rz, Quat::from_rotation_y(t * 1.4 + ri as f32), 0.45, 0.14, 0.45)).pbr(0.96, 0.14).emissive(1.0, 0.80, 0.28, 0.75).no_shadow(), InteractAction::CollectRelic(ri)));
            }
        }

        // 4 Collectible Wax Cylinders
        for (ci, &[cx, cz]) in SOLARIS_CYLINDERS.iter().enumerate() {
            if !state.collected_cylinders[ci] {
                let cy = hy(cx, cz) + 0.62 + (t * 2.0 + ci as f32).sin() * 0.08;
                draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(cx, cy, cz, 0.16, 0.34, 0.16)).pbr(0.9, 0.2).emissive(0.28, 0.92, 0.84, 0.65).no_shadow(), InteractAction::CollectCylinder(ci)));
            }
        }

        // 14 Curving Swaying Desert Palm Trees (first 4 pulse jewel colors for the Oasis Prism puzzle!)
        for (ti, &(px, pz, scale, lean)) in PALM_TREES.iter().enumerate() {
            let base_y = hy(px, pz).max(0.4);
            let sway = (t * 1.3 + ti as f32 * 1.7).sin() * 0.06;
            let trunk_h = 5.4 * scale;
            // Curved 2-segment trunk
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Wood, trr(px, base_y + trunk_h * 0.26, pz, Quat::from_rotation_z(lean * 0.18 + sway * 0.4), 0.28 * scale, trunk_h * 0.56, 0.28 * scale)).color(0.58, 0.44, 0.30, 1.0));
            let top_x = px - lean * 0.75 * scale;
            let top_y = base_y + trunk_h;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Wood, trr(top_x + lean * 0.35 * scale, base_y + trunk_h * 0.74, pz, Quat::from_rotation_z(lean * 0.32 + sway), 0.20 * scale, trunk_h * 0.56, 0.20 * scale)).color(0.62, 0.48, 0.32, 1.0));

            // 7 Arching emerald palm fronds (.no_shadow() for crisp fast rendering)
            for f in 0..7 {
                let fa = (f as f32 / 7.0) * TAU + ti as f32 * 0.5;
                let frot = Quat::from_rotation_y(fa) * Quat::from_rotation_z(1.18 + sway * 1.8);
                draws.push(
                    DrawCmd::opaque(MeshId::Cone, TexId::Turf, trr(top_x + fa.sin() * 1.15 * scale, top_y - 0.15 * scale, pz + fa.cos() * 1.15 * scale, frot, 0.52 * scale, 2.55 * scale, 0.18 * scale))
                        .color(0.18, 0.58, 0.24, 1.0)
                        .pbr(0.0, 0.68)
                        .no_shadow(),
                );
            }
            // Sentinel coastal palm lantern pulses matching Oasis Prism puzzle
            if let Some((pulses, color_idx)) = state.sentinel_tree_signal(ti) {
                let cyc = (t * 0.95) % (pulses as f32 + 1.8);
                let pulse_on = cyc < pulses as f32 && (cyc.fract() < 0.48);
                let jcol = YULE_COLORS[color_idx.min(4)].1;
                draws.push(
                    DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(top_x, top_y - 0.65 * scale, pz, 0.34, 0.34, 0.34))
                        .color(jcol[0], jcol[1], jcol[2], 1.0)
                        .emissive(jcol[0], jcol[1], jcol[2], if pulse_on || state.yule_solved { 3.2 } else { 0.35 })
                        .no_shadow(),
                );
            }
        }

        // In-flight snowballs/sand-spheres, surface splatters, burst puffs & splash ring
        crate::realm::push_snowball_fx_draws(&mut draws, state, [0.95, 0.89, 0.76]);

        (frame, draws)
    }

    fn map_spec(&self, state: &GameState) -> RealmMapSpec {
        let sandstone = [184, 152, 108, 255];
        let bridge_col = if state.bridge_lowered {
            [218, 174, 88, 255]
        } else {
            [86, 106, 114, 95]
        };
        let paths = vec![
            MapPath { a: [-28.0, 2.0], b: [28.0, 2.0], width: 13.0, color: sandstone },
            MapPath { a: [0.0, 35.0], b: [0.0, 0.0], width: 13.0, color: sandstone },
            MapPath { a: [0.0, 0.0], b: [-20.0, -20.0], width: 11.0, color: sandstone },
            MapPath { a: [0.0, 0.0], b: [19.0, -19.0], width: 11.0, color: sandstone },
            MapPath { a: [2.5, 25.5], b: [13.5, 25.5], width: 8.0, color: sandstone },
            MapPath { a: [0.0, -12.0], b: [0.0, -32.0], width: 9.0, color: bridge_col },
            MapPath {
                a: [-28.0, 2.0],
                b: [0.0, 0.0],
                width: if state.foundry_solved { 4.0 } else { 2.0 },
                color: if state.foundry_solved { [255, 184, 77, 255] } else { [120, 88, 56, 255] },
            },
            MapPath {
                a: [28.0, 2.0],
                b: [0.0, 0.0],
                width: if state.conservatory_solved { 4.0 } else { 2.0 },
                color: if state.conservatory_solved { [59, 224, 164, 255] } else { [60, 110, 92, 255] },
            },
            MapPath {
                a: [-20.0, -20.0],
                b: [0.0, 0.0],
                width: if state.observatory_solved { 4.0 } else { 2.0 },
                color: if state.observatory_solved { [92, 179, 255, 255] } else { [68, 96, 128, 255] },
            },
        ];
        let nodes = vec![
            MapNode { pos: [0.0, 0.0], radius: 33.0, label: "Sun-Dial", dot_color: [240, 207, 133], lit: true },
            MapNode { pos: [-28.0, 2.0], radius: 25.0, label: "Sluices", dot_color: [255, 184, 77], lit: state.foundry_solved },
            MapNode { pos: [28.0, 2.0], radius: 25.0, label: "Chimes", dot_color: [59, 224, 164], lit: state.conservatory_solved },
            MapNode { pos: [-20.0, -20.0], radius: 23.0, label: "Heliostat", dot_color: [92, 179, 255], lit: state.observatory_solved },
            MapNode { pos: [19.0, -19.0], radius: 20.0, label: "Lookout", dot_color: [233, 217, 180], lit: false },
            MapNode { pos: [13.5, 25.5], radius: 15.0, label: "Beacon", dot_color: [255, 184, 77], lit: true },
            MapNode { pos: [0.0, -39.0], radius: 24.0, label: "Sun-Vault", dot_color: [240, 207, 133], lit: state.bridge_lowered },
        ];
        let relic_coords = SOLARIS_RELICS
            .iter()
            .enumerate()
            .map(|(i, &pos)| (pos, state.collected_relics[i]))
            .collect();
        let legend = vec![
            ([255, 184, 77], "West: Tidal Sluice Cistern"),
            ([59, 224, 164], "East: Wind-Chime Pavilion"),
            ([92, 179, 255], "NW: Heliostat Mesa"),
            ([233, 217, 180], "NE: Palm Cliff Lookout"),
            ([240, 207, 133], "North: Sunken Sun-Vault"),
        ];
        RealmMapSpec {
            bounds_min: [-45.0, -52.0],
            bounds_max: [45.0, 42.0],
            water_bg: [14, 78, 92],
            land_fill: [188, 152, 98],
            paths,
            nodes,
            relic_coords,
            legend,
        }
    }

    fn cableway_pos(&self, progress: f32) -> Vec3 {
        let p = progress.clamp(0.0, 1.0);
        Vec3::new(-14.0 + p * 28.0, 8.8 - (p * PI).sin() * 1.4, -18.0)
    }

    fn skiff_pose(&self, progress: f32, t: f32) -> (Vec3, f32) {
        let ang = progress * TAU;
        let x = -5.6 - ang.sin() * 18.0;
        let z = 32.0 + (1.0 - ang.cos()) * 11.0;
        let bob = (t * 1.4).sin() * 0.14;
        (Vec3::new(x, 0.25 + bob, z), ang + FRAC_PI_2)
    }

    fn disembark_pose(&self, ride: RideState, bridge_lowered: bool) -> (Vec3, &'static str) {
        match ride {
            RideState::SkiffCruise { .. } => {
                let y = solaris_terrain_height(-1.6, 30.8, bridge_lowered);
                (Vec3::new(-1.6, y + 1.75, 30.8), "Moored the sun-sail skiff at the Sun-Bleached Pier.")
            }
            RideState::Cableway { progress, .. } => {
                if progress < 0.5 {
                    let y = solaris_terrain_height(-14.5, -17.0, bridge_lowered);
                    (Vec3::new(-14.5, y + 1.75, -17.0), "Stepped onto the Heliostat Mesa.")
                } else {
                    let y = solaris_terrain_height(14.8, -16.8, bridge_lowered);
                    (Vec3::new(14.8, y + 1.75, -16.8), "Stepped onto the Palm Cliff Lookout.")
                }
            }
            RideState::Walking => (self.spawn_pose().0, ""),
        }
    }

    fn organ_center(&self) -> [f32; 2] {
        [28.0, 2.0]
    }

    fn snowball_targets(&self) -> (Option<Vec3>, Option<Vec3>, Option<Vec3>) {
        (
            None,
            Some(Vec3::new(15.2, 4.1, 27.6)),
            Some(Vec3::new(-4.2, 5.4, 9.6)),
        )
    }

    fn collide_snowball(&self, prev: Vec3, next: Vec3, bridge_lowered: bool) -> Option<(Vec3, Vec3)> {
        crate::realm::collide_snowball_geometry(
            prev,
            next,
            |x, z| solaris_terrain_height(x, z, bridge_lowered),
            &self.obstacles,
            &[],
            &self.interactables,
        )
    }
}
