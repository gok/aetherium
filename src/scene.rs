use glam::{Mat4, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::renderer::{DrawCmd, FrameUniform, MeshId};
use crate::state::{
    GameState, InteractAction, RideState, WeatherMode, CONDUIT_SYMBOLS, CYLINDER_META,
    LIGHTHOUSE_TINTS, ORGAN_NOTES, ORGAN_TIMBRES, RELIC_META, YULE_COLORS, YULE_PATTERNS,
};

pub fn cableway_gondola_pos(progress: f32) -> Vec3 {
    let cab_a = Vec3::new(-15.2, 11.4, -19.0);
    let cab_b = Vec3::new(15.8, 10.2, -18.8);
    let u = progress.clamp(0.0, 1.0);
    let x_loc = u - 0.5;
    let base = cab_a.lerp(cab_b, u);
    Vec3::new(base.x, base.y - 1.4 * (1.0 - 4.0 * x_loc * x_loc) - 1.45, base.z)
}

pub fn skiff_cruise_pose(progress: f32, t: f32) -> (Vec3, f32) {
    let pts: [Vec2; 8] = [
        Vec2::new(-6.4, 31.5),
        Vec2::new(-2.0, 44.0),
        Vec2::new(28.0, 38.0),
        Vec2::new(48.0, 4.0),
        Vec2::new(30.0, -34.0),
        Vec2::new(0.0, -58.0),
        Vec2::new(-44.0, -28.0),
        Vec2::new(-42.0, 16.0),
    ];
    let n = pts.len() as f32;
    let u = progress.rem_euclid(1.0) * n;
    let i1 = u.floor() as usize % pts.len();
    let i0 = (i1 + pts.len() - 1) % pts.len();
    let i2 = (i1 + 1) % pts.len();
    let i3 = (i1 + 2) % pts.len();
    let s = u.fract();
    let catmull = |p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, f: f32| -> Vec2 {
        let f2 = f * f;
        let f3 = f2 * f;
        0.5 * ((2.0 * p1)
            + (-p0 + p2) * f
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * f2
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * f3)
    };
    let pos2 = catmull(pts[i0], pts[i1], pts[i2], pts[i3], s);
    let nxt2 = catmull(pts[i0], pts[i1], pts[i2], pts[i3], (s + 0.04).min(1.0));
    let dir = (nxt2 - pos2).normalize_or(Vec2::new(0.0, 1.0));
    // Boat bow points along local -Z, so yaw aligns -Z with `dir`
    let yaw = (-dir.x).atan2(-dir.y);
    let bob_y = 0.46 + (t * 1.35).sin() * 0.24 + (t * 1.55 + 1.1).cos() * 0.12;
    (Vec3::new(pos2.x, bob_y, pos2.y), yaw)
}

use glam::Vec2;
use crate::textures::TexId;
use crate::world::{get_terrain_height, Obstacle, WallSegment};

pub struct Interactable {
    pub action: InteractAction,
    pub min: Vec3,
    pub max: Vec3,
    pub label: String,
    pub hint: String,
    pub enabled: bool,
}

impl Interactable {
    fn from_center(action: InteractAction, center: Vec3, half: Vec3, label: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            action,
            min: center - half,
            max: center + half,
            label: label.into(),
            hint: hint.into(),
            enabled: true,
        }
    }
}

pub struct WorldScene {
    pub obstacles: Vec<Obstacle>,
    pub walls: Vec<WallSegment>,
    pub interactables: Vec<Interactable>,
    pub valve_rot: [f32; 4],
    pub gauge_angles: [f32; 3],
    pub pipe_heights: [f32; 4],
    pub ring_angles: [f32; 3],
    pub dome_rot: f32,
    pub master_lever_ang: f32,
    pub chrono_lever_ang: f32,
    pub bleed_lever_kick: f32,
    pub organ_lever_kick: f32,
    pub align_lever_kick: f32,
}

impl WorldScene {
    pub fn new() -> Self {
        let mut s = Self {
            obstacles: Vec::new(),
            walls: Vec::new(),
            interactables: Vec::new(),
            valve_rot: [0.0; 4],
            gauge_angles: [PI * 0.75; 3],
            pipe_heights: [
                ORGAN_NOTES[1].2,
                ORGAN_NOTES[0].2,
                ORGAN_NOTES[4].2,
                ORGAN_NOTES[2].2,
            ],
            ring_angles: [-6.0 * FRAC_PI_4, -3.0 * FRAC_PI_4, -1.0 * FRAC_PI_4],
            dome_rot: 0.0,
            master_lever_ang: 0.48,
            chrono_lever_ang: 0.44,
            bleed_lever_kick: 0.0,
            organ_lever_kick: 0.0,
            align_lever_kick: 0.0,
        };
        s.build_obstacles();
        s.build_interactables();
        s
    }

    fn build_obstacles(&mut self) {
        let mut add = |x: f32, z: f32, r: f32| self.obstacles.push(Obstacle { x, z, radius: r });
        let mut add_wall = |ax: f32, az: f32, bx: f32, bz: f32, r: f32| {
            self.walls.push(WallSegment { ax, az, bx, bz, radius: r });
        };

        // Pier bollards & brass balustrades (East side opens z=26.0..29.0 for Lighthouse Trestle!)
        for z in [23.0, 27.6, 32.2, 36.8] {
            add(-3.4, z, 0.35);
            if (z - 27.6_f32).abs() > 0.2 {
                add(3.4, z, 0.35);
            }
        }
        add(3.4, 26.0, 0.35);
        add(3.4, 29.0, 0.35);
        add_wall(-3.4, 23.0, -3.4, 36.8, 0.48);
        add_wall(3.4, 23.0, 3.4, 26.0, 0.48);
        add_wall(3.4, 29.0, 3.4, 36.8, 0.48);
        // East Lighthouse Trestle guardrails & Harbor Lighthouse Terrace perimeter
        add_wall(3.4, 25.8, 10.0, 25.8, 0.48);
        add_wall(3.4, 29.2, 10.0, 29.2, 0.48);
        add(14.2, 27.5, 2.35);
        let lh_segs = 10;
        for i in 0..lh_segs {
            let a1 = (i as f32 / lh_segs as f32) * TAU;
            let a2 = ((i + 1) as f32 / lh_segs as f32) * TAU;
            let mid_a = (a1 + a2) * 0.5;
            if mid_a.cos() < -0.78 || i == 1 {
                continue;
            }
            add_wall(
                14.2 + a1.cos() * 4.65,
                27.5 + a1.sin() * 4.65,
                14.2 + a2.cos() * 4.65,
                27.5 + a2.sin() * 4.65,
                0.45,
            );
        }
        add(11.4, 26.2, 0.55); // Fresnel Prism Console
        add(16.8, 29.2, 0.55); // Bronze Harbor Bell frame
        add(12.6, 30.2, 0.55); // Page VII Lectern
        add(3.8, 10.6, 0.58);  // Brass Sky Mortar
        // Sea-Cave Grotto outer walls, Page VIII lectern & Sunken Music Box
        for gi in 0..8 {
            let ga = (gi as f32 / 8.0) * TAU;
            // Skip NW stair entry facing (-1, -1)
            if ga.cos() < -0.35 && ga.sin() < -0.35 {
                continue;
            }
            add(20.8 + ga.cos() * 3.55, 35.8 + ga.sin() * 3.55, 0.72);
        }
        add(22.6, 36.2, 0.52); // Page VIII Lectern
        add(19.6, 37.4, 0.52); // Sunken Brass Music Box
        // Plaza Weather-Machine, Pneumatic Tube Station & Cableway boarding posts
        add(-9.2, -6.2, 0.72);
        add(9.4, -5.8, 0.72);
        add(-14.2, -17.8, 0.44);
        add(13.8, -18.2, 0.44);
        // Welcome Arch plinths, semaphore post, and pier cargo crates/barrels
        add(-3.3, 22.2, 0.72);
        add(3.3, 22.2, 0.72);
        add(2.95, 24.4, 0.68);
        add(-2.65, 36.1, 0.65);
        add(-2.45, 35.25, 0.52);
        add(2.65, 35.9, 0.62);
        add(2.68, 36.85, 0.65);
        add(2.12, 36.55, 0.60);
        add(-2.68, 33.4, 0.62);
        // Central Plaza perimeter brass balustrades
        let rail_arcs: &[&[f32]] = &[&[0.68, 0.92, 1.16], &[1.98, 2.22, 2.46]];
        for arc in rail_arcs {
            for w in arc.windows(2) {
                let (a1, a2) = (w[0], w[1]);
                add_wall(a1.cos() * 13.0, a1.sin() * 13.0, a2.cos() * 13.0, a2.sin() * 13.0, 0.48);
            }
        }
        // West & East Causeway side curbs and overhead pipe arch pillars
        add_wall(-24.15, -0.26, -10.35, -0.26, 0.50);
        add_wall(-24.15, 6.26, -10.35, 6.26, 0.50);
        add_wall(10.35, -0.26, 24.15, -0.26, 0.50);
        add_wall(10.35, 6.26, 24.15, 6.26, 0.50);
        // Central spire + 4 beacons
        add(0.0, 0.0, 3.45);
        add(-3.2, 1.5, 0.76);
        add(3.2, 1.5, 0.76);
        add(-2.0, -2.8, 0.76);
        add(2.0, -2.8, 0.76);
        // Master Ignition pedestal + gate towers
        add_wall(-1.25, -12.6, 1.25, -12.6, 0.95);
        add(-3.9, -13.9, 1.0);
        add(3.9, -13.9, 1.0);
        // Lecterns (Pages I..V)
        add(2.3, 29.0, 0.65);
        add(-28.4, -1.2, 0.65);
        add(28.4, 8.9, 0.65);
        add(21.8, -20.8, 0.65);
        add(-25.2, -18.6, 0.65);
        // Gas streetlamps
        for &(lx, lz) in &[
            (-3.1, 34.0), (3.1, 34.0), (-3.1, 25.0), (3.1, 25.0),
            (-3.4, 13.5), (3.4, 13.5), (-9.5, 5.8), (9.5, 5.8),
            (-21.0, 0.1), (21.0, 0.1), (-12.8, -8.8), (11.8, -11.8),
            (-3.8, -12.8), (3.8, -12.8), (-5.5, -34.5), (5.5, -34.5),
        ] {
            add(lx, lz, 0.42);
        }
        // Foundry walls (continuous segments sealing gaps; East opening kept wide!)
        for i in 0..14 {
            let a = (i as f32 / 14.0) * TAU;
            if a.cos() > 0.72 { continue; }
            add(-32.0 + a.cos() * 9.0, 4.0 + a.sin() * 9.0, 1.35);
            let a2 = (((i + 1) % 14) as f32 / 14.0) * TAU;
            if a2.cos() <= 0.72 {
                add_wall(
                    -32.0 + a.cos() * 9.0,
                    4.0 + a.sin() * 9.0,
                    -32.0 + a2.cos() * 9.0,
                    4.0 + a2.sin() * 9.0,
                    0.85,
                );
            }
        }
        add(-32.0 + 8.6, 4.0 - 2.9, 0.75);
        add(-32.0 + 8.6, 4.0 + 2.9, 0.75);
        add(-36.6, 4.0, 2.9);
        add_wall(-31.65, -0.3, -31.65, 8.3, 1.15);
        add(-29.6, 9.2, 0.68);
        // Conservatory pillars/walls (continuous glass-bay walls; West opening kept wide!)
        for i in 0..8 {
            let a = (i as f32 / 8.0) * TAU + PI / 8.0;
            add(32.0 + a.cos() * 8.8, 4.0 + a.sin() * 8.8, 0.68);
            let mid_a = a + PI / 8.0;
            if mid_a.cos() < -0.65 { continue; }
            let a2 = ((i + 1) as f32 / 8.0) * TAU + PI / 8.0;
            add_wall(
                32.0 + a.cos() * 8.4,
                4.0 + a.sin() * 8.4,
                32.0 + a2.cos() * 8.4,
                4.0 + a2.sin() * 8.4,
                0.80,
            );
        }
        add_wall(34.2, -0.2, 34.2, 8.2, 1.35);
        add(34.6, -1.1, 0.95);
        add(34.6, 9.1, 0.95);
        add(26.2, -0.4, 0.78);
        add(26.2, 8.4, 0.78);
        add(31.4, 8.6, 0.68);
        // Relocated Antique Brass Phonograph in Central Clockwork Plaza (clear of steam grates & causeway)
        add(5.8, -2.0, 0.88);
        // Grand Clockwork Yule Tree, Clockwork Snowman & Brass Clockwork Owl perch
        add(-8.4, -2.4, 2.05);
        add(5.2, 20.6, 0.95);
        add(-4.2, 10.6, 0.62);
        // Observatory walls (continuous tangent segments per stone bay; SE opening kept wide!)
        for i in 0..12 {
            let a = (i as f32 / 12.0) * TAU;
            let diff = ((a - FRAC_PI_4).sin()).atan2((a - FRAC_PI_4).cos()).abs();
            if diff < 0.62 { continue; }
            let cx = -22.0 + a.cos() * 8.1;
            let cz = -22.0 + a.sin() * 8.1;
            let tx = -a.sin() * 2.15;
            let tz = a.cos() * 2.15;
            add_wall(cx - tx, cz - tz, cx + tx, cz + tz, 0.85);
        }
        add(-22.0, -22.0, 1.85);
        // Full-width rotated console at (-18.8, -18.8) (Quat::from_rotation_y(FRAC_PI_4))
        add_wall(-18.8 - 1.84, -18.8 + 1.84, -18.8 + 1.84, -18.8 - 1.84, 0.95);
        // Lookout columns + perimeter brass railings (segment i=2 open for SW entrance) + spyglass
        for i in 0..6 {
            let a = (i as f32 / 6.0) * TAU;
            add(20.0 + a.cos() * 5.2, -20.0 + a.sin() * 5.2, 0.55);
            if i != 2 {
                let a2 = ((i + 1) as f32 / 6.0) * TAU;
                add_wall(
                    20.0 + a.cos() * 5.2,
                    -20.0 + a.sin() * 5.2,
                    20.0 + a2.cos() * 5.2,
                    -20.0 + a2.sin() * 5.2,
                    0.48,
                );
            }
        }
        add(18.4, -21.2, 0.78);
        // Sanctum colonnade + Linking Engine core + 4 Vault Resonator pedestals
        for i in 0..8 {
            let a = (i as f32 / 8.0) * TAU + PI / 8.0;
            add(a.cos() * 8.2, -42.0 + a.sin() * 8.2, 0.95);
        }
        add(0.0, -42.0, 1.75);
        for &(vx, vz) in &[(-3.6_f32, -38.4_f32), (3.6, -38.4), (-3.6, -45.6), (3.6, -45.6)] {
            add(vx, vz, 0.85);
        }
        // Kinetic steampunk gizmos & plaza contraptions
        add(-10.8, 6.2, 1.0);
        add(10.8, 6.2, 1.0);
        add(-5.6, -10.8, 0.95);
        add(5.6, -10.8, 0.95);
        add(6.8, 8.8, 1.35);
        add_wall(5.6, 8.0, 8.0, 8.0, 0.78);
        add(-33.4, -0.6, 0.75);
        // Heavy steamworks machinery
        add_wall(-9.0, 8.6, -5.4, 8.6, 1.25);
        add_wall(-26.3, 9.5, -23.3, 9.5, 1.35);
        add(-3.15, 26.2, 0.55);
    }

    fn build_interactables(&mut self) {
        self.interactables.clear();
        let p_y = |x: f32, z: f32| get_terrain_height(x, z, false);

        // Journal Page I..V (clues cross-pollinated away from their machines)
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(0), Vec3::new(2.3, p_y(2.3, 29.0) + 1.0, 29.0),
            Vec3::new(0.6, 0.9, 0.6), "Weathered Ledger Leaf", "Read",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(1), Vec3::new(28.4, p_y(28.4, 8.9) + 1.0, 8.9),
            Vec3::new(0.6, 0.9, 0.6), "Weathered Ledger Leaf", "Read",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(2), Vec3::new(-28.4, p_y(-28.4, -1.2) + 1.0, -1.2),
            Vec3::new(0.6, 0.9, 0.6), "Weathered Ledger Leaf", "Read",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(3), Vec3::new(21.8, p_y(21.8, -20.8) + 1.0, -20.8),
            Vec3::new(0.6, 0.9, 0.6), "Weathered Ledger Leaf", "Read",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(4), Vec3::new(-25.2, p_y(-25.2, -18.6) + 1.0, -18.6),
            Vec3::new(0.6, 0.9, 0.6), "Weathered Ledger Leaf", "Read",
        ));
        // Arrival Pier Semaphore Telegraph
        self.interactables.push(Interactable::from_center(
            InteractAction::InspectTelegraph, Vec3::new(2.95, 3.0, 24.4),
            Vec3::new(0.7, 1.5, 0.7), "Harbor Semaphore", "Inspect",
        ));
        // Grand Chronometer Console controls (Central Plaza, plaza-facing -Z side)
        self.interactables.push(Interactable::from_center(
            InteractAction::CycleChronoHour, Vec3::new(6.05, 5.45, 7.62),
            Vec3::new(0.36, 0.55, 0.45), "Brass Hour Wheel", "Turn",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CycleChronoQuarter, Vec3::new(6.80, 5.45, 7.62),
            Vec3::new(0.36, 0.55, 0.45), "Brass Minute Wheel", "Turn",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CycleChronoTide, Vec3::new(7.55, 5.45, 7.62),
            Vec3::new(0.36, 0.55, 0.45), "Tide Wheel", "Turn",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::TestChronometer, Vec3::new(8.15, 5.55, 7.95),
            Vec3::new(0.45, 0.85, 0.48), "Escapement Lever", "Pull",
        ));
        // 4 Sanctum Vault Resonator Pedestals
        for (slot, &(vx, vz)) in [(-3.6_f32, -38.4_f32), (3.6, -38.4), (-3.6, -45.6), (3.6, -45.6)].iter().enumerate() {
            self.interactables.push(Interactable::from_center(
                InteractAction::CycleVaultSeal(slot), Vec3::new(vx, 5.55, vz),
                Vec3::new(0.7, 1.1, 0.7), format!("Vault Resonator {}", ["I", "II", "III", "IV"][slot]), "Turn",
            ));
        }

        // Grand Clockwork Yule Tree Solstice Prism Dials (I..IV) & Clara's Keepsake Box
        let yt = Vec3::new(-8.4, 4.05, -2.4);
        for (slot, &ang) in [-0.35_f32, 0.35, 1.05, 1.75].iter().enumerate() {
            let px = yt.x + ang.cos() * 1.52;
            let pz = yt.z + ang.sin() * 1.52;
            self.interactables.push(Interactable::from_center(
                InteractAction::CycleYuleDial(slot), Vec3::new(px, yt.y + 0.78, pz),
                Vec3::new(0.42, 0.72, 0.42),
                format!("Glass Prism {}", ["I", "II", "III", "IV"][slot]),
                "Turn",
            ));
        }
        self.interactables.push(Interactable::from_center(
            InteractAction::InspectYuleBox, Vec3::new(yt.x + 1.48, yt.y + 0.35, yt.z + 1.12),
            Vec3::new(0.62, 0.56, 0.62), "Clockwork Keepsake Box", "Examine",
        ));

        // Foundry 4 valves + reset lever
        for i in 0..4 {
            let vz = 4.0 + (i as f32 - 1.5) * 2.05;
            self.interactables.push(Interactable::from_center(
                InteractAction::ToggleValve(i), Vec3::new(-30.7, 5.53, vz),
                Vec3::new(0.6, 0.78, 0.75), format!("Iron Valve {}", ["I", "II", "III", "IV"][i]), "Turn",
            ));
        }
        self.interactables.push(Interactable::from_center(
            InteractAction::ResetValves, Vec3::new(-29.6, 5.2, 9.2),
            Vec3::new(0.65, 1.0, 0.65), "Bleed Lever", "Pull",
        ));

        // Conservatory 4 pipes + lever
        for i in 0..4 {
            let pz = 4.0 + (i as f32 - 1.5) * 1.95;
            self.interactables.push(Interactable::from_center(
                InteractAction::CycleOrganPipe(i), Vec3::new(33.2, 5.55, pz),
                Vec3::new(0.75, 1.1, 0.8), format!("Organ Stop {}", ["I", "II", "III", "IV"][i]), "Shift",
            ));
        }
        // Relocated Antique Brass Phonograph in Central Clockwork Plaza
        self.interactables.push(Interactable::from_center(
            InteractAction::PlayPhonograph, Vec3::new(5.8, 5.25, -2.0),
            Vec3::new(0.85, 1.2, 0.85), "Brass Phonograph", "Wind crank",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::TestOrganChord, Vec3::new(31.4, 5.25, 8.6),
            Vec3::new(0.7, 1.1, 0.7), "Organ Lever", "Pull",
        ));

        // Observatory 3 crank wheels + align lever (console rotated PI/4 at (-18.8, 6.55, -18.8))
        let console_pos = Vec3::new(-18.8, 6.55, -18.8);
        let console_rot = Quat::from_rotation_y(FRAC_PI_4);
        let wheel_names = ["Outer Brass Wheel", "Middle Brass Wheel", "Inner Brass Wheel"];
        for i in 0..3 {
            let local = Vec3::new((i as f32 - 1.0) * 1.6, 1.1, 0.68);
            let wp = console_pos + console_rot * local;
            self.interactables.push(Interactable::from_center(
                InteractAction::RotateAstrolabe(i), wp,
                Vec3::new(0.68, 0.78, 0.68), wheel_names[i], "Turn",
            ));
        }
        let lever_wp = console_pos + console_rot * Vec3::new(2.4, 1.35, 0.42);
        self.interactables.push(Interactable::from_center(
            InteractAction::AlignAstrolabe, lever_wp,
            Vec3::new(0.62, 0.9, 0.62), "Dome Lever", "Pull",
        ));

        // Lookout Brass Spyglass
        self.interactables.push(Interactable::from_center(
            InteractAction::OpenSpyglass, Vec3::new(18.4, 6.75, -21.2),
            Vec3::new(0.7, 1.0, 0.7), "Brass Spyglass", "Look through",
        ));

        // Master Ignition Lever
        self.interactables.push(Interactable::from_center(
            InteractAction::PullMasterIgnition, Vec3::new(0.0, 5.3, -12.6),
            Vec3::new(1.3, 1.2, 0.9), "Bridge Lever", "Pull",
        ));

        // Linking Engine
        self.interactables.push(Interactable::from_center(
            InteractAction::ActivateLinkingEngine, Vec3::new(0.0, 7.2, -42.0),
            Vec3::new(2.0, 2.4, 2.0), "Aetherium Core", "Engage",
        ));

        // Interactive Clockwork Wonders: Brass Owl, Harbor Steam Whistle, Snowman Hat
        self.interactables.push(Interactable::from_center(
            InteractAction::InteractClockworkOwl, Vec3::new(-4.2, 5.45, 10.6),
            Vec3::new(0.55, 0.75, 0.55), "Brass Clockwork Owl", "Wind key",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::SoundHarborWhistle, Vec3::new(-2.72, 3.05, 26.2),
            Vec3::new(0.58, 0.95, 0.58), "Harbor Steam Whistle", "Pull chain",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::TipSnowmanHat, Vec3::new(5.2, p_y(5.2, 20.6) + 1.8, 20.6),
            Vec3::new(0.95, 1.35, 0.95), "Clockwork Snowman", "Tip hat",
        ));

        // Harbor Lighthouse Terrace: Page VII, Fresnel Lens Console, Bronze Fog-Bell, Fireworks Mortar
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(6), Vec3::new(12.6, 3.6, 30.2),
            Vec3::new(0.6, 0.9, 0.6), "Weathered Ledger Leaf", "Read",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CycleLighthouseTint, Vec3::new(11.4, 3.65, 26.2),
            Vec3::new(0.65, 0.95, 0.65), "Fresnel Lens Console", "Shift lens",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::RingLighthouseBell, Vec3::new(16.8, 4.15, 29.2),
            Vec3::new(0.75, 1.15, 0.75), "Bronze Harbor Bell", "Ring bell",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::LaunchSolsticeFireworks, Vec3::new(3.8, 5.15, 10.6),
            Vec3::new(0.65, 0.95, 0.65), "Brass Sky Mortar", "Examine",
        ));

        // Five Lost Gilded Clockwork Relics across the outer corners of the isle
        for (i, &(name, _, [rx, rz])) in RELIC_META.iter().enumerate() {
            let ry = p_y(rx, rz) + 0.95;
            self.interactables.push(Interactable::from_center(
                InteractAction::CollectRelic(i), Vec3::new(rx, ry, rz),
                Vec3::new(0.55, 0.85, 0.55), name, "Collect",
            ));
        }

        // Grand Solstice Wonders: Weather-Machine, Pneumatic Tube, Yule Train, Snowball Pile, Rides, Grotto, Timbre & Cylinders
        self.interactables.push(Interactable::from_center(
            InteractAction::CycleWeather, Vec3::new(-9.2, 5.2, -6.2),
            Vec3::new(0.75, 1.1, 0.75), "Brass Weather-Machine", "Shift weather",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::FirePneumaticTube, Vec3::new(9.4, 5.2, -5.8),
            Vec3::new(0.75, 1.1, 0.75), "Pneumatic Mail Station", "Dispatch capsule",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::ToggleYuleTrain, Vec3::new(-6.0, 4.75, -2.4),
            Vec3::new(0.65, 0.85, 0.65), "Yule Train Switch", "Switch speed",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::ThrowSnowball, Vec3::new(2.6, p_y(2.6, 20.6) + 0.55, 20.6),
            Vec3::new(0.85, 0.85, 0.85), "Frosty Snowball Pile", "Toss snowball",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::BoardCableway(0), Vec3::new(-14.2, 7.4, -17.8),
            Vec3::new(0.44, 0.85, 0.44), "Aerial Cableway (Observatory)", "Board gondola",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::BoardCableway(1), Vec3::new(13.8, 6.4, -18.2),
            Vec3::new(0.44, 0.85, 0.44), "Aerial Cableway (Lookout)", "Board gondola",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::BoardSteamSkiff, Vec3::new(-2.85, 2.35, 31.5),
            Vec3::new(0.75, 1.0, 0.75), "Steam Skiff Mooring Bell", "Board skiff cruise",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CollectPage(7), Vec3::new(22.6, 1.95, 36.2),
            Vec3::new(0.65, 0.95, 0.65), "Weathered Ledger Leaf", "Read",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::PlayGrottoMusicBox, Vec3::new(19.6, 1.55, 37.4),
            Vec3::new(0.65, 0.95, 0.65), "Sunken Brass Music Box", "Wind key",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CycleOrganTimbre, Vec3::new(31.4, 5.25, -0.4),
            Vec3::new(0.7, 1.05, 0.7), "Harmonic Timbre Stop", "Switch instrument",
        ));
        self.interactables.push(Interactable::from_center(
            InteractAction::CyclePhonographTrack, Vec3::new(5.8, 5.05, -1.25),
            Vec3::new(0.65, 0.85, 0.65), "Wax Cylinder Rack", "Change cylinder",
        ));
        for (i, &(name, _, [cx, cz])) in CYLINDER_META.iter().enumerate() {
            let cy = p_y(cx, cz) + 0.72;
            self.interactables.push(Interactable::from_center(
                InteractAction::CollectCylinder(i), Vec3::new(cx, cy, cz),
                Vec3::new(0.55, 0.75, 0.55), format!("Wax Cylinder — {name}"), "Collect",
            ));
        }
    }

    pub fn update_labels(&mut self, state: &GameState) {
        for item in &mut self.interactables {
            match item.action {
                InteractAction::ToggleValve(i) => {
                    let open = state.foundry_valves[i];
                    item.label = format!("Iron Valve {} ({})", ["I", "II", "III", "IV"][i], if open { "Open" } else { "Closed" });
                    item.hint = "Turn".into();
                }
                InteractAction::CycleOrganPipe(i) => {
                    item.label = format!("Organ Stop {}", ["I", "II", "III", "IV"][i]);
                    item.hint = "Shift".into();
                }
                InteractAction::RotateAstrolabe(i) => {
                    item.label = ["Outer Brass Wheel", "Middle Brass Wheel", "Inner Brass Wheel"][i].into();
                    item.hint = "Turn".into();
                }
                InteractAction::CycleChronoHour => {
                    item.label = "Brass Hour Wheel".into();
                    item.hint = "Turn".into();
                }
                InteractAction::CycleChronoQuarter => {
                    item.label = "Brass Minute Wheel".into();
                    item.hint = "Turn".into();
                }
                InteractAction::CycleChronoTide => {
                    item.label = "Tide Wheel".into();
                    item.hint = "Turn".into();
                }
                InteractAction::CycleVaultSeal(slot) => {
                    item.label = format!("Vault Resonator {}", ["I", "II", "III", "IV"][slot.min(3)]);
                    item.hint = if state.vault_unlocked {
                        "Unsealed".into()
                    } else {
                        "Turn".into()
                    };
                }
                InteractAction::CycleYuleDial(slot) => {
                    if state.yule_solved {
                        let pat_name = YULE_PATTERNS[state.yule_pattern.min(4)].0;
                        item.label = format!("Solstice Prism {} — {pat_name}", ["I", "II", "III", "IV"][slot.min(3)]);
                        item.hint = "Shift lights".into();
                    } else {
                        item.label = format!("Glass Prism {}", ["I", "II", "III", "IV"][slot.min(3)]);
                        item.hint = "Turn".into();
                    }
                }
                InteractAction::InspectYuleBox => {
                    item.hint = if state.yule_solved {
                        "Open".into()
                    } else {
                        "Examine".into()
                    };
                }
                InteractAction::ActivateLinkingEngine => {
                    item.hint = if state.vault_unlocked {
                        "Engage".into()
                    } else {
                        "Examine".into()
                    };
                }
                InteractAction::CycleLighthouseTint => {
                    let tint_name = LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].0;
                    item.label = format!("Fresnel Lens — {tint_name}");
                    item.hint = "Shift lens".into();
                }
                InteractAction::LaunchSolsticeFireworks => {
                    if state.relics_found_count() == 5 || state.awakened {
                        item.label = "Brass Sky Mortar (Armed)".into();
                        item.hint = "Launch fireworks".into();
                    } else {
                        item.label = format!("Brass Sky Mortar ({}/5 Relics)", state.relics_found_count());
                        item.hint = "Examine".into();
                    }
                }
                InteractAction::CollectRelic(i) => {
                    item.enabled = !state.collected_relics[i.min(4)];
                }
                InteractAction::CycleWeather => {
                    item.label = format!("Weather-Machine — {}", state.weather.name());
                }
                InteractAction::ToggleYuleTrain => {
                    let lbl = ["Idle", "Cruise", "Express"][state.train_speed_mode.min(2)];
                    item.label = format!("Yule Train — {lbl}");
                }
                InteractAction::CycleOrganTimbre => {
                    item.label = format!("Timbre Stop — {}", ORGAN_TIMBRES[state.organ_timbre.min(2)]);
                }
                InteractAction::CollectCylinder(i) => {
                    item.enabled = !state.collected_cylinders[i.min(3)];
                }
                InteractAction::CyclePhonographTrack => {
                    let n = state.collected_cylinders.iter().filter(|&&b| b).count();
                    item.label = format!("Wax Cylinder Rack ({n}/4 Found)");
                }
                _ => {}
            }
        }
    }

    pub fn step_animations(&mut self, dt: f32, state: &mut GameState) {
        // Valve wheel smooth rotation
        for i in 0..4 {
            let tgt = if state.foundry_valves[i] { PI * 1.5 } else { 0.0 };
            self.valve_rot[i] += (tgt - self.valve_rot[i]) * (dt * 8.0).min(1.0);
        }
        // Gauge needles
        let p = state.foundry_pressures();
        for i in 0..3 {
            let frac = (p[i].clamp(0, 9) as f32) / 9.0;
            let tgt = PI * 0.75 - frac * PI * 1.5;
            self.gauge_angles[i] += (tgt - self.gauge_angles[i]) * (dt * 7.0).min(1.0);
        }
        // Organ pipe heights & pulse decay
        for i in 0..4 {
            let tgt = ORGAN_NOTES[state.organ_stops[i]].2;
            self.pipe_heights[i] += (tgt - self.pipe_heights[i]) * (dt * 8.0).min(1.0);
            state.organ_pulse[i] = (state.organ_pulse[i] - dt * 1.8).max(0.0);
        }
        // Astrolabe ring angles
        for i in 0..3 {
            let tgt = -(state.astrolabe_steps[i] as f32) * FRAC_PI_4;
            let mut diff = tgt - self.ring_angles[i];
            while diff > PI { diff -= TAU; }
            while diff < -PI { diff += TAU; }
            self.ring_angles[i] += diff * (dt * 7.0).min(1.0);
        }
        if state.observatory_solved {
            self.dome_rot += dt * 0.12;
        }
        // Drawbridge descent
        let target_bridge = if state.bridge_lowered { 0.0 } else { 1.32 };
        state.bridge_angle += (target_bridge - state.bridge_angle) * (dt * 1.4).min(1.0);

        // Smooth progressive sunrise / twilight blending
        let target_dawn = if state.awakened {
            1.0
        } else {
            state.conduits_lit_count() as f32 * 0.045
        };
        let dawn_rate = if state.awakened { dt * 0.42 } else { dt * 0.8 };
        state.dawn_blend += (target_dawn - state.dawn_blend) * dawn_rate.min(1.0);

        // Interactive wonder timers, steam bursts & camera rumble decay
        state.owl_react_timer = (state.owl_react_timer - dt).max(0.0);
        state.whistle_timer = (state.whistle_timer - dt).max(0.0);
        state.snowman_tip_timer = (state.snowman_tip_timer - dt).max(0.0);
        state.bell_swing_timer = (state.bell_swing_timer - dt).max(0.0);
        state.phono_spin_timer = (state.phono_spin_timer - dt).max(0.0);
        state.fireworks_timer = (state.fireworks_timer - dt).max(0.0);
        state.orrery_ripple_timer = (state.orrery_ripple_timer - dt).max(0.0);
        state.pneumatic_timer = (state.pneumatic_timer - dt).max(0.0);
        state.shutter_flash = (state.shutter_flash - dt * 2.8).max(0.0);
        let train_spd = match state.train_speed_mode {
            0 => 0.0,
            2 => 1.85,
            _ => 0.72,
        };
        state.train_angle = (state.train_angle + dt * train_spd) % TAU;
        if let Some((_, rem)) = &mut state.splash_pos {
            *rem -= dt;
            if *rem <= 0.0 {
                state.splash_pos = None;
            }
        }
        state.camera_shake = (state.camera_shake - dt * 0.85).max(0.0);
        for vb in &mut state.valve_burst {
            *vb = (*vb - dt * 1.45).max(0.0);
        }

        // Smooth mechanical lever throws & momentary spring-back kicks
        let ml_tgt = if state.bridge_lowered { -0.52 } else { 0.48 };
        self.master_lever_ang += (ml_tgt - self.master_lever_ang) * (dt * 6.5).min(1.0);
        let cl_tgt = if state.chrono_solved { -0.48 } else { 0.44 };
        self.chrono_lever_ang += (cl_tgt - self.chrono_lever_ang) * (dt * 6.5).min(1.0);
        self.bleed_lever_kick = (self.bleed_lever_kick - dt * 2.8).max(0.0);
        self.organ_lever_kick = (self.organ_lever_kick - dt * 2.8).max(0.0);
        self.align_lever_kick = (self.align_lever_kick - dt * 2.8).max(0.0);
    }

    pub fn build_frame(
        &self,
        state: &GameState,
        t: f32,
        view_proj: Mat4,
        cam_pos: Vec3,
        hovered: Option<InteractAction>,
    ) -> (FrameUniform, Vec<DrawCmd>) {
        let dawn = match state.weather {
            WeatherMode::GoldenMist => state.dawn_blend.max(0.56),
            _ => state.dawn_blend,
        };
        let sun_dir = Vec3::new(-0.75, 0.42 + dawn * 0.16, -0.35).normalize();
        let light_target = Vec3::new(0.0, 4.0, -4.0);
        let light_pos = light_target + sun_dir * 82.0;
        let light_view = Mat4::look_at_rh(light_pos, light_target, Vec3::Y);
        let light_proj = Mat4::orthographic_rh(-62.0, 62.0, -62.0, 62.0, 8.0, 175.0);
        let light_view_proj = light_proj * light_view;

        let mut pl_pos = [[0.0f32; 4]; 20];
        let mut pl_col = [[0.0f32; 4]; 20];
        let hearth_flicker = 1.0 + (t * 7.2).sin() * 0.08 + (t * 13.7).cos() * 0.04;
        let lamp_flicker = 1.0 + (t * 3.1).sin() * 0.03 + (t * 8.3).cos() * 0.015;
        let lantern_flicker = 0.94 + 0.06 * (t * 6.4).sin() + 0.03 * (t * 11.7).cos();
        let whistle_flare = if state.whistle_timer > 2.2 {
            ((state.whistle_timer - 2.2) / 1.4).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let arc_burst = if state.conduits_lit_count() == 4 {
            0.92 + 0.08 * (t * 17.0).sin()
        } else {
            let cyc = t - (t / 2.6).floor() * 2.6;
            let att = (cyc / 0.22).clamp(0.0, 1.0);
            let dec = 1.0 - ((cyc - 1.75) / 0.30).clamp(0.0, 1.0);
            let env = att * att * (3.0 - 2.0 * att) * dec * dec * (3.0 - 2.0 * dec);
            let shimmer = 0.86 + 0.14 * (t * 19.0).sin() * (t * 7.3).cos();
            0.10 + 0.90 * env * shimmer
        };
        let arc_f = ((arc_burst - 0.12) / 0.88).clamp(0.0, 1.0);
        let yule_tree_col = if state.yule_solved {
            let w = 0.5 + 0.5 * (t * 2.4).sin();
            match state.yule_pattern.min(4) {
                0 => [0.10 + 0.88 * w, 0.92 - 0.18 * w, 0.54 - 0.36 * w],
                1 => [0.96 * w + 0.06, 0.20 + 0.72 * (1.0 - w), 0.16 + 0.78 * (0.5 + 0.5 * (t * 3.1).cos())],
                2 => [0.98 * w + 0.08 * (1.0 - w), 0.16 + 0.74 * (1.0 - w), 0.12],
                3 => [0.14 + 0.34 * w, 0.62 + 0.32 * w, 1.0],
                _ => [0.35 + 0.65 * w, 0.82 - 0.20 * w, 0.85 - 0.45 * w],
            }
        } else {
            [1.0, 0.78, 0.36]
        };
        let dynamic_slot = if state.lantern_on {
            (Vec3::new(cam_pos.x, cam_pos.y - 0.20, cam_pos.z), 12.0, [1.0, 0.76, 0.38], 1.45 * lantern_flicker)
        } else {
            (Vec3::new(-8.4, 6.6, -2.4), 14.0, yule_tree_col, if state.yule_solved { 2.1 } else { 1.25 })
        };
        let lights: [(Vec3, f32, [f32; 3], f32); 20] = [
            // Pier & Harbor Ascent warm gas lamps (merged symmetric pairs free 2 hero slots!)
            (Vec3::new(0.0, 5.4, 34.0), 17.0, [1.0, 0.72, 0.36], 1.35 * lamp_flicker),
            (Vec3::new(0.0, 6.2, 24.5), 15.0, [1.0, 0.74, 0.40], 1.25),
            (Vec3::new(0.0, 7.8, 13.5), 17.0, [1.0, 0.74, 0.40], 1.30),
            // Central Orrery 4 Conduit Beacons (incl. CHRONO violet!)
            (Vec3::new(-3.2, 6.8, 1.5), 15.0, [1.0, 0.72, 0.28], if state.foundry_solved { 2.8 } else { 0.22 }),
            (Vec3::new(3.2, 6.8, 1.5), 15.0, [0.23, 0.90, 0.64], if state.conservatory_solved { 2.8 } else { 0.22 }),
            (Vec3::new(-2.0, 6.8, -2.8), 15.0, [0.36, 0.72, 1.0], if state.observatory_solved { 2.8 } else { 0.22 }),
            (Vec3::new(2.0, 6.8, -2.8), 15.0, [0.76, 0.48, 1.0], if state.chrono_solved { 2.8 } else { 0.22 }),
            // Handheld Brass Storm Lantern (F) or Grand Clockwork Yule Tree solstice glow
            dynamic_slot,
            // Overhead Causeway Arches
            (Vec3::new(-17.25, 8.9, 3.0), 14.0, [1.0, 0.72, 0.36], 1.25),
            (Vec3::new(17.25, 8.9, 3.0), 14.0, [1.0, 0.72, 0.36], 1.25),
            // Boiler Foundry roaring deep orange furnace + manifold spill
            (Vec3::new(-33.5, 5.6, 4.0), 16.0, [1.0, 0.42, 0.08], (if state.foundry_solved { 3.4 } else { 2.8 }) * hearth_flicker),
            (Vec3::new(-29.2, 6.4, 4.0), 14.0, [1.0, 0.56, 0.22], 1.15 * (0.96 + 0.04 * hearth_flicker)),
            // Harbor Lighthouse rotating Fresnel beacon (custom tint + flares on Harbor Whistle!)
            (Vec3::new(14.2, 13.6, 27.5), 42.0, LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].1, 5.2 + whistle_flare * 2.8),
            // Conservatory dome + interior glow
            (Vec3::new(32.0, 11.2, 4.0), 20.0, [0.25, 0.92, 0.68], if state.conservatory_solved { 2.6 } else { 1.1 }),
            (Vec3::new(28.5, 6.5, 4.0), 12.0, [0.55, 0.96, 0.78], 0.8),
            // Observatory + Lookout Gazebo
            (Vec3::new(-22.0, 11.0, -22.0), 20.0, [0.36, 0.72, 1.0], if state.observatory_solved { 2.8 } else { 1.1 }),
            (Vec3::new(20.0, 8.2, -20.0), 14.0, [1.0, 0.76, 0.42], 1.05 * lamp_flicker),
            // Master Ignition Pedestal + Gate Towers + Sanctum Linking Engine (flashes vivid electric cyan during Tesla arcs!)
            (Vec3::new(0.0, 7.6, -10.9), 18.5, [1.0 - arc_f * 0.66, 0.82 + arc_f * 0.08, 0.52 + arc_f * 0.48], 1.45 + arc_f * 3.25),
            (Vec3::new(0.0, 7.8, -42.0), 26.0, [1.0, 0.84, 0.46], if state.awakened { 4.2 } else { 2.2 }),
            (Vec3::new(0.0, 8.0, -23.0), 16.0, [1.0, 0.76, 0.42], if state.bridge_lowered { 1.6 } else { 0.4 }),
        ];
        for (i, (pos, range, col, inten)) in lights.iter().enumerate() {
            pl_pos[i] = [pos.x, pos.y, pos.z, *range];
            pl_col[i] = [col[0], col[1], col[2], *inten];
        }

        let aurora_boost = if state.yule_solved || state.weather == WeatherMode::AuroraSurge {
            1.0
        } else {
            state.conduits_lit_count() as f32 * 0.22
        };
        let yule_aurora_mode = if state.yule_solved {
            1.0 + state.yule_pattern as f32
        } else if state.weather == WeatherMode::AuroraSurge {
            1.0
        } else {
            0.0
        };
        let atm = crate::realm::BiomeAtmosphere::clockwork_winter(dawn);
        let frame = FrameUniform {
            view_proj: view_proj.to_cols_array_2d(),
            light_view_proj: light_view_proj.to_cols_array_2d(),
            camera_pos: [cam_pos.x, cam_pos.y, cam_pos.z, 1.0],
            sun_dir: [sun_dir.x, sun_dir.y, sun_dir.z, state.weather.snow_intensity()],
            sun_color: [1.0, 0.84, 0.64, 2.5 + dawn * 1.0],
            sky_color: [0.40, 0.58, 0.90, yule_aurora_mode],
            ground_color: [0.23, 0.26, 0.34, state.weather.wave_chop()],
            fog_color: [0.14 + dawn * 0.28, 0.18 + dawn * 0.22, 0.27 + dawn * 0.14, aurora_boost],
            params: [t, dawn, state.weather.fog_density(), 1.06],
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
        let is_hov = |a: InteractAction| hovered == Some(a);
        let hl = |d: DrawCmd, a: InteractAction| -> DrawCmd {
            if is_hov(a) { d.emissive(1.0, 0.88, 0.52, 0.95) } else { d }
        };

        let tr = |x: f32, y: f32, z: f32, sx: f32, sy: f32, sz: f32| {
            Mat4::from_scale_rotation_translation(Vec3::new(sx, sy, sz), Quat::IDENTITY, Vec3::new(x, y, z))
        };
        let trr = |x: f32, y: f32, z: f32, rot: Quat, sx: f32, sy: f32, sz: f32| {
            Mat4::from_scale_rotation_translation(Vec3::new(sx, sy, sz), rot, Vec3::new(x, y, z))
        };
        // Helper: Victorian brass-caged Aether Prism Lantern (replaces bare low-poly diamonds)
        let push_prism = |draws: &mut Vec<DrawCmd>, pos: Vec3, scale: f32, col: [f32; 3], e_int: f32, spin: f32, act: Option<InteractAction>| {
            let rot = Quat::from_rotation_y(spin);
            let mut crystal = DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(pos.x, pos.y, pos.z, rot, scale, scale, scale))
                .color(col[0], col[1], col[2], 1.0)
                .emissive(col[0], col[1], col[2], e_int);
            if let Some(a) = act {
                crystal = hl(crystal, a);
            }
            draws.push(crystal);
            let cage_r = scale * 0.62;
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(pos.x, pos.y, pos.z, rot * Quat::from_rotation_x(FRAC_PI_2), cage_r, cage_r * 0.48, cage_r)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(pos.x, pos.y, pos.z, rot * Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2), cage_r, cage_r * 0.48, cage_r)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(pos.x, pos.y + cage_r, pos.z, scale * 0.14, scale * 0.14, scale * 0.14)).pbr(0.88, 0.20));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(pos.x, pos.y - cage_r, pos.z, scale * 0.14, scale * 0.14, scale * 0.14)).pbr(0.88, 0.20));
        };
        // Helpers: Cohesive sea-breeze volumetric soft-particle steam (puffs + stretched jets)
        let wind = Vec3::new(0.88, 0.0, 0.36);
        let steam_env = |p: f32| -> f32 {
            let fi = (p / 0.14).clamp(0.0, 1.0);
            let fo = 1.0 - ((p - 0.45) / 0.55).clamp(0.0, 1.0);
            fi * fi * (3.0 - 2.0 * fi) * fo * fo * (3.0 - 2.0 * fo)
        };
        let push_steam_puff = |draws: &mut Vec<DrawCmd>,
                               pos: Vec3,
                               size: f32,
                               tint: [f32; 3],
                               alpha: f32,
                               spin: f32,
                               age: f32,
                               seed: f32,
                               density: f32| {
            draws.push(
                DrawCmd::steam(pos, size, size, spin, Vec3::ZERO, 0.0, age, seed, density)
                    .color(tint[0], tint[1], tint[2], alpha),
            );
        };
        let push_steam_jet = |draws: &mut Vec<DrawCmd>,
                              pos: Vec3,
                              width: f32,
                              height: f32,
                              jet_dir: Vec3,
                              stretch: f32,
                              tint: [f32; 3],
                              alpha: f32,
                              spin: f32,
                              age: f32,
                              seed: f32,
                              density: f32| {
            draws.push(
                DrawCmd::steam(pos, width, height, spin, jet_dir, stretch, age, seed, density)
                    .color(tint[0], tint[1], tint[2], alpha),
            );
        };

        // 1. Displaced island terrain with slope-based rock cliff & wet shoreline shading
        draws.push(DrawCmd::opaque(MeshId::Terrain, TexId::Turf, Mat4::IDENTITY).pbr(0.0, 0.94).terrain());

        // 2. Paved plateau decks with world-space TRIPLANAR mapping (zero UV stretching on round walls!)
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Cobble, tr(0.0, 3.82, 0.0, 27.4, 0.5, 27.4)).uv_scale(0.32).pbr(0.0, 0.86).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Cobble, tr(-32.0, 3.82, 4.0, 22.4, 0.5, 22.4)).uv_scale(0.32).pbr(0.0, 0.86).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Cobble, tr(32.0, 3.82, 4.0, 22.4, 0.5, 22.4)).uv_scale(0.32).pbr(0.0, 0.86).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(-22.0, 6.26, -22.0, 20.4, 0.6, 20.4)).uv_scale(0.28).pbr(0.05, 0.82).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(20.0, 5.26, -20.0, 18.0, 0.6, 18.0)).uv_scale(0.28).pbr(0.05, 0.82).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Cobble, tr(0.0, 3.78, -42.0, 21.6, 0.6, 21.6)).uv_scale(0.32).pbr(0.0, 0.86).triplanar());

        // Causeways & Overhead Riveted Copper Pipe Arches
        let mut push_causeway = |cx: f32, y: f32, cz: f32, len: f32, w: f32| {
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(cx, y - 0.32, cz, len, 0.8, w)).uv_scale(2.0).pbr(0.0, 0.85));
            for sz in [-1.0_f32, 1.0] {
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(cx, y + 0.25, cz + sz * (w * 0.5 - 0.14), len, 0.45, 0.26)).pbr(0.84, 0.26));
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(cx, y + 0.9, cz + sz * (w * 0.5 - 0.14), 0.12, 0.12, 0.12)));
                // Overhead pipe arch pillars + top beam at midpoint
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(cx, y + 2.75, cz + sz * (w * 0.5 - 0.2), 0.36, 5.5, 0.36)).pbr(0.62, 0.38));
            }
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(cx, y + 5.5, cz, 0.52, 0.44, w + 0.2)).pbr(0.85, 0.25));
            // Brass pressure dome & twin diagonal steam relief jets atop each causeway overhead pipe arch
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(cx, y + 5.82, cz, 0.52, 0.52, 0.52)).pbr(0.86, 0.22));
            for side in [-1.0_f32, 1.0_f32] {
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(cx + side * 0.28, y + 6.08, cz, Quat::from_rotation_z(-side * 0.58), 0.14, 0.62, 0.14)).pbr(0.86, 0.22));
                let nozzle_dir = Vec3::new(side * 0.72, 0.69, 0.0).normalize();
                for k in 0..14 {
                    let jp = ((t * 0.68 + (cx * 0.03).abs() + if side > 0.0 { 0.19 } else { 0.0 } + k as f32 / 14.0) % 1.0).clamp(0.0, 1.0);
                    let jet_dir = nozzle_dir.lerp((Vec3::Y + wind * 0.65).normalize(), jp * 0.78).normalize();
                    let j_pos = Vec3::new(cx + side * (0.42 + jp * 2.05), y + 6.26 + jp.powf(0.88) * 3.3, cz)
                        + wind * (jp * jp * 2.4)
                        + Vec3::new(0.0, 0.0, (t * 1.1 + k as f32 * 1.7 + side).sin() * 0.28 * jp);
                    let w_sz = 0.62 + jp * 2.15;
                    let h_sz = 1.08 + jp * 2.35;
                    let stretch = (1.0 - jp) * 0.82;
                    let alpha = steam_env(jp) * 0.40;
                    let seed = (k as f32 * 1.37 + cx * 0.11 + side * 2.1).abs();
                    push_steam_jet(&mut draws, j_pos, w_sz, h_sz, jet_dir, stretch, [0.96, 0.94, 0.91], alpha, jp * 2.1 * side + seed * 0.4, jp, seed, 1.15);
                }
            }
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(cx, y + 4.95, cz, 0.32, 0.36, 0.32)).color(1.0, 0.84, 0.46, 1.0).emissive(1.0, 0.66, 0.22, 1.9).unlit());
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(cx, y + 4.95, cz, Quat::from_rotation_y((cam_pos.x - cx).atan2(cam_pos.z - cz)), 2.2, 2.2, 1.0)).color(1.0, 0.72, 0.28, 0.32).emissive(1.0, 0.68, 0.24, 0.65).unlit().translucent());
        };
        push_causeway(-17.25, 4.05, 3.0, 13.8, 6.8);
        push_causeway(17.25, 4.05, 3.0, 13.8, 6.8);

        let mut push_ramp = |p1: Vec3, p2: Vec3, width: f32| {
            let d = p2 - p1;
            let horiz = d.x.hypot(d.z);
            let len = d.length() + 0.6;
            let yaw = d.x.atan2(d.z);
            let pitch = -d.y.atan2(horiz);
            let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
            let mid = (p1 + p2) * 0.5 - Vec3::new(0.0, 0.16, 0.0);
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, trr(mid.x, mid.y, mid.z, rot, width, 0.45, len)).uv_scale(2.0));
        };
        push_ramp(Vec3::new(0.0, 1.6, 22.0), Vec3::new(0.0, 4.05, 11.8), 6.6);
        push_ramp(Vec3::new(-8.5, 4.05, -8.5), Vec3::new(-16.5, 6.55, -16.5), 5.8);
        push_ramp(Vec3::new(8.5, 4.05, -8.5), Vec3::new(15.2, 5.55, -15.2), 5.4);

        // 3. Arrival Pier, Welcome Arch, Steam Skiff
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(0.0, 1.44, 30.0, 7.6, 0.36, 16.5)).uv_scale(2.0));
        for z in [23.0, 27.6, 32.2, 36.8] {
            for sx in [-3.4, 3.4] {
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Wood, tr(sx, 0.1, z, 0.46, 3.8, 0.46)));
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(sx, 1.98, z, 0.36, 0.72, 0.36)).pbr(0.7, 0.45));
            }
        }
        // Arrival Pier brass balustrades linking bollards (East side opens z=26.0..29.0 for Lighthouse Trestle!)
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(-3.4, 2.22, 29.9, 0.10, 0.08, 13.8)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(-3.4, 1.90, 29.9, 0.07, 0.06, 13.8)).pbr(0.76, 0.38));
        for &(z0, z1) in &[(23.0_f32, 26.0_f32), (29.0, 36.8)] {
            let zmid = (z0 + z1) * 0.5;
            let zlen = z1 - z0;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(3.4, 2.22, zmid, 0.10, 0.08, zlen)).pbr(0.84, 0.26));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(3.4, 1.90, zmid, 0.07, 0.06, zlen)).pbr(0.76, 0.38));
        }
        for z in [26.0_f32, 29.0] {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(3.4, 1.98, z, 0.36, 0.72, 0.36)).pbr(0.7, 0.45));
        }
        // East Lighthouse Trestle Footbridge (Pier x=3.2 y=1.6 -> Terrace x=9.8 y=2.6)
        let tr_dx = 6.8_f32;
        let tr_dy = 1.0_f32;
        let tr_len = tr_dx.hypot(tr_dy);
        let tr_pitch = tr_dy.atan2(tr_dx);
        let tr_m = Mat4::from_rotation_translation(Quat::from_rotation_z(tr_pitch), Vec3::new(6.6, 1.96, 27.5));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr_m * tr(0.0, 0.0, 0.0, tr_len + 0.35, 0.28, 3.3)).uv_scale(2.2));
        for px in [5.0_f32, 7.6] {
            for pz in [26.2_f32, 28.8] {
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Wood, tr(px, 0.2, pz, 0.34, 4.2, 0.34)));
            }
        }
        for sz in [-1.55_f32, 1.55] {
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr_m * tr(0.0, 0.86, sz, tr_len + 0.25, 0.08, 0.09)).pbr(0.84, 0.26));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr_m * tr(0.0, 0.50, sz, tr_len + 0.25, 0.06, 0.06)).pbr(0.76, 0.36));
        }
        // Two gently swaying warm dock lanterns along the Lighthouse Trestle
        for (li, lx) in [5.4_f32, 8.2_f32].iter().enumerate() {
            let ly = 1.6 + ((lx - 3.2) / 6.6).clamp(0.0, 1.0) * 1.0;
            let lz = 25.95;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(*lx, ly + 1.15, lz, 0.09, 2.35, 0.09)).pbr(0.76, 0.34).no_shadow());
            let sway = (t * 1.6 + li as f32 * 2.1).sin() * 0.14;
            let lm = Mat4::from_translation(Vec3::new(*lx, ly + 2.25, lz + 0.22)) * Mat4::from_rotation_x(sway);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, lm * tr(0.0, -0.18, 0.0, 0.04, 0.36, 0.04)).pbr(0.86, 0.22).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::White, lm * tr(0.0, -0.44, 0.0, 0.18, 0.24, 0.18)).color(1.0, 0.84, 0.44, 1.0).emissive(1.0, 0.72, 0.24, 2.1).unlit().no_shadow());
        }
        // Dockside Steaming Cargo Crane / Hoist on west pier bollard footprint (-3.4, 27.6)
        let cr_x = -3.4_f32;
        let cr_z = 27.6_f32;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(cr_x, 3.72, cr_z, 0.34, 4.2, 0.34)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(cr_x, 2.45, cr_z, 0.22, 0.35, 0.22)).pbr(0.84, 0.24));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(cr_x, 5.75, cr_z, 0.22, 0.35, 0.22)).pbr(0.84, 0.24));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(cr_x - 1.38, 6.28, cr_z, Quat::from_rotation_z(-0.34), 3.1, 0.22, 0.24)).pbr(0.06, 0.78));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(cr_x - 1.05, 5.45, cr_z, Quat::from_rotation_z(0.58), 2.4, 0.09, 0.12)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(cr_x - 2.75, 6.72, cr_z, Quat::from_rotation_z(t * 0.4), 0.56, 0.56, 0.32)).pbr(0.86, 0.22));
        let hoist_bob = (t * 1.1).sin() * 0.12;
        let hoist_sway = (t * 0.85).sin() * 0.045;
        let crate_y = 3.15 + hoist_bob;
        let cable_h = (6.65 - (crate_y + 0.38)).max(0.5);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(cr_x - 2.75, crate_y + 0.38 + cable_h * 0.5, cr_z, 0.04, cable_h, 0.04)).pbr(0.76, 0.36));
        let h_rot = Quat::from_rotation_y(0.32 + hoist_sway);
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(cr_x - 2.75, crate_y, cr_z, h_rot, 0.78, 0.72, 0.78)).uv_scale(1.4).pbr(0.05, 0.80));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(cr_x - 2.75, crate_y + 0.30, cr_z, h_rot, 0.82, 0.06, 0.82)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(cr_x - 2.75, crate_y - 0.30, cr_z, h_rot, 0.82, 0.06, 0.82)).pbr(0.84, 0.26));
        // Arrival Pier Dockside Steam Donkey Winch chugging behind crane mast (-3.15, 1.62, 26.2)
        let dw_x = -3.15_f32;
        let dw_z = 26.2_f32;
        let dw_p = (t * 5.2).sin();
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(dw_x, 2.38, dw_z, 0.82, 1.52, 0.82)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(dw_x, 3.08, dw_z, 0.42, 0.32, 0.42)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, tr(dw_x + 0.40, 2.02, dw_z, 0.08, 0.28, 0.36)).color(1.0, 0.46, 0.12, 1.0).emissive(1.0, 0.42, 0.08, 2.2).unlit());
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(dw_x - 0.12, 3.45 + dw_p * 0.18, dw_z + 0.30, 0.14, 0.72, 0.14)).pbr(0.88, 0.20));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(dw_x + 0.48, 2.25, dw_z + 0.32, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(t * 2.8), 0.42, 0.42, 0.26)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(dw_x, 3.68, dw_z - 0.12, 0.22, 1.25, 0.22)).pbr(0.84, 0.26));
        let dw_pulse = 1.0 + 0.18 * (t * 5.2).sin();
        for k in 0..12 {
            let p = ((t * 0.62 + k as f32 / 12.0) % 1.0).clamp(0.0, 1.0);
            let pos = Vec3::new(dw_x, 4.30 + p.powf(0.86) * 3.2, dw_z - 0.12)
                + wind * (p * p * 2.4)
                + Vec3::new((t * 1.2 + k as f32 * 1.1).sin() * 0.22 * p, 0.0, (t * 0.9 + k as f32 * 1.5).cos() * 0.22 * p);
            let sz = (0.58 + p * 1.95) * (1.0 + (1.0 - p) * (dw_pulse - 1.0));
            let alpha = steam_env(p) * 0.46;
            let seed = 11.4 + k as f32 * 1.93;
            push_steam_puff(&mut draws, pos, sz, [0.96, 0.94, 0.90], alpha, p * 2.4 + k as f32 * 0.8, p, seed, 1.22);
        }
        // Interactive Three-Chime Brass Harbor Steam Whistle mounted on Donkey Winch
        let wh_x = -2.72_f32;
        let wh_z = 26.2_f32;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(wh_x - 0.22, 2.72, wh_z, 0.46, 0.10, 0.12)).pbr(0.86, 0.22).no_shadow());
        for (pi, (ox, ph)) in [(-0.08_f32, 0.88_f32), (0.04, 1.12), (0.14, 0.72)].iter().enumerate() {
            let vib = if state.whistle_timer > 2.4 { (t * 36.0 + pi as f32).sin() * 0.015 } else { 0.0 };
            draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(wh_x + ox + vib, 2.78 + ph * 0.5, wh_z, 0.085, *ph, 0.085)).pbr(0.88, 0.18).no_shadow(), InteractAction::SoundHarborWhistle));
        }
        let pull_drop = if state.whistle_timer > 3.6 { 0.18 } else { 0.0 };
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(wh_x + 0.04, 2.46 - pull_drop * 0.5, wh_z + 0.10, 0.025, 0.50 + pull_drop, 0.025)).pbr(0.76, 0.34).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(wh_x + 0.04, 2.16 - pull_drop, wh_z + 0.10, Quat::from_rotation_x(FRAC_PI_2), 0.11, 0.18, 0.11)).pbr(0.88, 0.20).no_shadow(), InteractAction::SoundHarborWhistle));
        if state.whistle_timer > 2.4 {
            let w_env = ((state.whistle_timer - 2.4) / 0.45).clamp(0.0, 1.0);
            for k in 0..10 {
                let jp = ((t * 1.6 + k as f32 / 10.0) % 1.0).clamp(0.0, 1.0);
                let pos = Vec3::new(wh_x + 0.04, 3.88 + jp.powf(0.85) * 4.6, wh_z)
                    + wind * (jp * jp * 2.2)
                    + Vec3::new((t * 3.0 + k as f32).sin() * 0.18 * jp, 0.0, (t * 2.6 + k as f32 * 1.4).cos() * 0.18 * jp);
                let w_sz = 0.44 + jp * 1.55;
                let h_sz = 1.15 + jp * 1.85;
                let alpha = steam_env(jp) * 0.72 * w_env;
                push_steam_jet(&mut draws, pos, w_sz, h_sz, (Vec3::Y + wind * jp * 0.4).normalize(), (1.0 - jp) * 0.88, [0.98, 0.96, 0.92], alpha, jp * 2.8 + k as f32, jp, 173.0 + k as f32 * 1.9, 1.32);
            }
        }
        // Arrival Pier cargo crates & iron-hooped barrel clusters (kept off central walkway)
        for &(cx, cz, s, ry) in &[
            (-2.65_f32, 36.1_f32, 0.78_f32, 0.24_f32),
            (-2.45, 35.25, 0.58, -0.35),
            (-2.68, 36.05, 0.52, 0.55), // stacked crate
            (2.65, 35.9, 0.72, -0.18),
        ] {
            let cy = if cz > 36.0 && cx < 0.0 && s < 0.6 { 1.62 + 0.78 + s * 0.5 } else { 1.62 + s * 0.5 };
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(cx, cy, cz, Quat::from_rotation_y(ry), s, s, s)).uv_scale(1.4).pbr(0.05, 0.80));
            // Brass corner reinforcement bands
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(cx, cy + s * 0.42, cz, Quat::from_rotation_y(ry), s * 1.04, 0.06, s * 1.04)).pbr(0.82, 0.28));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(cx, cy - s * 0.42, cz, Quat::from_rotation_y(ry), s * 1.04, 0.06, s * 1.04)).pbr(0.82, 0.28));
        }
        for &(bx, bz, bh) in &[
            (2.68_f32, 36.85_f32, 0.96_f32),
            (2.12, 36.55, 0.88),
            (-2.68, 33.4, 0.94),
        ] {
            let by = 1.62 + bh * 0.5;
            draws.push(DrawCmd::opaque(MeshId::Barrel, TexId::Wood, tr(bx, by, bz, 0.95, bh, 0.95)).pbr(0.04, 0.78));
            for hy in [-0.30_f32, 0.30] {
                draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Iron, tr(bx, by + hy * bh, bz, 0.365, 0.30, 0.365)).pbr(0.76, 0.36));
            }
        }
        // Rotating Victorian Harbor Lighthouse east of the Arrival Pier
        let lh_x = 14.2_f32;
        let lh_z = 27.5_f32;
        let lh_rot = t * 0.65;
        // Rocky basalt outcrop supporting the lighthouse
        for &(ox, oz, sx, sy, sz, ry) in &[
            (0.0_f32, 0.0_f32, 6.8_f32, 4.4_f32, 6.4_f32, 0.3_f32),
            (-2.8, 1.8, 4.2, 2.8, 3.8, 1.4),
            (2.9, -1.5, 4.6, 3.1, 4.0, 2.2),
            (1.4, 2.8, 3.8, 2.4, 3.4, 0.9),
        ] {
            draws.push(DrawCmd::opaque(MeshId::Boulder, TexId::CliffRock, trr(lh_x + ox, sy * 0.12 - 0.3, lh_z + oz, Quat::from_rotation_y(ry), sx, sy, sz)).uv_scale(0.30).pbr(0.02, 0.88).triplanar());
        }
        // Stepped stone foundation & tapered triplanar ashlar masonry tower
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(lh_x, 2.1, lh_z, 5.2, 2.8, 5.2)).uv_scale(0.36).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(lh_x, 5.5, lh_z, 4.1, 4.4, 4.1)).uv_scale(0.34).triplanar());
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(lh_x, 7.6, lh_z, 2.08, 0.72, 2.08)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(lh_x, 9.8, lh_z, 3.3, 4.5, 3.3)).uv_scale(0.34).triplanar());
        // Brass gallery collar + railing posts + lantern room iron ribs
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Brass, tr(lh_x, 12.15, lh_z, 4.3, 0.42, 4.3)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Iron, tr(lh_x, 12.95, lh_z, 2.12, 0.42, 2.12)).pbr(0.76, 0.34));
        for k in 0..8 {
            let ra = (k as f32 / 8.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(lh_x + ra.cos() * 2.05, 12.6, lh_z + ra.sin() * 2.05, 0.08, 0.85, 0.08)).pbr(0.76, 0.34));
        }
        for k in 0..6 {
            let ra = (k as f32 / 6.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(lh_x + ra.cos() * 1.15, 13.45, lh_z + ra.sin() * 1.15, 0.11, 2.3, 0.11)).pbr(0.76, 0.32));
        }
        // Copper conical roof cap & brass lightning finial
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, tr(lh_x, 15.25, lh_z, 3.4, 2.0, 3.4)).pbr(0.55, 0.42));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(lh_x, 16.55, lh_z, 0.14, 1.3, 0.14)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(lh_x, 17.25, lh_z, 0.28, 0.28, 0.28)).pbr(0.88, 0.20));
        // Glowing tinted Fresnel lens + spinning optic cage + halo + sweeping volumetric beam
        let lh_col = LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].1;
        // Walkable paved Harbor Lighthouse Terrace stone deck + perimeter railings + archway plaque
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(lh_x, 2.42, lh_z, 9.4, 0.42, 9.4)).uv_scale(0.36).triplanar());
        let lh_segs = 10;
        for i in 0..lh_segs {
            let a1 = (i as f32 / lh_segs as f32) * TAU;
            let a2 = ((i + 1) as f32 / lh_segs as f32) * TAU;
            let px = lh_x + a1.cos() * 4.65;
            let pz = lh_z + a1.sin() * 4.65;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(px, 3.05, pz, 0.14, 0.90, 0.14)).pbr(0.76, 0.34).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::Brass, tr(px, 3.55, pz, 0.16, 0.16, 0.16)).pbr(0.86, 0.22).no_shadow());
            let mid_a = (a1 + a2) * 0.5;
            if mid_a.cos() >= -0.78 && i != 1 {
                let p2x = lh_x + a2.cos() * 4.65;
                let p2z = lh_z + a2.sin() * 4.65;
                let span = (p2x - px).hypot(p2z - pz) + 0.04;
                let yaw = -(p2z - pz).atan2(p2x - px);
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr((px + p2x) * 0.5, 3.42, (pz + p2z) * 0.5, Quat::from_rotation_y(yaw), span, 0.08, 0.09)).pbr(0.86, 0.22).no_shadow());
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr((px + p2x) * 0.5, 3.04, (pz + p2z) * 0.5, Quat::from_rotation_y(yaw), span, 0.06, 0.06)).pbr(0.76, 0.36).no_shadow());
            }
        }
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(lh_x - 2.38, 4.95, lh_z, 0.14, 0.88, 2.75)).pbr(0.72, 0.38).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignLighthouse, trr(lh_x - 2.48, 4.95, lh_z, Quat::from_rotation_y(-FRAC_PI_2), 2.65, 0.78, 1.0)).unlit());
        // Fresnel Lens Prism Console (west side of terrace)
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(11.4, 3.10, 26.2, 0.78, 1.0, 0.78)).uv_scale(0.6).triplanar().no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(11.4, 3.62, 26.2, 0.38, 0.28, 0.38)).pbr(0.86, 0.22).no_shadow());
        push_prism(&mut draws, Vec3::new(11.4, 4.18 + (t * 1.9).sin() * 0.05, 26.2), 0.62, lh_col, 2.2, t * 1.3 + state.lighthouse_tint as f32, Some(InteractAction::CycleLighthouseTint));
        // Bronze Harbor Fog-Bell on cast-iron gallows (swings when rung!)
        let bell_x = 16.8_f32;
        let bell_z = 29.2_f32;
        for sx in [-0.46_f32, 0.46] {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(bell_x + sx, 3.65, bell_z, 0.10, 2.25, 0.10)).pbr(0.76, 0.34).no_shadow());
        }
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(bell_x, 4.72, bell_z, 1.15, 0.12, 0.16)).pbr(0.76, 0.34).no_shadow());
        let bell_env = (state.bell_swing_timer / 3.2).clamp(0.0, 1.0);
        let bell_ang = bell_env * (t * 8.2).sin() * 0.56;
        let bell_m = Mat4::from_translation(Vec3::new(bell_x, 4.66, bell_z)) * Mat4::from_rotation_x(bell_ang);
        draws.push(hl(DrawCmd::opaque(MeshId::Cone, TexId::Brass, bell_m * tr(0.0, -0.45, 0.0, 0.68, 0.66, 0.68)).pbr(0.88, 0.22).no_shadow(), InteractAction::RingLighthouseBell));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, bell_m * tr(0.0, -0.74, 0.0, 0.34, 0.26, 0.34)).pbr(0.88, 0.20).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::Iron, bell_m * tr(0.0, -0.82, 0.0, 0.16, 0.16, 0.16)).pbr(0.78, 0.32).no_shadow());
        // Keeper's Log Page VII Lectern on south terrace
        let l7_y = 2.6_f32;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(12.6, l7_y + 0.52, 30.2, 0.38, 1.05, 0.38)).pbr(0.8, 0.3).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(12.6, l7_y + 1.12, 30.2, Quat::from_rotation_y(-2.4) * Quat::from_rotation_x(0.42), 0.68, 0.06, 0.52)).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::White, trr(12.6, l7_y + 1.17, 30.2, Quat::from_rotation_y(-2.4) * Quat::from_rotation_x(0.42), 0.5, 0.02, 0.38)).color(0.96, 0.90, 0.74, 1.0).emissive(1.0, 0.78, 0.4, 0.42), InteractAction::CollectPage(6)));
        if !state.collected_pages[6] {
            draws.push(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(12.6, l7_y + 1.56 + (t * 2.6).sin() * 0.1, 30.2, Quat::from_rotation_y(t * 1.8), 0.18, 0.18, 0.18)).color(1.0, 0.88, 0.54, 1.0).emissive(1.0, 0.85, 0.45, 1.6).unlit());
        }

        // Spinning 3D Brass Fresnel optic cage around lantern core
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(lh_x, 13.55, lh_z, Quat::from_rotation_y(lh_rot) * Quat::from_rotation_x(FRAC_PI_2), 0.88, 0.35, 0.88)).pbr(0.88, 0.18).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(lh_x, 13.55, lh_z, 1.24, 1.42, 1.24)).color(lh_col[0] * 0.85 + 0.15, lh_col[1] * 0.85 + 0.15, lh_col[2] * 0.85 + 0.15, 1.0).emissive(lh_col[0], lh_col[1], lh_col[2], 3.8 + whistle_flare * 1.6).unlit());
        let lh_fc = (cam_pos.x - lh_x).atan2(cam_pos.z - lh_z);
        let halo_sz = 9.2 + whistle_flare * 3.2;
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(lh_x, 13.55, lh_z, Quat::from_rotation_y(lh_fc), halo_sz, halo_sz, 1.0)).color(lh_col[0], lh_col[1], lh_col[2], 0.62 + whistle_flare * 0.22).emissive(lh_col[0], lh_col[1], lh_col[2], 1.85 + whistle_flare * 1.0).unlit().translucent());
        for dir_sign in [1.0_f32, -1.0_f32] {
            let yaw = lh_rot + if dir_sign < 0.0 { PI } else { 0.0 };
            let beam_rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-FRAC_PI_2 - 0.14);
            let beam_dir = beam_rot * Vec3::new(0.0, -1.0, 0.0);
            // Outer wide saturated colored beam
            let outer_len = 44.0_f32;
            let outer_pos = Vec3::new(lh_x, 13.55, lh_z) + beam_dir * (outer_len * 0.5);
            draws.push(
                DrawCmd::opaque(MeshId::OpenCone, TexId::White, trr(outer_pos.x, outer_pos.y, outer_pos.z, beam_rot, 13.6, outer_len, 13.6))
                    .color(lh_col[0], lh_col[1], lh_col[2], 0.42 + whistle_flare * 0.16)
                    .emissive(lh_col[0], lh_col[1], lh_col[2], 2.25 + whistle_flare * 1.1)
                    .volumetric(),
            );
            // Inner vivid core beam
            let core_len = 36.0_f32;
            let core_pos = Vec3::new(lh_x, 13.55, lh_z) + beam_dir * (core_len * 0.5);
            draws.push(
                DrawCmd::opaque(MeshId::OpenCone, TexId::White, trr(core_pos.x, core_pos.y, core_pos.z, beam_rot, 5.4, core_len, 5.4))
                    .color(lh_col[0], lh_col[1], lh_col[2], 0.34 + whistle_flare * 0.14)
                    .emissive(lh_col[0], lh_col[1], lh_col[2], 2.75 + whistle_flare * 1.1)
                    .volumetric(),
            );
        }
        // Bobbing / cruising Steam Skiff (rides closed scenic harbor loop when aboard!)
        let (skiff_pos, skiff_yaw) = match state.ride {
            RideState::SkiffCruise { progress } => skiff_cruise_pose(progress, t),
            _ => {
                let bob_y = 0.46 + (t * 1.35).sin() * 0.24 + (t * 1.55 + 1.1).cos() * 0.12;
                (Vec3::new(-6.4, bob_y, 31.5), 0.22)
            }
        };
        let skiff_rot = Quat::from_rotation_y(skiff_yaw)
            * Quat::from_rotation_x((t * 1.35 + 0.6).cos() * 0.065)
            * Quat::from_rotation_z((t * 1.55).sin() * 0.085);
        let skiff_m = Mat4::from_rotation_translation(skiff_rot, skiff_pos);
        // Arrival Pier Steam Skiff Mooring Bell
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(-2.85, 2.0, 31.5, 0.12, 0.85, 0.12)).pbr(0.76, 0.34).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Cone, TexId::Brass, tr(-2.85, 2.52, 31.5, 0.38, 0.36, 0.38)).pbr(0.88, 0.18).no_shadow(), InteractAction::BoardSteamSkiff));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, skiff_m * tr(0.0, 0.0, 0.0, 2.1, 0.85, 5.2)).pbr(0.05, 0.72));
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, skiff_m * trr(0.0, 0.05, -3.25, Quat::from_rotation_x(-FRAC_PI_2), 1.9, 1.6, 0.8)).pbr(0.85, 0.24));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, skiff_m * tr(0.0, 1.3, 0.5, 0.48, 2.2, 0.48)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, skiff_m * tr(0.0, 2.38, 0.5, 0.56, 0.14, 0.56)).pbr(0.88, 0.20));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Copper, skiff_m * tr(0.0, 0.75, 1.1, 1.4, 0.9, 1.8)).pbr(0.60, 0.40));
        for px in [-0.73_f32, 0.73] {
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, skiff_m * tr(px, 0.82, 0.9, 0.18, 0.18, 0.18)).color(1.0, 0.84, 0.44, 1.0).emissive(1.0, 0.68, 0.22, 1.9).unlit());
        }
        // Spinning port-side brass paddlewheel, splash-guard housing & stern rudder tiller
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, skiff_m * trr(-1.18, 0.12, 0.4, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(-t * 2.6), 0.72, 0.72, 0.45)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Brass, skiff_m * trr(-1.18, 0.16, 0.4, Quat::from_rotation_y(FRAC_PI_2), 0.80, 0.80, 0.80)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, skiff_m * trr(0.0, 0.58, 2.48, Quat::from_rotation_x(-0.22), 0.12, 0.12, 0.75)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, skiff_m * trr(0.0, -0.05, 2.75, Quat::from_rotation_z(t * 2.2), 0.55, 0.55, 0.5)).pbr(0.86, 0.22));
        // Proper brass-framed bow lantern housing on an iron stanchion (replaces floating bow orb)
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, skiff_m * tr(0.0, 0.92, -1.65, 0.10, 1.05, 0.10)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, skiff_m * tr(0.0, 1.42, -1.65, 0.30, 0.08, 0.30)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, skiff_m * tr(0.0, 1.62, -1.65, 0.22, 0.26, 0.22)).color(1.0, 0.86, 0.48, 1.0).emissive(1.0, 0.72, 0.26, 2.2).unlit());
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, skiff_m * tr(0.0, 1.84, -1.65, 0.42, 0.20, 0.42)).pbr(0.86, 0.22));
        // Live rocking funnel rim coordinate for cohesive Steam Skiff stack plume
        let skiff_funnel = skiff_m.transform_point3(Vec3::new(0.0, 2.48, 0.5));
        for k in 0..20 {
            let p = ((t * 0.26 + k as f32 / 20.0) % 1.0).clamp(0.0, 1.0);
            let sz = 0.72 + p * 2.68;
            let pos = skiff_funnel
                + Vec3::new(0.0, p.powf(0.84) * 5.8, 0.0)
                + wind * (p * p * 4.0)
                + Vec3::new((t * 0.9 + k as f32 * 1.2).sin() * 0.34 * p, 0.0, (t * 0.75 + k as f32 * 1.7).cos() * 0.34 * p);
            let alpha = steam_env(p) * 0.48;
            let tint = [0.97 - p * 0.05, 0.93 + p * 0.01, 0.88 + p * 0.06];
            push_steam_puff(&mut draws, pos, sz, tint, alpha, p * 2.6 + k as f32 * 0.7, p, 4.2 + k as f32 * 1.7, 1.32);
        }

        // Arrival Pier Mechanical Semaphore Telegraph & Weather Post (east railing, path wide open)
        let sm_x = 2.95_f32;
        let sm_z = 24.4_f32;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(sm_x, 1.92, sm_z, 0.48, 0.62, 0.48)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(sm_x - 0.18, 2.25, sm_z, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(t * 0.65), 0.34, 0.34, 0.22)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(sm_x, 4.15, sm_z, 0.14, 4.7, 0.14)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(sm_x, 5.65, sm_z, 0.16, 0.25, 0.16)).pbr(0.86, 0.22));
        // Twin articulated red-and-brass semaphore arms snapping every 3s with smoothstep easing
        let sm_phase = (t / 3.0).fract();
        let sm_ease = (sm_phase * 4.0).clamp(0.0, 1.0);
        let sm_s = sm_ease * sm_ease * (3.0 - 2.0 * sm_ease);
        let sm_idx = (t / 3.0).floor() as i32;
        let arm_pairs = [(-0.75_f32, 0.75_f32), (-1.25, 0.25), (-0.35, 1.25), (-1.1, 1.1)];
        let (a_prev_l, a_prev_r) = arm_pairs[(sm_idx.rem_euclid(4)) as usize];
        let (a_next_l, a_next_r) = arm_pairs[((sm_idx + 1).rem_euclid(4)) as usize];
        for (ay, ang, side) in [
            (6.05_f32, a_prev_l + (a_next_l - a_prev_l) * sm_s, -1.0_f32),
            (5.48_f32, a_prev_r + (a_next_r - a_prev_r) * sm_s, 1.0_f32),
        ] {
            let am = Mat4::from_translation(Vec3::new(sm_x, ay, sm_z + 0.12)) * Mat4::from_rotation_z(ang);
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, am * tr(side * 0.56, 0.0, 0.0, 1.12, 0.18, 0.06)).color(0.76, 0.16, 0.14, 1.0).pbr(0.25, 0.55));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, am * tr(side * 0.96, 0.0, 0.0, 0.20, 0.22, 0.08)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, am * tr(0.0, 0.0, 0.0, 0.20, 0.20, 0.20)).pbr(0.86, 0.22));
        }
        // Side-arm spinning 3-cup brass anemometer + emerald starboard harbor lantern
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(sm_x + 0.36, 4.92, sm_z, 0.72, 0.07, 0.07)).pbr(0.76, 0.34));
        for c in 0..3 {
            let ca = t * 3.8 + (c as f32 / 3.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(sm_x + 0.68 + ca.cos() * 0.18, 5.10, sm_z + ca.sin() * 0.18, Quat::from_rotation_y(-ca), 0.36, 0.03, 0.03)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(sm_x + 0.68 + ca.cos() * 0.36, 5.10, sm_z + ca.sin() * 0.36, 0.11, 0.11, 0.11)).pbr(0.88, 0.20));
        }
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(sm_x, 6.62, sm_z, 0.24, 0.24, 0.24)).color(0.24, 0.94, 0.62, 1.0).emissive(0.18, 0.90, 0.56, 2.0).unlit());

        // Welcome Arch (plinth bases + brass collars + backing board + sagging catenary cables to pier lamps)
        for sx in [-3.3_f32, 3.3] {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(sx, 1.82, 22.2, 0.92, 0.44, 0.92)).uv_scale(0.6).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(sx, 3.9, 22.2, 0.54, 4.6, 0.54)).pbr(0.76, 0.32));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(sx, 5.95, 22.2, 0.68, 0.22, 0.68)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Catenary, TexId::Brass, trr(sx * 0.98, 5.75, 23.6, Quat::from_rotation_y(FRAC_PI_2), 2.8, 2.2, 1.0)).pbr(0.84, 0.26));
        }
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(0.0, 6.1, 22.2, 7.2, 0.42, 0.46)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(0.0, 6.1, 22.34, 3.92, 1.24, 0.14)).pbr(0.72, 0.38));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignArch, tr(0.0, 6.1, 22.44, 3.8, 1.15, 1.0)).unlit());

        // Festive Yule / Christmas helpers (twinkling jewel-tone bulbs & evergreen holly wreaths)
        let bulb_cols: [[f32; 3]; 5] = [
            [1.00, 0.02, 0.01], // Ruby
            [0.01, 0.96, 0.08], // Emerald
            [1.00, 0.50, 0.01], // Golden Amber
            [0.02, 0.24, 1.00], // Sapphire
            [0.96, 0.03, 0.66], // Berry Magenta
        ];
        let yule_pat = state.yule_pattern.min(4);
        let yule_solved = state.yule_solved;
        let yule_show_accent = |pos: Vec3, phase_i: f32| -> ([f32; 3], f32) {
            match yule_pat {
                0 => {
                    let w = 0.5 + 0.5 * (pos.y * 0.9 - t * 2.6 + phase_i * 0.25).sin();
                    let s1 = ((w - 0.25) / 0.50).clamp(0.0, 1.0);
                    let s1 = s1 * s1 * (3.0 - 2.0 * s1);
                    let c_a = [
                        0.04 + (1.00 - 0.04) * s1,
                        0.96 + (0.74 - 0.96) * s1,
                        0.46 + (0.12 - 0.46) * s1,
                    ];
                    let cw = 0.5 + 0.5 * (pos.y * 0.75 - t * 2.1).cos();
                    let s2 = ((cw - 0.55) / 0.45).clamp(0.0, 1.0);
                    let s2 = s2 * s2 * (3.0 - 2.0 * s2);
                    (
                        [
                            c_a[0] + (0.06 - c_a[0]) * s2,
                            c_a[1] + (0.36 - c_a[1]) * s2,
                            c_a[2] + (1.00 - c_a[2]) * s2,
                        ],
                        1.72 + 0.56 * w,
                    )
                }
                1 => {
                    let ch = (0.5 + 0.5 * (phase_i * 1.15 - t * 7.2).sin()).powi(4);
                    (bulb_cols[(phase_i.abs() as usize) % 5], 0.72 + 1.62 * ch)
                }
                2 => {
                    let col = match (phase_i.abs() as usize) % 3 {
                        0 => [1.00, 0.02, 0.01],
                        1 => [0.01, 0.96, 0.08],
                        _ => [1.00, 0.62, 0.05],
                    };
                    let breath = 0.68 + 0.32 * (t * 2.2 + pos.y * 0.45).sin();
                    (col, 1.85 * breath)
                }
                3 => {
                    let col = match (phase_i.abs() as usize) % 3 {
                        0 => [0.04, 0.30, 1.00],
                        1 => [0.16, 0.88, 1.00],
                        _ => [0.92, 0.96, 1.00],
                    };
                    let spk = (0.5 + 0.5 * (t * 5.6 + phase_i * 2.7).sin()).powi(5);
                    (col, 1.25 + 0.98 * spk)
                }
                _ => {
                    let r_plaza = pos.x.hypot(pos.z);
                    let beat = (0.5 + 0.5 * (t * 4.4 - r_plaza * 0.22).sin()).powi(3);
                    let flash = (0.5 + 0.5 * (t * 8.8 + phase_i).sin()).powi(4);
                    let base = bulb_cols[(phase_i.abs() as usize) % 5];
                    let bm = beat * 0.58;
                    (
                        [
                            base[0] + (1.00 - base[0]) * bm,
                            base[1] + (0.78 - base[1]) * bm,
                            base[2] + (0.20 - base[2]) * bm,
                        ],
                        0.85 + 1.45 * beat.max(flash * 0.65),
                    )
                }
            }
        };
        let push_fairy_bulb = |draws: &mut Vec<DrawCmd>, pos: Vec3, idx: usize, sz: f32| {
            let (c, inten) = if yule_solved {
                yule_show_accent(pos, idx as f32)
            } else {
                let c = bulb_cols[idx % 5];
                let tw = 0.72 + 0.28 * (t * 2.6 + idx as f32 * 1.37).sin();
                (c, 1.62 * tw)
            };
            draws.push(
                DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(pos.x, pos.y, pos.z, sz, sz, sz))
                    .color(c[0] * 0.16, c[1] * 0.16, c[2] * 0.16, 1.0)
                    .emissive(c[0], c[1], c[2], inten)
                    .unlit(),
            );
        };
        let push_wreath = |draws: &mut Vec<DrawCmd>, pos: Vec3, rot: Quat, scale: f32, seed: usize| {
            let wm = Mat4::from_rotation_translation(rot, pos);
            draws.push(
                DrawCmd::opaque(
                    MeshId::Torus,
                    TexId::Foliage,
                    wm * Mat4::from_rotation_x(FRAC_PI_2) * Mat4::from_scale(Vec3::new(scale, scale * 1.75, scale)),
                )
                .pbr(0.0, 0.90)
                .no_shadow(),
            );
            for b in 0..4 {
                let ba = (b as f32 / 4.0) * TAU + 0.45 + seed as f32 * 0.35;
                let bp = wm.transform_point3(Vec3::new(ba.cos() * scale, ba.sin() * scale, 0.11 * scale));
                draws.push(
                    DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(bp.x, bp.y, bp.z, 0.14 * scale, 0.14 * scale, 0.14 * scale))
                        .color(0.95, 0.12, 0.12, 1.0)
                        .emissive(0.95, 0.14, 0.12, 1.35)
                        .unlit(),
                );
            }
            // Crimson velvet ribbon bow at top
            let bow_m = wm * Mat4::from_translation(Vec3::new(0.0, scale * 0.98, 0.12 * scale));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, bow_m * trr(-0.22 * scale, 0.04 * scale, 0.0, Quat::from_rotation_z(0.42), 0.38 * scale, 0.18 * scale, 0.12 * scale)).color(0.76, 0.08, 0.10, 1.0).pbr(0.12, 0.58).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, bow_m * trr(0.22 * scale, 0.04 * scale, 0.0, Quat::from_rotation_z(-0.42), 0.38 * scale, 0.18 * scale, 0.12 * scale)).color(0.76, 0.08, 0.10, 1.0).pbr(0.12, 0.58).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, bow_m * tr(0.0, 0.0, 0.04 * scale, 0.16 * scale, 0.16 * scale, 0.14 * scale)).color(0.84, 0.10, 0.12, 1.0).pbr(0.14, 0.54).no_shadow());
        };

        // Welcome Arch Christmas lights + twin column holly wreaths
        for i in 0..15 {
            let bx = -2.9 + (i as f32 / 14.0) * 5.8;
            push_fairy_bulb(&mut draws, Vec3::new(bx, 5.82, 22.2), i, 0.125);
        }
        push_wreath(&mut draws, Vec3::new(-3.3, 4.35, 22.52), Quat::IDENTITY, 0.46, 0);
        push_wreath(&mut draws, Vec3::new(3.3, 4.35, 22.52), Quat::IDENTITY, 0.46, 1);

        // 4. Central Clockwork Plaza: Grand Orrery Spire (stepped plinth, buttresses, planetary arms!)
        let mult = if state.awakened { 4.2 } else { 1.0 + state.conduits_lit_count() as f32 * 0.35 };
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(0.0, 4.30, 0.0, 7.6, 0.50, 7.6)).uv_scale(0.36).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(0.0, 4.78, 0.0, 6.2, 0.56, 6.2)).uv_scale(0.38).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(0.0, 5.20, 0.0, 4.8, 0.34, 4.8)).uv_scale(0.40).triplanar());
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(0.0, 5.36, 0.0, 2.45, 0.72, 2.45)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(0.0, 4.56, 0.0, 3.82, 0.60, 3.82)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Copper, tr(0.0, 8.55, 0.0, 2.6, 7.6, 2.6)).uv_scale(0.45).pbr(0.64, 0.36).triplanar());
        // 2 seamless vertical crossed brass buttress arches anchoring the lower copper column cleanly below all gears
        for k in 0..2 {
            let ba = (k as f32) * FRAC_PI_2 + FRAC_PI_4;
            draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Brass, trr(0.0, 5.20, 0.0, Quat::from_rotation_y(ba), 2.60, 2.15, 2.60)).pbr(0.84, 0.26));
        }
        // Brass spire capital + slim central mounting spindle clearing all tumbling orbital rings!
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(0.0, 12.34, 0.0, 1.34, 0.55, 1.34)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, tr(0.0, 12.60, 0.0, 2.52, 0.54, 2.52)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(0.0, 13.42, 0.0, 0.22, 1.45, 0.22)).pbr(0.88, 0.20));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(0.0, 14.85, 0.0, Quat::from_rotation_y(t * 0.45 * mult), 2.3, 2.3, 2.3)).pbr(0.84, 0.25));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(0.0, 14.85, 0.0, Quat::from_rotation_x(-t * 0.6 * mult), 1.7, 1.7, 1.7)).pbr(0.84, 0.25));
        push_prism(&mut draws, Vec3::new(0.0, 14.85, 0.0), 1.4, [1.0, 0.9, 0.62], 1.3, t * 0.9 * mult, None);
        // Revolving brass planetary Orrery arms (sapphire moon + ringed brass planet)
        let arm1_a = t * 0.55 * mult;
        let arm1_len = 2.9_f32;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(arm1_a.cos() * arm1_len * 0.5, 14.85, arm1_a.sin() * arm1_len * 0.5, Quat::from_rotation_y(-arm1_a), arm1_len, 0.07, 0.07)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(arm1_a.cos() * arm1_len, 14.85, arm1_a.sin() * arm1_len, 0.52, 0.52, 0.52)).color(0.32, 0.64, 1.0, 1.0).emissive(0.24, 0.52, 1.0, 1.1).pbr(0.25, 0.18));
        let arm2_a = -t * 0.34 * mult + 1.8;
        let arm2_len = 4.1_f32;
        let p2x = arm2_a.cos() * arm2_len;
        let p2z = arm2_a.sin() * arm2_len;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(p2x * 0.5, 15.30, p2z * 0.5, Quat::from_rotation_y(-arm2_a), arm2_len, 0.07, 0.07)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(p2x, 15.30, p2z, 0.72, 0.72, 0.72)).pbr(0.88, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Copper, trr(p2x, 15.30, p2z, Quat::from_rotation_x(0.42) * Quat::from_rotation_z(0.25), 0.70, 0.35, 0.70)).pbr(0.76, 0.28));
        // Orbiting Gilded Clockwork Relic Planetoids on the Grand Orrery spire
        for (ri, &collected) in state.collected_relics.iter().enumerate() {
            if !collected {
                continue;
            }
            let r_rad = 2.65 + ri as f32 * 0.16;
            let r_spd = 0.62 - ri as f32 * 0.07;
            let r_ang = t * r_spd * mult + ri as f32 * 1.256;
            let r_y = 11.8 + ri as f32 * 0.45;
            let r_pos = Vec3::new(r_ang.cos() * r_rad, r_y, r_ang.sin() * r_rad);
            draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(r_pos.x, r_pos.y, r_pos.z, Quat::from_rotation_y(-r_ang) * Quat::from_rotation_z(t * 2.2), 0.38, 0.38, 0.16)).pbr(0.92, 0.14).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(r_pos.x, r_pos.y, r_pos.z, Quat::from_rotation_y(t * 2.8), 0.20, 0.20, 0.20)).color(1.0, 0.94, 0.68, 1.0).emissive(1.0, 0.84, 0.38, 2.5).unlit().no_shadow());
        }
        // Expanding golden harmonic ripple ring around the Orrery core on relic recovery / conduit ignition
        if state.orrery_ripple_timer > 0.0 {
            let u = (1.0 - state.orrery_ripple_timer / 1.4).clamp(0.0, 1.0);
            let r_ring = 1.6 + u * 16.5;
            let a_ring = (1.0 - u) * 0.65;
            draws.push(
                DrawCmd::opaque(MeshId::TorusHi, TexId::White, tr(0.0, 14.85, 0.0, r_ring, 0.55, r_ring))
                    .color(1.0, 0.90, 0.54, a_ring)
                    .emissive(1.0, 0.82, 0.38, 2.4 * (1.0 - u))
                    .unlit()
                    .translucent(),
            );
        }

        // Physically non-colliding, axle-mounted clockwork gear train clearing buttresses below
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, trr(0.0, 9.05, 1.35, Quat::from_rotation_x(FRAC_PI_2), 0.34, 0.60, 0.34)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Brass, trr(0.0, 9.05, 1.56, Quat::from_rotation_z(t * 0.36 * mult), 1.38, 1.38, 1.45)).pbr(0.86, 0.22));
        // Coplanar meshing upper copper pinion gear (12 teeth vs 16 teeth)
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, trr(1.06, 10.95, 1.15, Quat::from_rotation_x(FRAC_PI_2), 0.28, 1.05, 0.28)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Copper, trr(1.06, 10.95, 1.56, Quat::from_rotation_z(-t * 0.36 * (16.0 / 12.0) * mult + 0.26), 1.035, 1.035, 1.40)).pbr(0.66, 0.34));
        // Back (-Z) gear with iron axle shaft
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, trr(0.0, 9.05, -1.35, Quat::from_rotation_x(FRAC_PI_2), 0.34, 0.60, 0.34)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Copper, trr(0.0, 9.05, -1.56, Quat::from_rotation_z(-t * 0.36 * mult), 1.38, 1.38, 1.45)).pbr(0.66, 0.34));
        // Left & right side gears sized to clear front/back gears cleanly
        for &(sx, dir) in &[(1.56_f32, 1.0_f32), (-1.56_f32, -1.0_f32)] {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, trr(sx * 0.86, 9.05, 0.0, Quat::from_rotation_z(FRAC_PI_2), 0.30, 0.60, 0.30)).pbr(0.76, 0.34));
            draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(sx, 9.05, 0.0, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(t * 0.45 * mult * dir), 1.22, 1.22, 1.40)).pbr(0.84, 0.24));
        }

        // 4 Conduit Crystal Beacons (ornate stepped ashlar stone & brass pedestals with Seal Order medallions)
        let beacons = [
            (Some(MeshId::ConduitFoundry), state.foundry_solved, Vec3::new(-3.2, 6.75, 1.5), [1.0, 0.72, 0.30], TexId::BeaconSeal0),
            (Some(MeshId::ConduitConservatory), state.conservatory_solved, Vec3::new(3.2, 6.75, 1.5), [0.23, 0.88, 0.64], TexId::BeaconSeal1),
            (Some(MeshId::ConduitObservatory), state.observatory_solved, Vec3::new(-2.0, 6.75, -2.8), [0.36, 0.70, 1.0], TexId::BeaconSeal2),
            (None, state.chrono_solved, Vec3::new(2.0, 6.75, -2.8), [0.76, 0.48, 1.0], TexId::BeaconSeal3),
        ];
        for (pipe_mesh, lit, bp, col, seal_tex) in beacons {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(bp.x, 4.28, bp.z, 1.15, 0.45, 1.15)).uv_scale(0.5).pbr(0.04, 0.84).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(bp.x, 5.25, bp.z, 0.76, 1.75, 0.76)).uv_scale(0.5).pbr(0.04, 0.84).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(bp.x, 4.52, bp.z, 0.44, 0.38, 0.44)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(bp.x, 6.10, bp.z, 0.40, 0.36, 0.40)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(bp.x, 6.14, bp.z, 0.90, 0.14, 0.90)).pbr(0.86, 0.22));
            // Outward-facing Roman numeral seal order medallion on each beacon column
            let out_dir = Vec3::new(bp.x, 0.0, bp.z).normalize_or(Vec3::Z);
            let seal_p = Vec3::new(bp.x, 5.32, bp.z) + out_dir * 0.45;
            let seal_yaw = out_dir.x.atan2(out_dir.z);
            draws.push(DrawCmd::opaque(MeshId::Plane, seal_tex, trr(seal_p.x, seal_p.y, seal_p.z, Quat::from_rotation_y(seal_yaw), 0.56, 0.56, 1.0)).unlit());
            let e_int = if lit { 1.8 } else { 0.14 };
            push_prism(&mut draws, Vec3::new(bp.x, bp.y + (t * 2.0).sin() * 0.08, bp.z), 0.9, col, e_int, t * if lit { 2.2 } else { 0.5 }, None);
            if let Some(pm) = pipe_mesh {
                draws.push(DrawCmd::opaque(pm, TexId::Copper, Mat4::IDENTITY).pbr(0.65, 0.38).emissive(col[0], col[1], col[2], if lit { 0.65 } else { 0.04 }));
            }
            // Converging glowing conduit energy beam soaring from solved beacon prism up to the Grand Orrery core
            if lit {
                let p0 = Vec3::new(bp.x, bp.y + 0.20, bp.z);
                let p1 = Vec3::new(0.0, 14.85, 0.0);
                let dv = p1 - p0;
                let blen = dv.length();
                let bdir = dv / blen.max(0.001);
                let brot = Quat::from_rotation_arc(Vec3::Y, bdir);
                let bmid = (p0 + p1) * 0.5;
                let bpulse = 0.82 + 0.18 * (t * 3.8 + bp.x).sin();
                draws.push(
                    DrawCmd::opaque(MeshId::Cylinder, TexId::White, trr(bmid.x, bmid.y, bmid.z, brot, 0.14, blen, 0.14))
                        .color(col[0], col[1], col[2], 0.34 * bpulse)
                        .emissive(col[0], col[1], col[2], 1.65 * bpulse)
                        .unlit()
                        .translucent(),
                );
            }
        }

        // 4b. Central Clockwork Plaza Kinetic Gizmos & Victorian Contraptions
        // Dual Reciprocating Steam Piston Booster Stations flanking northern causeways
        for (idx, &(px, pz, side)) in [(-10.8_f32, 6.2_f32, -1.0_f32), (10.8, 6.2, 1.0)].iter().enumerate() {
            let phase = idx as f32 * PI * 0.7;
            let stroke = (t * 2.8 + phase).sin();
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(px, 4.30, pz, 1.85, 0.52, 1.85)).uv_scale(0.6).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(px, 5.10, pz, 1.12, 1.15, 1.12)).pbr(0.76, 0.34));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(px, 4.62, pz, 0.60, 0.42, 0.60)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(px, 5.66, pz, 0.60, 0.42, 0.60)).pbr(0.86, 0.22));
            // Pumping vertical brass piston rod + crosshead block
            let cross_y = 6.22 + stroke * 0.42;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(px, 5.55 + stroke * 0.22, pz, 0.20, 1.35, 0.20)).pbr(0.88, 0.20));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(px, cross_y, pz, 0.56, 0.30, 0.56)).pbr(0.86, 0.22));
            // Side-mounted spinning spoked iron flywheel + tilted brass connecting rod
            let fw_x = px + side * 0.78;
            let fw_rot = t * 2.8 + phase;
            draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Iron, trr(fw_x, 5.20, pz, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(fw_rot * side), 0.92, 0.92, 0.38)).pbr(0.76, 0.36));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(px + side * 0.50, (cross_y + 5.20) * 0.5, pz + fw_rot.cos() * 0.22, Quat::from_rotation_x(stroke * 0.28), 0.10, 1.25, 0.10)).pbr(0.86, 0.22));
            // Exhaust stack puffing rhythmic white steam near top-dead-center + amber sight-glass dome
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(px - side * 0.62, 5.65, pz - 0.35, 0.22, 1.65, 0.22)).pbr(0.62, 0.38));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(px, 5.22, pz + 0.60, 0.24, 0.32, 0.24)).color(1.0, 0.78, 0.34, 1.0).emissive(1.0, 0.64, 0.18, 1.6).unlit());
            // Continuous phase-locked rhythmic exhaust puffs (stretched vertical jet relaxing into cloud)
            let boost_pulse = 0.52 + 0.48 * stroke.max(-0.4);
            for k in 0..10 {
                let p = ((t * 0.76 + idx as f32 * 0.35 + k as f32 / 10.0) % 1.0).clamp(0.0, 1.0);
                let pos = Vec3::new(px - side * 0.62, 6.46 + p.powf(0.85) * 2.85, pz - 0.35)
                    + wind * (p * p * 2.1)
                    + Vec3::new((t * 1.1 + k as f32).sin() * 0.20 * p, 0.0, (t * 0.8 + k as f32 * 1.4).cos() * 0.20 * p);
                let w_sz = 0.56 + p * 1.65;
                let h_sz = 0.94 + p * 1.72;
                let stretch = (1.0 - p) * 0.78;
                let alpha = steam_env(p) * 0.44 * (0.72 + 0.28 * boost_pulse);
                let seed = 21.0 + idx as f32 * 7.3 + k as f32 * 1.51;
                push_steam_jet(&mut draws, pos, w_sz, h_sz, (Vec3::Y + wind * p * 0.5).normalize(), stretch, [0.96, 0.94, 0.91], alpha, p * 2.2 + seed * 0.3, p, seed, 1.20);
            }
        }

        // Monumental Victorian Walking-Beam Steam Engine at (-7.2, 4.05, 8.6) (mirrors Chronometer Clock Kiosk!)
        let wb_x = -7.2_f32;
        let wb_z = 8.6_f32;
        let wb_rock = (t * 2.2).sin() * 0.24;
        // Stepped limestone plinth & A-frame fulcrum column
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(wb_x, 4.30, wb_z, 4.2, 0.52, 2.0)).uv_scale(0.55).triplanar());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr(wb_x - 0.42, 6.22, wb_z, Quat::from_rotation_z(-0.14), 0.34, 3.45, 0.62)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr(wb_x + 0.42, 6.22, wb_z, Quat::from_rotation_z(0.14), 0.34, 3.45, 0.62)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(wb_x, 7.95, wb_z, Quat::from_rotation_x(FRAC_PI_2), 0.46, 0.88, 0.46)).pbr(0.88, 0.20));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(wb_x, 5.25, wb_z + 0.62, 0.24, 0.38, 0.24)).color(1.0, 0.72, 0.26, 1.0).emissive(1.0, 0.58, 0.16, 1.8).unlit());
        // Giant rocking 4.2m cast-iron & brass Walking Beam
        let beam_m = Mat4::from_translation(Vec3::new(wb_x, 7.95, wb_z)) * Mat4::from_rotation_z(wb_rock);
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, beam_m * tr(0.0, 0.0, 0.0, 4.25, 0.36, 0.32)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, beam_m * tr(0.0, 0.26, 0.0, 4.10, 0.10, 0.40)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, beam_m * tr(0.0, -0.26, 0.0, 4.10, 0.10, 0.40)).pbr(0.86, 0.22));
        // West massive upright high-pressure steam cylinder + plunging brass piston rod + billowing exhaust
        let wx_cyl = wb_x - 1.85;
        let w_tip_y = 7.95 - wb_rock * 1.85;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(wx_cyl, 5.50, wb_z, 1.32, 1.95, 1.32)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(wx_cyl, 4.72, wb_z, 0.68, 0.42, 0.68)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(wx_cyl, 6.42, wb_z, 0.68, 0.42, 0.68)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(wx_cyl, (w_tip_y + 5.85) * 0.5, wb_z, 0.22, (w_tip_y - 5.45).max(0.8), 0.22)).pbr(0.88, 0.18));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(wx_cyl - 0.72, 6.15, wb_z - 0.35, 0.26, 1.95, 0.26)).pbr(0.62, 0.36));
        for k in 0..14 {
            let p = ((t * 0.52 + k as f32 / 14.0) % 1.0).clamp(0.0, 1.0);
            let pos = Vec3::new(wx_cyl - 0.72, 7.12 + p.powf(0.85) * 4.0, wb_z - 0.35)
                + wind * (p * p * 3.3)
                + Vec3::new((t * 0.8 + k as f32).sin() * 0.32 * p, 0.0, (t * 0.7 + k as f32 * 1.4).cos() * 0.32 * p);
            let sz = 0.78 + p * 2.75;
            let alpha = steam_env(p) * 0.46;
            push_steam_puff(&mut draws, pos, sz, [0.96, 0.94, 0.91], alpha, p * 2.7 + k as f32 * 0.8, p, 33.1 + k as f32 * 2.1, 1.30);
        }
        // East massive 2.1m spinning iron/brass flywheel + articulated brass connecting rod (clears plinth top 4.56!)
        let ex_fw = wb_x + 1.85;
        let e_tip_y = 7.95 + wb_rock * 1.85;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(ex_fw, 5.28, wb_z + 0.55, 0.48, 1.48, 0.48)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Brass, trr(ex_fw, 6.02, wb_z, Quat::from_rotation_z(-t * 2.2), 1.38, 1.38, 0.45)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(ex_fw, (e_tip_y + 6.02) * 0.5, wb_z + 0.30, Quat::from_rotation_z((t * 2.2).cos() * 0.14), 0.14, (e_tip_y - 5.82).max(1.0), 0.14)).pbr(0.88, 0.20));

        // 4 Walkable Deep-Shaft Brass & Iron Floor Steam Grates (analytic 14m parallax boiler pit!)
        for (gi, &(gx, gz)) in [(-5.2_f32, 4.8_f32), (5.2, 4.8), (-5.6, -4.8), (5.6, -4.8)].iter().enumerate() {
            // Open-center cast-iron outer frame around a 1.18m x 1.18m pit opening
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(gx, 4.09, gz - 0.655, 1.44, 0.08, 0.13)).pbr(0.76, 0.36));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(gx, 4.09, gz + 0.655, 1.44, 0.08, 0.13)).pbr(0.76, 0.36));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(gx - 0.655, 4.09, gz, 0.13, 0.08, 1.18)).pbr(0.76, 0.36));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(gx + 0.655, 4.09, gz, 0.13, 0.08, 1.18)).pbr(0.76, 0.36));
            for &(cx, cz) in &[(-0.65_f32, -0.65_f32), (0.65, -0.65), (-0.65, 0.65), (0.65, 0.65)] {
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(gx + cx, 4.132, gz + cz, 0.075, 0.025, 0.075)).pbr(0.86, 0.22));
            }
            // Raycasted 14m subterranean boiler shaft with receding masonry rings, gears & furnace glow
            draws.push(
                DrawCmd::opaque(
                    MeshId::Plane,
                    TexId::White,
                    trr(gx, 4.072, gz, Quat::from_rotation_x(-FRAC_PI_2), 1.22, 1.22, 1.0),
                )
                .vent_shaft(0.61, gi as f32 * 1.7),
            );
            // Real 3D two-way lattice grate bars (5 iron longitudinal + 3 brass cross tie-bars)
            for bar in 0..5 {
                let bz = gz - 0.44 + bar as f32 * 0.22;
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(gx, 4.105, bz, 1.20, 0.036, 0.042)).pbr(0.78, 0.34));
            }
            for cb in 0..3 {
                let bx = gx - 0.36 + cb as f32 * 0.36;
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(bx, 4.102, gz, 0.040, 0.030, 1.20)).pbr(0.86, 0.22));
            }
            for k in 0..10 {
                let p = ((t * 0.36 + gi as f32 * 0.27 + k as f32 / 10.0) % 1.0).clamp(0.0, 1.0);
                let warm_tint = [1.0 - p * 0.10, 0.90 + p * 0.04, 0.76 + p * 0.16];
                let pos = Vec3::new(gx, 4.04 + p.powf(0.88) * 3.8, gz)
                    + wind * (p * p * 2.0)
                    + Vec3::new((t * 0.75 + k as f32 * 1.3 + gi as f32).sin() * 0.32 * p, 0.0, (t * 0.65 + gi as f32 + k as f32).cos() * 0.28 * p);
                let sz = 0.78 + p * 1.98;
                let alpha = steam_env(p) * 0.42;
                let seed = 45.0 + gi as f32 * 9.7 + k as f32 * 1.8;
                draws.push(
                    DrawCmd::steam(pos, sz, sz, p * 2.1 + k as f32 * 0.9, Vec3::ZERO, 0.0, p, seed, 1.10)
                        .color(warm_tint[0], warm_tint[1], warm_tint[2], alpha)
                        .emissive(1.0, 0.48, 0.14, (1.0 - p) * 0.34),
                );
            }
        }

        // Dual Crackling Aether Tesla Induction Coils flanking the North Chasm Drawbridge
        for &tx in &[-5.6_f32, 5.6_f32] {
            let tz = -10.8_f32;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(tx, 4.30, tz, 1.55, 0.50, 1.55)).uv_scale(0.5).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(tx, 4.58, tz, 0.72, 0.42, 0.72)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(tx, 6.25, tz, 0.52, 3.85, 0.52)).pbr(0.76, 0.34));
            for w in 0..5 {
                let wy = 5.15 + w as f32 * 0.62;
                draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Copper, tr(tx, wy, tz, 0.48, 0.48, 0.48)).pbr(0.66, 0.34).emissive(0.32, 0.76, 1.0, 0.24 + arc_burst * 0.95));
            }
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(tx, 8.25, tz, 0.86, 0.95, 0.86)).pbr(0.88, 0.20));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(tx, 8.55, tz, 0.44, 0.44, 0.44)).color(0.62, 0.88, 1.0, 1.0).emissive(0.45, 0.82, 1.0, 1.6 + arc_burst * 3.4).unlit());
            let fc = (cam_pos.x - tx).atan2(cam_pos.z - tz);
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(tx, 8.55, tz, Quat::from_rotation_y(fc), 2.4 + arc_burst * 1.6, 2.4 + arc_burst * 1.6, 1.0)).color(0.55, 0.84, 1.0, 0.34 + arc_burst * 0.40).emissive(0.42, 0.78, 1.0, 1.3 + arc_burst * 2.2).unlit().translucent());
        }
        // Authentic razor-sharp branching fractal Tesla plasma lightning ribbons (midpoint displacement)
        let lhash = |x: f32| -> f32 { (x.sin() * 43758.5453).fract() * 2.0 - 1.0 };
        let snoise = |x: f32| -> f32 {
            let i = x.floor();
            let f = x - i;
            let u = f * f * (3.0 - 2.0 * f);
            lhash(i * 12.9898) * (1.0 - u) + lhash((i + 1.0) * 12.9898) * u
        };
        let sharp = |v: f32| -> f32 { v.signum() * v.abs().powf(0.68) };
        let push_lightning_seg = |draws: &mut Vec<DrawCmd>,
                                  p0: Vec3,
                                  p1: Vec3,
                                  width: f32,
                                  core_tight: f32,
                                  glow_col: [f32; 3],
                                  intensity: f32,
                                  alpha: f32,
                                  seed: f32| {
            let d = p1 - p0;
            let len = d.length();
            if len < 0.005 {
                return;
            }
            let y_axis = d / len;
            let mid = (p0 + p1) * 0.5;
            let to_cam = (cam_pos - mid).normalize_or(Vec3::Z);
            let raw_x = y_axis.cross(to_cam);
            let x_axis = if raw_x.length_squared() < 1e-4 {
                y_axis.cross(Vec3::Y).normalize_or(Vec3::X)
            } else {
                raw_x.normalize()
            };
            let z_axis = x_axis.cross(y_axis).normalize_or(Vec3::Z);
            let h = len + width * 0.68;
            let model = Mat4::from_cols(
                (x_axis * width).extend(0.0),
                (y_axis * h).extend(0.0),
                z_axis.extend(0.0),
                mid.extend(1.0),
            );
            draws.push(
                DrawCmd::opaque(MeshId::Plane, TexId::White, model)
                    .color(1.0, 1.0, 1.0, alpha)
                    .emissive(glow_col[0], glow_col[1], glow_col[2], intensity)
                    .pbr(seed, core_tight)
                    .lightning(),
            );
        };
        let p_left = Vec3::new(-5.6, 8.55, -10.8);
        let p_right = Vec3::new(5.6, 8.55, -10.8);
        if arc_f > 0.02 {
            let r_scale = 0.55 + 0.45 * arc_f;
            // Primary fractal main bolt (32 segments via 5-level midpoint displacement)
            let mut main_pts = [Vec3::ZERO; 33];
            main_pts[0] = p_left;
            main_pts[32] = p_right;
            for lvl in 0..5 {
                let half = 16usize >> lvl;
                let step = half * 2;
                let amp_y = 1.45 * 0.56_f32.powi(lvl as i32);
                let amp_z = 0.52 * 0.56_f32.powi(lvl as i32);
                let freq_t = 2.0 + lvl as f32 * 2.2;
                let mut idx = 0usize;
                while idx < 32 {
                    let mid_i = idx + half;
                    let base = (main_pts[idx] + main_pts[idx + step]) * 0.5;
                    let arch = if lvl == 0 { 0.78 + 0.22 * (t * 2.1).sin() } else { 0.0 };
                    let dy = sharp(snoise(t * freq_t + mid_i as f32 * 3.71 + lvl as f32 * 13.1)) * amp_y + arch;
                    let dz = sharp(snoise(t * (freq_t * 0.92) + mid_i as f32 * 5.19 + lvl as f32 * 29.3 + 41.0)) * amp_z;
                    main_pts[mid_i] = Vec3::new(base.x, base.y + dy, (base.z + dz).clamp(-11.45, -10.15));
                    idx += step;
                }
            }
            let surge_u = (t * 2.4).fract();
            for k in 0..32 {
                let u = (k as f32 + 0.5) / 32.0;
                let pulse = 1.0 + 0.65 * (-((u - surge_u) * 5.2).powi(2)).exp();
                push_lightning_seg(
                    &mut draws,
                    main_pts[k],
                    main_pts[k + 1],
                    0.56 * r_scale,
                    1.0,
                    [0.22, 0.68, 1.0],
                    arc_f * pulse,
                    arc_f,
                    k as f32 * 0.73,
                );
            }

            // Secondary thinner fractal leader (16 segments via 4-level midpoint displacement)
            let mut sec_pts = [Vec3::ZERO; 17];
            sec_pts[0] = p_left;
            sec_pts[16] = p_right;
            for lvl in 0..4 {
                let half = 8usize >> lvl;
                let step = half * 2;
                let amp_y = 1.25 * 0.58_f32.powi(lvl as i32);
                let amp_z = 0.48 * 0.58_f32.powi(lvl as i32);
                let freq_t = 2.6 + lvl as f32 * 2.5;
                let mut idx = 0usize;
                while idx < 16 {
                    let mid_i = idx + half;
                    let base = (sec_pts[idx] + sec_pts[idx + step]) * 0.5;
                    let arch = if lvl == 0 { 0.45 + 0.25 * (t * 2.8 + 1.5).cos() } else { 0.0 };
                    let dy = sharp(snoise(t * freq_t + mid_i as f32 * 6.31 + lvl as f32 * 19.7 + 103.0)) * amp_y + arch;
                    let dz = sharp(snoise(t * (freq_t * 1.06) + mid_i as f32 * 4.47 + lvl as f32 * 23.1 + 177.0)) * amp_z;
                    sec_pts[mid_i] = Vec3::new(base.x, base.y + dy, (base.z + dz).clamp(-11.45, -10.15));
                    idx += step;
                }
            }
            for k in 0..16 {
                push_lightning_seg(
                    &mut draws,
                    sec_pts[k],
                    sec_pts[k + 1],
                    0.34 * r_scale,
                    0.65,
                    [0.42, 0.52, 1.0],
                    arc_f * 0.85,
                    arc_f * 0.88,
                    31.0 + k as f32 * 1.13,
                );
            }

            // Multi-generation branching Lichtenberg forks (6 main forks + sub-twigs off seg 1)
            for (fi, &vi) in [5usize, 9, 13, 18, 22, 27].iter().enumerate() {
                let fseed = fi as f32 * 13.7;
                let fv = (0.5 + 0.5 * snoise(t * 3.0 + fseed)).powf(1.3) * arc_f;
                if fv < 0.08 {
                    continue;
                }
                let mut cur = main_pts[vi];
                let mut bdir = Vec3::new(
                    sharp(snoise(t * 2.1 + fseed + 2.1)) * 0.65,
                    if fi % 2 == 0 { 0.85 } else { -0.82 } + snoise(t * 1.6 + fseed + 5.7) * 0.45,
                    snoise(t * 2.2 + fseed + 9.3) * 0.35,
                ).normalize_or(Vec3::Y);
                for seg in 0..4 {
                    let seg_len = (0.54 - seg as f32 * 0.08) * (0.45 + 0.55 * fv);
                    let jit = Vec3::new(
                        sharp(snoise(t * 4.5 + fseed + seg as f32 * 7.1 + 1.0)) * 0.52,
                        sharp(snoise(t * 4.5 + fseed + seg as f32 * 9.3 + 2.0)) * 0.48,
                        snoise(t * 3.8 + fseed + seg as f32 * 11.1 + 3.0) * 0.22,
                    );
                    let nxt = cur + (bdir + jit).normalize_or(Vec3::Y) * seg_len;
                    let clamped_nxt = Vec3::new(nxt.x, nxt.y, nxt.z.clamp(-11.45, -10.15));
                    let w = (0.30 - seg as f32 * 0.055) * r_scale;
                    let cw = 0.65 - seg as f32 * 0.10;
                    let inten = fv * (0.95 - seg as f32 * 0.18);
                    push_lightning_seg(&mut draws, cur, clamped_nxt, w, cw, [0.26, 0.66, 1.0], inten, fv, 64.0 + fseed + seg as f32);

                    // Second-generation sub-twig branching off segment 1
                    if seg == 1 {
                        let mut sub_cur = clamped_nxt;
                        let mut sub_dir = (bdir + Vec3::new(sharp(snoise(t * 3.4 + fseed + 41.0)) * 0.85, snoise(t * 2.9 + fseed + 53.0) * 0.55, 0.18)).normalize_or(Vec3::Y);
                        for sub_s in 0..2 {
                            let s_len = (0.36 - sub_s as f32 * 0.10) * (0.5 + 0.5 * fv);
                            let s_jit = Vec3::new(
                                sharp(snoise(t * 5.2 + fseed + sub_s as f32 * 9.7 + 71.0)) * 0.48,
                                sharp(snoise(t * 5.2 + fseed + sub_s as f32 * 11.3 + 83.0)) * 0.42,
                                0.08,
                            );
                            let s_nxt = sub_cur + (sub_dir + s_jit).normalize_or(Vec3::Y) * s_len;
                            let s_clamped = Vec3::new(s_nxt.x, s_nxt.y, s_nxt.z.clamp(-11.45, -10.15));
                            let sw = (if sub_s == 0 { 0.16 } else { 0.10 }) * r_scale;
                            push_lightning_seg(&mut draws, sub_cur, s_clamped, sw, 0.40, [0.34, 0.58, 1.0], fv * (0.68 - sub_s as f32 * 0.22), fv * 0.85, 92.0 + fseed + sub_s as f32);
                            sub_cur = s_clamped;
                            sub_dir = (sub_dir + s_jit * 0.5).normalize_or(Vec3::Y);
                        }
                    }

                    cur = clamped_nxt;
                    bdir = (bdir + jit * 0.55).normalize_or(Vec3::Y);
                }
            }

            // Subtle wide atmospheric electric aura behind razor-thin fractal filaments
            for &k in &[4usize, 10, 16, 22, 28] {
                let p = main_pts[k];
                let u = k as f32 / 32.0;
                let a_sz = (2.6 + 0.6 * (1.0 - (u * 2.0 - 1.0).powi(2))) * r_scale;
                let fc = (cam_pos.x - p.x).atan2(cam_pos.z - p.z);
                draws.push(
                    DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(p.x, p.y, p.z, Quat::from_rotation_y(fc), a_sz, a_sz, 1.0))
                        .color(0.18, 0.58, 1.0, 0.16 * arc_f)
                        .emissive(0.18, 0.58, 1.0, 1.8 * arc_f)
                        .unlit()
                        .translucent(),
                );
            }
        }
        // Branching crown brush-discharge streamers leaping off both brass toroid rims (always active)
        for (ci, &tx) in [-5.6_f32, 5.6_f32].iter().enumerate() {
            for bi in 0..3 {
                let s = ci as f32 * 37.3 + bi as f32 * 19.1;
                let ang = snoise(t * 3.4 + s) * PI;
                let mut cur = Vec3::new(tx + ang.cos() * 0.74, 8.32, -10.8 + ang.sin() * 0.42);
                let mut sdir = Vec3::new(ang.cos(), 0.58 + (0.5 + 0.5 * snoise(t * 4.1 + s + 2.3)) * 0.5, ang.sin() * 0.4).normalize_or(Vec3::Y);
                let b_int = (0.48 + 0.44 * (0.5 + 0.5 * snoise(t * 5.2 + s))) * (0.68 + 0.32 * arc_f);
                for seg in 0..3 {
                    let slen = 0.28 - seg as f32 * 0.05;
                    let jit = Vec3::new(
                        sharp(snoise(t * 6.2 + s + seg as f32 * 5.7 + 4.1)) * 0.48,
                        sharp(snoise(t * 5.8 + s + seg as f32 * 7.3 + 5.2)) * 0.42,
                        snoise(t * 5.1 + s + seg as f32 * 9.1 + 6.7) * 0.22,
                    );
                    let nxt = cur + (sdir + jit).normalize_or(Vec3::Y) * slen;
                    let w = match seg { 0 => 0.22, 1 => 0.14, _ => 0.09 };
                    let cw = match seg { 0 => 0.55, 1 => 0.45, _ => 0.35 };
                    push_lightning_seg(&mut draws, cur, nxt, w, cw, [0.28, 0.68, 1.0], b_int * (1.0 - seg as f32 * 0.20), 0.92, 120.0 + s + seg as f32);
                    cur = nxt;
                    sdir = (sdir + jit * 0.5).normalize_or(Vec3::Y);
                }
            }
        }

        // Grand Victorian Chronometer Clock & Swinging Pendulum Kiosk at (6.8, 4.05, 8.8)
        let ck_x = 6.8_f32;
        let ck_z = 8.8_f32;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(ck_x, 4.28, ck_z, 2.1, 0.48, 2.1)).uv_scale(0.6).triplanar());
        for &(ox, oz) in &[(-0.78_f32, -0.78_f32), (0.78, -0.78), (-0.78, 0.78), (0.78, 0.78)] {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(ck_x + ox, 5.98, ck_z + oz, 0.16, 3.35, 0.16)).pbr(0.86, 0.22));
        }
        // Swinging giant brass pendulum visible inside open clockwork chamber (accelerates when solved!)
        let ck_spd = if state.chrono_solved { 4.2_f32 } else { 2.1_f32 };
        let pend_a = (t * ck_spd).sin() * 0.28;
        let pend_m = Mat4::from_translation(Vec3::new(ck_x, 7.45, ck_z)) * Mat4::from_rotation_z(pend_a);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, pend_m * tr(0.0, -1.25, 0.0, 0.07, 2.5, 0.07)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Disc, TexId::Brass, pend_m * tr(0.0, -2.42, 0.04, 0.78, 0.78, 1.0)).pbr(0.88, 0.18));
        draws.push(DrawCmd::opaque(MeshId::Disc, TexId::Brass, pend_m * trr(0.0, -2.42, -0.04, Quat::from_rotation_y(PI), 0.78, 0.78, 1.0)).pbr(0.88, 0.18));
        // Exposed mechanical tick-tock escapement gears (exact pitch-radius sum = 0.98m for clean meshing!)
        let tf = (t * ck_spd).fract();
        let t_ease = (tf / 0.25).clamp(0.0, 1.0);
        let tick = (t * ck_spd).floor() + t_ease * t_ease * (3.0 - 2.0 * t_ease);
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(ck_x - 0.50, 7.12, ck_z + 0.36, Quat::from_rotation_z(tick * 0.26), 0.46, 0.46, 0.24)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Copper, trr(ck_x + 0.48, 7.12, ck_z + 0.36, Quat::from_rotation_z(-tick * 0.195 + 0.15), 0.60, 0.60, 0.24)).pbr(0.66, 0.34));
        // Upper brass clock housing + double-sided live interactive Chronometer dials + cupola
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(ck_x, 8.42, ck_z, 1.92, 1.75, 1.18)).pbr(0.84, 0.24));
        for &(face_z, face_rot) in &[(0.62_f32, Quat::IDENTITY), (-0.62_f32, Quat::from_rotation_y(PI))] {
            let f_dir = if face_z > 0.0 { 1.0_f32 } else { -1.0_f32 };
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(ck_x, 8.42, ck_z + face_z, Quat::from_rotation_x(FRAC_PI_2), 0.72, 0.65, 0.72)).pbr(0.88, 0.20));
            draws.push(DrawCmd::opaque(MeshId::Disc, TexId::ChronometerDial, trr(ck_x, 8.42, ck_z + face_z - 0.01 * f_dir, face_rot, 1.38, 1.38, 1.0)).unlit());
        }
        // Interactive Chronometer control shelf on the plaza-facing -Z side
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(ck_x, 4.92, ck_z - 1.12, 2.55, 0.85, 0.46)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignChrono, trr(ck_x, 4.86, ck_z - 1.37, Quat::from_rotation_y(PI), 1.48, 0.52, 1.0)).unlit());
        for (idx, (dx, act)) in [
            (-0.75_f32, InteractAction::CycleChronoHour),
            (0.0, InteractAction::CycleChronoQuarter),
            (0.75, InteractAction::CycleChronoTide),
        ].iter().enumerate() {
            let spin = match idx {
                0 => state.chrono_hour as f32 * 0.52,
                1 => state.chrono_quarter as f32 * 1.57,
                _ => state.chrono_tide as f32 * 1.57,
            };
            draws.push(hl(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(ck_x + dx, 5.48, ck_z - 1.18, Quat::from_rotation_z(spin), 0.28, 0.28, 0.22)).pbr(0.86, 0.22), *act));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(ck_x + dx, 5.48, ck_z - 1.24, 0.14, 0.14, 0.14)).color(0.76, 0.48, 1.0, 1.0).emissive(0.72, 0.42, 1.0, if state.chrono_solved { 2.2 } else { 0.85 }).unlit());
        }
        let cl_ang = self.chrono_lever_ang;
        let cl_m = Mat4::from_translation(Vec3::new(ck_x + 1.35, 5.25, ck_z - 0.85)) * Mat4::from_rotation_x(cl_ang);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, cl_m * tr(0.0, 0.45, 0.0, 0.08, 0.9, 0.08)).pbr(0.86, 0.22));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, cl_m * tr(0.0, 0.92, 0.0, 0.26, 0.26, 0.26)).color(0.76, 0.48, 1.0, 1.0).emissive(0.72, 0.42, 1.0, if state.chrono_solved { 2.4 } else { 0.9 }).unlit(), InteractAction::TestChronometer));
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, tr(ck_x, 9.88, ck_z, 2.35, 1.35, 2.35)).pbr(0.56, 0.42));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(ck_x, 10.68, ck_z, 0.22, 0.22, 0.22)).pbr(0.88, 0.20));

        // Gas Streetlamps with ornate brass lantern cages + HDR bloom halos
        for &(lx, lz) in &[
            (-3.1, 34.0), (3.1, 34.0), (-3.1, 25.0), (3.1, 25.0),
            (-3.4, 13.5), (3.4, 13.5), (-9.5, 5.8), (9.5, 5.8),
            (-21.0, 0.1), (21.0, 0.1), (-12.8, -8.8), (11.8, -11.8),
            (-3.8, -12.8), (3.8, -12.8), (-5.5, -34.5), (5.5, -34.5),
        ] {
            let y = get_terrain_height(lx, lz, false);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(lx, y + 0.18, lz, 0.42, 0.36, 0.42)).pbr(0.76, 0.34));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(lx, y + 1.9, lz, 0.16, 3.2, 0.16)).pbr(0.76, 0.34));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(lx, y + 3.5, lz, 0.36, 0.12, 0.36)).pbr(0.86, 0.22));
            for c_ang in [0.0_f32, FRAC_PI_2, PI, -FRAC_PI_2] {
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(lx + c_ang.cos() * 0.21, y + 3.82, lz + c_ang.sin() * 0.21, 0.03, 0.56, 0.03)).pbr(0.86, 0.22));
            }
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(lx, y + 3.82, lz, 0.26, 0.34, 0.26)).color(1.0, 0.86, 0.48, 1.0).emissive(1.0, 0.68, 0.22, 2.1).unlit());
            let face_cam = (cam_pos.x - lx).atan2(cam_pos.z - lz);
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(lx, y + 3.82, lz, Quat::from_rotation_y(face_cam), 2.3, 2.3, 1.0)).color(1.0, 0.70, 0.24, 0.36).emissive(1.0, 0.66, 0.20, 0.85).unlit().translucent());
            draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, tr(lx, y + 4.16, lz, 0.56, 0.28, 0.56)).pbr(0.86, 0.24));
        }

        // Sagging overhead catenary brass power cables linking plaza & causeways + hanging fairy bulbs
        for (ci, &(x1, z1, x2, z2, y)) in [
            (-3.1_f32, 34.0_f32, -3.1_f32, 25.0_f32, 5.2_f32),
            (3.1, 34.0, 3.1, 25.0, 5.2),
            (-9.5, 5.8, -17.25, 6.2, 8.2),
            (9.5, 5.8, 17.25, 6.2, 8.2),
        ].iter().enumerate() {
            let span = (x2 - x1).hypot(z2 - z1);
            let yaw = -(z2 - z1).atan2(x2 - x1);
            draws.push(DrawCmd::opaque(MeshId::Catenary, TexId::Brass, trr((x1 + x2) * 0.5, y, (z1 + z2) * 0.5, Quat::from_rotation_y(yaw), span, span * 0.45, 1.0)).pbr(0.84, 0.28));
            for bi in 0..13 {
                let u = 0.08 + (bi as f32 / 12.0) * 0.84;
                let px = x1 + (x2 - x1) * u;
                let pz = z1 + (z2 - z1) * u;
                let lx = u - 0.5;
                let sag_y = 0.14 * (span * 0.45) * (1.0 - 4.0 * lx * lx);
                push_fairy_bulb(&mut draws, Vec3::new(px, y - sag_y - 0.08, pz), ci * 13 + bi, 0.115);
            }
        }

        // Continuous ornamental Victorian brass balustrades on Central Plaza perimeter arcs + fairy lights
        let rail_arcs: &[&[f32]] = &[&[0.68, 0.92, 1.16], &[1.98, 2.22, 2.46]];
        for (ai, arc) in rail_arcs.iter().enumerate() {
            let a_start = arc[0];
            let a_end = arc[arc.len() - 1];
            for bi in 0..13 {
                let ba = a_start + (a_end - a_start) * (bi as f32 / 12.0);
                push_fairy_bulb(&mut draws, Vec3::new(ba.cos() * 13.0, 4.95, ba.sin() * 13.0), ai * 13 + bi + 1, 0.105);
            }
            for (idx, &ang) in arc.iter().enumerate() {
                let bx = ang.cos() * 13.0;
                let bz = ang.sin() * 13.0;
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(bx, 4.5, bz, 0.16, 0.9, 0.16)).pbr(0.76, 0.34));
                draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(bx, 5.02, bz, 0.22, 0.22, 0.22)).pbr(0.86, 0.22));
                if idx + 1 < arc.len() {
                    let a2 = arc[idx + 1];
                    let subs = 3;
                    for sub in 0..subs {
                        let s0 = ang + (a2 - ang) * (sub as f32 / subs as f32);
                        let s1 = ang + (a2 - ang) * ((sub + 1) as f32 / subs as f32);
                        let sx0 = s0.cos() * 13.0;
                        let sz0 = s0.sin() * 13.0;
                        let sx1 = s1.cos() * 13.0;
                        let sz1 = s1.sin() * 13.0;
                        let span = (sx1 - sx0).hypot(sz1 - sz0) + 0.04;
                        let yaw = -(sz1 - sz0).atan2(sx1 - sx0);
                        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr((sx0 + sx1) * 0.5, 4.86, (sz0 + sz1) * 0.5, Quat::from_rotation_y(yaw), span, 0.08, 0.09)).pbr(0.86, 0.22));
                        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr((sx0 + sx1) * 0.5, 4.50, (sz0 + sz1) * 0.5, Quat::from_rotation_y(yaw), span, 0.06, 0.06)).pbr(0.76, 0.36));
                    }
                }
            }
        }

        // Organic Mossy Coastal Boulders (triplanar basalt rock, placed cleanly off walkable paths)
        for &(bx, bz, sx, sy, sz, ry) in &[
            (-9.5_f32, 19.5_f32, 3.8_f32, 2.8_f32, 3.4_f32, 0.4_f32), (9.2, 18.8, 4.2, 2.4, 3.2, 1.2),
            (-14.5, 15.2, 4.5, 3.2, 3.8, 2.1), (15.0, 14.5, 3.9, 2.9, 3.5, 0.8),
            (-7.8, 25.5, 2.8, 2.0, 2.6, 1.7), (7.6, 26.2, 3.0, 2.2, 2.5, 2.5),
            (-12.0, -18.5, 3.4, 2.8, 3.0, 0.3), (12.2, -18.0, 3.2, 2.6, 2.8, 1.9),
            (-36.0, 16.5, 4.6, 3.4, 4.0, 0.9), (36.8, 16.2, 4.8, 3.2, 4.2, 2.2),
            (-42.5, 4.2, 5.2, 3.8, 4.4, 1.1), (42.8, 4.0, 5.0, 3.6, 4.2, 0.5),
            (-11.5, -34.0, 4.2, 3.0, 3.6, 1.5), (11.8, -33.5, 4.0, 2.9, 3.4, 2.7),
            (-6.5, -52.5, 4.8, 3.5, 4.2, 0.6), (7.0, -52.0, 4.6, 3.2, 3.8, 1.8),
            (-28.0, -32.0, 5.4, 4.0, 4.6, 2.0), (26.5, -28.5, 4.8, 3.4, 4.2, 0.2),
        ] {
            let y_c = get_terrain_height(bx, bz, false);
            let r_s = sx.max(sz) * 0.25;
            let y_min = y_c
                .min(get_terrain_height(bx + r_s, bz, false))
                .min(get_terrain_height(bx - r_s, bz, false))
                .min(get_terrain_height(bx, bz + r_s, false))
                .min(get_terrain_height(bx, bz - r_s, false))
                .max(-0.6);
            draws.push(DrawCmd::opaque(MeshId::Boulder, TexId::CliffRock, trr(bx, y_min + sy * 0.16, bz, Quat::from_rotation_y(ry), sx, sy, sz)).uv_scale(0.32).pbr(0.02, 0.88).triplanar());
        }

        // CPU mirrors of shader `tree_wind_world` so star toppers & baubles stay locked to swaying trees
        let tree_wind_world_cpu = |local_pos: Vec3, origin: Vec3, sc: f32, time: f32| -> Vec3 {
            let (wx, wz) = (0.9255_f32, 0.3786_f32);
            let (px, pz) = (-0.3786_f32, 0.9255_f32);
            let tree_ph = origin.x * 0.13 + origin.z * 0.11;
            let gust = 0.58 + 0.34 * (time * 0.85 - tree_ph).sin() + 0.18 * (time * 1.95 - tree_ph * 1.7 + 1.1).sin();
            let h_t = (local_pos.y / 7.2).clamp(0.0, 1.0);
            let r_w = (local_pos.x.hypot(local_pos.z) / 2.6).clamp(0.0, 1.0);
            let trunk_bend = h_t * h_t * 0.15 * gust;
            let trunk_cross = h_t * h_t * 0.055 * (time * 1.35 + tree_ph * 2.1).sin();
            let az = local_pos.z.atan2(local_pos.x);
            let bough_ph = tree_ph * 2.3 + az * 2.0 + local_pos.y * 1.15;
            let bough_lat = r_w * (0.095 * (time * 2.35 + bough_ph).sin() * (0.65 + 0.55 * gust));
            let bough_bob = r_w * (0.075 * (time * 2.65 + bough_ph * 1.2).cos() * (0.60 + 0.55 * gust));
            Vec3::new(
                wx * trunk_bend + px * (trunk_cross + bough_lat),
                bough_bob,
                wz * trunk_bend + pz * (trunk_cross + bough_lat),
            ) * sc
        };
        let tree_tip_wind = |local_y: f32, origin: Vec3, sc: f32, time: f32| -> Vec3 {
            tree_wind_world_cpu(Vec3::new(0.0, local_y, 0.0), origin, sc, time)
        };

        // Photorealistic 14-whorl 3-level branching Coastal Spruce Trees (furrowed bark, cones, ~83K 3D needles, 3-tier LOD!)
        let tree_species: [([f32; 3], f32, f32); 3] = [
            ([0.82, 1.04, 0.86], 0.96, 1.08), // Tall coastal Sitka spruce
            ([0.74, 0.98, 1.06], 1.04, 0.96), // Silvery-blue spruce
            ([0.66, 0.88, 0.72], 1.08, 1.14), // Lush dark Douglas fir
        ];
        for (ti, &(tx, tz, sc)) in [
            (-13.5_f32, 11.5_f32, 1.15_f32), (12.8, 10.2, 1.0), (-26.5, -9.5, 1.25), (26.0, -10.5, 1.1),
            (-36.5, -6.5, 1.3), (38.0, 13.5, 1.2), (-16.0, -32.5, 1.25), (16.5, -31.5, 1.15),
            (-9.5, -49.0, 1.35), (9.8, -48.0, 1.1), (-40.5, 11.5, 1.05), (40.5, -3.5, 1.2),
        ].iter().enumerate() {
            let y = get_terrain_height(tx, tz, false).max(0.2);
            let origin = Vec3::new(tx, y, tz);
            let (sp_col, sp_xz, sp_y) = tree_species[ti % 3];
            let var_j = ((ti as f32 * 1.73).sin()) * 0.04;
            let sc_xz = sc * (sp_xz + var_j);
            let sc_y = sc * (sp_y - var_j * 0.8);
            let gm = trr(tx, y, tz, Quat::from_rotation_y(tx * 0.37), sc_xz, sc_y, sc_xz);
            draws.push(
                DrawCmd::opaque(MeshId::SpruceTrunk, TexId::PineBark, gm)
                    .color(1.0, 1.0, 1.0, 1.0)
                    .pbr(0.0, 0.94)
                    .tree_sway(),
            );
            let foliage_cmd = DrawCmd::opaque(MeshId::SpruceFoliage, TexId::PineFrond, gm)
                .color(sp_col[0], sp_col[1], sp_col[2], 1.0)
                .pbr(0.0, 0.58)
                .foliage();
            let foliage_cmd = if yule_solved {
                foliage_cmd.emissive(0.0, 0.0, 0.0, 1.0 + yule_pat as f32)
            } else {
                foliage_cmd
            };
            draws.push(foliage_cmd);
            let d2 = (origin - cam_pos).length_squared();
            let needle_mesh = if d2 < 19.0 * 19.0 {
                MeshId::SpruceNeedles
            } else if d2 < 42.0 * 42.0 {
                MeshId::SpruceNeedlesMid
            } else {
                MeshId::SpruceNeedlesLo
            };
            let needle_cmd = DrawCmd::opaque(needle_mesh, TexId::White, gm)
                .color(sp_col[0], sp_col[1], sp_col[2], 1.0)
                .needle_hair();
            let needle_cmd = if yule_solved {
                needle_cmd.emissive(0.0, 0.0, 0.0, 1.0 + yule_pat as f32)
            } else {
                needle_cmd
            };
            draws.push(needle_cmd);
            draws.push(
                DrawCmd::opaque(MeshId::TreeLightCord, TexId::White, gm)
                    .color(0.05, 0.16, 0.07, 1.0)
                    .pbr(0.08, 0.72)
                    .no_shadow()
                    .tree_sway(),
            );
            let bulb_cmd = DrawCmd::opaque(MeshId::TreeLightBulbs, TexId::White, gm)
                .light_string(ti as f32 * 1.7);
            let star_p = Vec3::new(tx, y + 7.54 * sc_y, tz) + tree_tip_wind(7.54, origin, sc_xz, t);
            let (bulb_cmd, star_col, star_int, star_sc) = if yule_solved {
                let (sc_col, sc_int) = yule_show_accent(star_p, ti as f32 * 2.3 + 0.5);
                let pulse = ((sc_int - 0.85) / 1.5).clamp(0.0, 1.0);
                (
                    bulb_cmd.emissive(0.0, 0.0, 0.0, -(10.0 + yule_pat as f32)),
                    sc_col,
                    1.65 + pulse * 1.25,
                    1.0 + pulse * 0.14,
                )
            } else if let Some((pulse_count, col_idx)) = state.sentinel_tree_signal(ti) {
                let c = YULE_COLORS[col_idx].1;
                let phase = ti as f32 * 1.7;
                let cycle = ((t + phase * 0.37) / 6.2).rem_euclid(1.0) * 6.2;
                let in_win = if cycle <= pulse_count as f32 * 0.88 { 1.0_f32 } else { 0.0_f32 };
                let p_u = (cycle / 0.88).rem_euclid(1.0);
                let pulse = in_win * (p_u.clamp(0.0, 1.0) * PI).sin().powf(1.8);
                (
                    bulb_cmd.emissive(c[0], c[1], c[2], pulse_count as f32),
                    c,
                    1.55 + pulse * 1.30,
                    1.0 + pulse * 0.16,
                )
            } else {
                (bulb_cmd, [1.0, 0.88, 0.42], 2.4, 1.0)
            };
            draws.push(bulb_cmd);
            draws.push(
                DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(star_p.x, star_p.y, star_p.z, Quat::from_rotation_y(t * 0.9 + ti as f32), 0.46 * sc * star_sc, 0.62 * sc * star_sc, 0.46 * sc * star_sc))
                    .color(star_col[0] * 0.25, star_col[1] * 0.25, star_col[2] * 0.25, 1.0)
                    .emissive(star_col[0], star_col[1], star_col[2], star_int)
                    .unlit(),
            );
        }
        // Low windswept coastal shrubs & heather bushes (placed off walkable paths)
        for &(sx, sz, rad, ht, ry, r_t, g_t, b_t) in &[
            (-8.5_f32, 17.5_f32, 1.9_f32, 0.85_f32, 0.2_f32, 0.76_f32, 0.92_f32, 0.70_f32),
            (8.2, 16.8, 1.7, 0.75, 1.1, 0.82, 0.88, 0.68),
            (-11.2, 14.5, 2.1, 0.95, 2.0, 0.68, 0.84, 0.66),
            (11.6, 13.8, 1.8, 0.82, 0.7, 0.88, 0.76, 0.82), // heather tint
            (-15.5, 11.8, 2.2, 0.98, 1.5, 0.72, 0.88, 0.66),
            (15.2, 11.2, 2.0, 0.88, 2.4, 0.78, 0.90, 0.70),
            (-10.8, 21.8, 1.6, 0.72, 0.5, 0.86, 0.74, 0.78),
            (10.6, 21.2, 1.8, 0.78, 1.9, 0.72, 0.86, 0.65),
            (-13.8, -12.5, 2.0, 0.90, 0.8, 0.70, 0.85, 0.64),
            (13.8, -11.5, 1.9, 0.86, 2.1, 0.82, 0.84, 0.68),
            (-19.5, -10.5, 2.1, 0.92, 1.2, 0.88, 0.72, 0.80),
            (19.2, -9.8, 2.2, 0.95, 0.3, 0.74, 0.88, 0.66),
            (-26.0, 13.5, 2.4, 1.05, 1.7, 0.70, 0.86, 0.65),
            (25.8, 13.2, 2.3, 0.98, 2.8, 0.84, 0.76, 0.78),
            (-32.5, 15.2, 2.0, 0.90, 0.6, 0.72, 0.85, 0.66),
            (33.2, 15.0, 2.2, 0.94, 1.4, 0.78, 0.90, 0.68),
            (-38.0, -3.5, 2.1, 0.88, 2.5, 0.68, 0.84, 0.64),
            (38.5, -5.5, 2.2, 0.95, 0.9, 0.86, 0.74, 0.78),
            (-14.2, -29.8, 2.0, 0.85, 1.8, 0.74, 0.86, 0.66),
            (14.5, -28.8, 1.9, 0.82, 2.7, 0.80, 0.88, 0.70),
            (-9.2, -37.2, 1.8, 0.78, 0.4, 0.72, 0.85, 0.66),
            (9.5, -36.8, 1.9, 0.84, 1.6, 0.86, 0.74, 0.80),
            (-10.5, -45.5, 2.3, 1.02, 2.2, 0.70, 0.84, 0.64),
            (10.8, -45.0, 2.2, 0.96, 1.0, 0.78, 0.90, 0.68),
            (-24.5, -30.5, 2.5, 1.10, 0.1, 0.72, 0.86, 0.64),
            (24.8, -25.8, 2.3, 1.02, 1.3, 0.86, 0.76, 0.80),
        ] {
            let y_c = get_terrain_height(sx, sz, false);
            let r_s = rad * 0.36;
            let y_n = get_terrain_height(sx, sz - r_s, false);
            let y_s = get_terrain_height(sx, sz + r_s, false);
            let y_e = get_terrain_height(sx + r_s, sz, false);
            let y_w = get_terrain_height(sx - r_s, sz, false);
            let y_min = y_c.min(y_n).min(y_s).min(y_e).min(y_w);
            let y_max = y_c.max(y_n).max(y_s).max(y_e).max(y_w);
            // Skip shrubs on steep cliff faces so none ever overhang into empty air
            if y_min < 0.2 || (y_max - y_min) > 0.95 {
                continue;
            }
            draws.push(
                DrawCmd::opaque(MeshId::PineCanopy, TexId::Foliage, trr(sx, y_min + ht * 0.14, sz, Quat::from_rotation_y(ry), rad, ht, rad))
                    .color(r_t * 0.80, g_t * 1.12, b_t * 0.92, 1.0)
                    .uv_scale(2.0)
                    .pbr(0.0, 0.94),
            );
        }
        // Sculpted wind-eroded distant basalt sea-stacks
        for &(rx, rz, rad, ht, ry) in &[
            (-58.0_f32, -32.0_f32, 21.0_f32, 29.0_f32, 0.4_f32),
            (62.0, -26.0, 25.0, 34.0, 1.7),
            (-48.0, 36.0, 16.0, 21.0, 2.5),
            (52.0, 34.0, 19.0, 25.0, 0.9),
            (18.0, -68.0, 28.0, 38.0, 1.2),
            (-26.0, -66.0, 23.0, 31.0, 2.9),
        ] {
            draws.push(DrawCmd::opaque(MeshId::SeaStack, TexId::CliffRock, trr(rx, ht * 0.36 - 3.5, rz, Quat::from_rotation_y(ry), rad, ht, rad * 0.88)).uv_scale(0.12).pbr(0.0, 0.94).triplanar());
        }

        // Journal Lecterns (Page II in Conservatory, Page III in Foundry, Page V in Observatory)
        let lecterns = [
            (0usize, 2.3, 29.0, -0.35),
            (1, 28.4, 8.9, -2.2),
            (2, -28.4, -1.2, 1.05),
            (3, 21.8, -20.8, -0.6),
            (4, -25.2, -18.6, 0.85),
        ];
        for (pid, lx, lz, ry) in lecterns {
            let y = get_terrain_height(lx, lz, false);
            let act = InteractAction::CollectPage(pid);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(lx, y + 0.52, lz, 0.38, 1.05, 0.38)).pbr(0.8, 0.3));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(lx, y + 1.12, lz, Quat::from_rotation_y(ry) * Quat::from_rotation_x(0.42), 0.68, 0.06, 0.52)));
            draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::White, trr(lx, y + 1.17, lz, Quat::from_rotation_y(ry) * Quat::from_rotation_x(0.42), 0.5, 0.02, 0.38)).color(0.96, 0.90, 0.74, 1.0).emissive(1.0, 0.78, 0.4, 0.42), act));
            if !state.collected_pages[pid] {
                draws.push(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(lx, y + 1.56 + (t * 2.6).sin() * 0.1, lz, Quat::from_rotation_y(t * 1.8), 0.18, 0.18, 0.18)).color(1.0, 0.88, 0.54, 1.0).emissive(1.0, 0.85, 0.45, 1.6).unlit());
            }
        }

        // 5. BOILER FOUNDRY (-32, 4.05, 4)
        let f_orig = Vec3::new(-32.0, 4.05, 4.0);
        for i in 0..14 {
            let a = (i as f32 / 14.0) * TAU;
            if a.cos() > 0.72 { continue; }
            let wp = f_orig + Vec3::new(a.cos() * 9.0, 3.2, a.sin() * 9.0);
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brick, trr(wp.x, wp.y, wp.z, Quat::from_rotation_y(-a), 0.95, 6.4, 4.1)).uv_scale(1.5));
            // Recessed glowing amber arched foundry windows on alternating bays
            if i == 3 || i == 5 || i == 9 || i == 11 {
                let win_p = f_orig + Vec3::new(a.cos() * 9.02, 3.7, a.sin() * 9.02);
                let wrot = Quat::from_rotation_y(-a);
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr(win_p.x, win_p.y, win_p.z, wrot, 1.06, 2.35, 1.55)).pbr(0.76, 0.36));
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, trr(win_p.x, win_p.y, win_p.z, wrot, 1.12, 2.02, 1.24)).color(1.0, 0.56, 0.16, 1.0).emissive(1.0, 0.48, 0.10, 1.9 * hearth_flicker).unlit());
                // Iron window mullions
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr(win_p.x, win_p.y, win_p.z, wrot, 1.18, 2.08, 0.08)).pbr(0.76, 0.36));
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr(win_p.x, win_p.y, win_p.z, wrot, 1.18, 0.08, 1.32)).pbr(0.76, 0.36));
            }
        }
        // Stone cornice, riveted brass crown ring & arched cast-iron skylight roof trusses
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Stone, tr(f_orig.x, f_orig.y + 6.45, f_orig.z, 9.05, 3.2, 9.05)).uv_scale(0.35).triplanar());
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(f_orig.x, f_orig.y + 6.72, f_orig.z, 9.12, 1.25, 9.12)).pbr(0.84, 0.26));
        for k in 0..4 {
            let ta = (k as f32 / 4.0) * PI;
            draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Iron, trr(f_orig.x, f_orig.y + 6.55, f_orig.z, Quat::from_rotation_y(ta), 9.0, 5.2, 9.0)).pbr(0.76, 0.34));
        }
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(f_orig.x, f_orig.y + 11.68, f_orig.z, 1.85, 1.25, 1.85)).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(f_orig.x + 8.6, f_orig.y + 3.4, f_orig.z - 2.9, 0.95, 6.8, 0.95)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(f_orig.x + 8.6, f_orig.y + 3.4, f_orig.z + 2.9, 0.95, 6.8, 0.95)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(f_orig.x + 8.6, f_orig.y + 6.2, f_orig.z, 0.46, 0.42, 6.4)).pbr(0.84, 0.25));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(f_orig.x + 8.82, f_orig.y + 6.2, f_orig.z, 0.16, 1.35, 4.92)).pbr(0.72, 0.38));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignFoundry, trr(f_orig.x + 8.94, f_orig.y + 6.2, f_orig.z, Quat::from_rotation_y(FRAC_PI_2), 4.8, 1.25, 1.0)).unlit());
        // Smokestacks & boiler drum (triplanar eliminates vertical UV wrap seams!)
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Copper, tr(f_orig.x - 3.0, f_orig.y + 5.75, f_orig.z - 2.5, 1.5, 11.5, 1.5)).uv_scale(0.42).pbr(0.62, 0.38).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Copper, tr(f_orig.x - 5.0, f_orig.y + 6.1, f_orig.z + 2.5, 1.6, 12.2, 1.6)).uv_scale(0.42).pbr(0.62, 0.38).triplanar());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Copper, trr(f_orig.x - 4.6, f_orig.y + 2.8, f_orig.z, Quat::from_rotation_x(FRAC_PI_2), 4.2, 7.6, 4.2)).uv_scale(0.40).pbr(0.58, 0.42).triplanar());
        // Exposed overhead brass steam pipes lifted above header bar connecting boiler drum to the 3 gauges
        for i in 0..3 {
            let gz = f_orig.z + (i as f32 - 1.0) * 2.5;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(f_orig.x - 4.6, f_orig.y + 5.38, gz, 0.32, 1.02, 0.32)).pbr(0.84, 0.25));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(f_orig.x - 4.6, f_orig.y + 5.85, gz, 0.40, 0.40, 0.40)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(f_orig.x - 2.61, f_orig.y + 5.85, gz, Quat::from_rotation_z(FRAC_PI_2), 0.30, 4.10, 0.30)).pbr(0.84, 0.25));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(f_orig.x - 2.55, f_orig.y + 5.85, gz, Quat::from_rotation_z(FRAC_PI_2), 0.24, 0.90, 0.24)).pbr(0.86, 0.20));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(f_orig.x - 0.62, f_orig.y + 5.26, gz, 0.30, 1.24, 0.30)).pbr(0.84, 0.25));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(f_orig.x - 0.62, f_orig.y + 5.85, gz, 0.38, 0.38, 0.38)).pbr(0.86, 0.22));
        }
        // Spinning brass 4-blade wind-vane / anemometer atop the Foundry skylight ring
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(f_orig.x, f_orig.y + 12.15, f_orig.z, 0.14, 1.1, 0.14)).pbr(0.76, 0.34));
        for b in 0..4 {
            let ba = t * 1.4 + (b as f32) * FRAC_PI_2;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(f_orig.x + ba.cos() * 0.52, f_orig.y + 12.68, f_orig.z + ba.sin() * 0.52, Quat::from_rotation_y(-ba), 1.05, 0.06, 0.08)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(f_orig.x + ba.cos() * 1.05, f_orig.y + 12.68, f_orig.z + ba.sin() * 1.05, 0.22, 0.22, 0.22)).pbr(0.88, 0.20));
        }
        // Boiler drum steam relief whistles continuously venting slender pressurized vertical jets
        for (wi, &wz) in [-1.6_f32, 1.6_f32].iter().enumerate() {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(f_orig.x - 4.6, f_orig.y + 5.25, f_orig.z + wz, 0.18, 0.85, 0.18)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(f_orig.x - 4.6, f_orig.y + 5.72, f_orig.z + wz, 0.22, 0.22, 0.22)).pbr(0.88, 0.20));
            let whistle_pulse = 0.52 + 0.48 * (t * 2.2 + wi as f32 * PI).sin().max(0.0);
            for k in 0..6 {
                let u = ((t * 0.62 + wi as f32 * 0.5 + k as f32 / 6.0) % 1.0).clamp(0.0, 1.0);
                let pos = Vec3::new(f_orig.x - 4.6, f_orig.y + 5.82 + u.powf(0.88) * 3.1, f_orig.z + wz)
                    + wind * (u * u * 1.65);
                let w_sz = 0.34 + u * 1.18;
                let h_sz = 0.78 + u * 1.38;
                let stretch = (1.0 - u) * 0.88;
                let alpha = steam_env(u) * 0.64 * whistle_pulse;
                push_steam_jet(&mut draws, pos, w_sz, h_sz, (Vec3::Y + wind * u * 0.35).normalize(), stretch, [0.97, 0.94, 0.90], alpha, u * 2.4 + wz, u, 61.3 + wi as f32 * 5.2 + k as f32 * 1.7, 1.25);
            }
        }
        // Boiler Foundry Interior Heavy Vertical Boiler Drum Pistons (pump faster when solved!)
        let bp_spd = if state.foundry_solved { 5.8_f32 } else { 2.8_f32 };
        for (bi, &bz) in [f_orig.z - 2.8, f_orig.z + 2.8].iter().enumerate() {
            let bst = (t * bp_spd + bi as f32 * PI).sin();
            let bp_env = 0.55 + 0.45 * (bst * 0.5 + 0.5);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(f_orig.x - 2.65, f_orig.y + 1.85, bz, 0.96, 1.55, 0.96)).pbr(0.76, 0.34));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(f_orig.x - 2.65, f_orig.y + 2.58, bz, 0.50, 0.36, 0.50)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(f_orig.x - 2.65, f_orig.y + 3.05 + bst * 0.45, bz, 0.20, 1.65, 0.20)).pbr(0.88, 0.18));
            for k in 0..5 {
                let p = ((t * 0.88 + bi as f32 * 0.5 + k as f32 / 5.0) % 1.0).clamp(0.0, 1.0);
                let pos = Vec3::new(f_orig.x - 2.65, f_orig.y + 3.55 + p.powf(0.86) * 2.5, bz) + wind * (p * p * 1.4);
                let sz = 0.46 + p * 1.25;
                let alpha = steam_env(p) * 0.62 * bp_env;
                push_steam_puff(&mut draws, pos, sz, [0.99, 0.88, 0.72], alpha, p * 2.8 + k as f32, p, 72.5 + bi as f32 * 6.1 + k as f32 * 1.9, 1.22);
            }
        }
        // Foundry Twin-Cylinder Horizontal Steam Compressor outside south of West Causeway (-24.8, 4.05, 9.5)
        let hc_x = -24.8_f32;
        let hc_z = 9.5_f32;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(hc_x, 4.28, hc_z, 3.5, 0.48, 2.3)).uv_scale(0.6).triplanar());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(hc_x + 1.15, 5.05, hc_z + 0.36, 0.38, 1.12, 0.32)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Brass, trr(hc_x + 1.15, 5.62, hc_z, Quat::from_rotation_z(-t * 3.6), 1.02, 1.02, 0.36)).pbr(0.86, 0.22));
        for (ci, &cz_off) in [-0.52_f32, 0.52_f32].iter().enumerate() {
            let cz = hc_z + cz_off;
            let st = (t * 3.6 + ci as f32 * PI).sin();
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, trr(hc_x - 0.55, 5.62, cz, Quat::from_rotation_z(FRAC_PI_2), 0.76, 1.75, 0.76)).pbr(0.62, 0.36));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(hc_x + 0.30, 5.62, cz, Quat::from_rotation_z(FRAC_PI_2), 0.40, 0.30, 0.40)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(hc_x + 0.55 + st * 0.45, 5.62, cz, Quat::from_rotation_z(FRAC_PI_2), 0.16, 1.35, 0.16)).pbr(0.88, 0.18));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(hc_x - 1.25, 6.12, cz, 0.18, 0.85, 0.18)).pbr(0.86, 0.22));
            for k in 0..10 {
                let p = ((t * 0.74 + ci as f32 * 0.5 + k as f32 / 10.0) % 1.0).clamp(0.0, 1.0);
                let jet_dir = Vec3::new(-1.0, 0.35, 0.0).normalize().lerp((Vec3::Y + wind * 0.75).normalize(), p * 0.82).normalize();
                let pos = Vec3::new(hc_x - 1.25 - p * 1.2, 6.52 + p.powf(0.86) * 2.7, cz) + wind * (p * p * 2.35);
                let w_sz = 0.52 + p * 1.65;
                let h_sz = 0.92 + p * 1.78;
                let stretch = (1.0 - p) * 0.80;
                let alpha = steam_env(p) * 0.44;
                push_steam_jet(&mut draws, pos, w_sz, h_sz, jet_dir, stretch, [0.96, 0.94, 0.90], alpha, p * 2.5 + k as f32, p, 84.0 + ci as f32 * 4.3 + k as f32 * 1.6, 1.22);
            }
        }
        // Foundry Watt Flyball Governor at (-33.4, 4.05, -0.6) spinning faster when solved
        let gx = -33.4_f32;
        let gz_gov = -0.6_f32;
        let gov_rpm = if state.foundry_solved { 6.5_f32 } else { 2.4_f32 };
        let gov_ang = t * gov_rpm;
        let gov_spread = 0.28 + gov_rpm * 0.06;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(gx, f_orig.y + 0.42, gz_gov, 0.95, 0.85, 0.95)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(gx, f_orig.y + 0.92, gz_gov, Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(gov_ang), 0.62, 0.62, 0.26)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(gx, f_orig.y + 1.95, gz_gov, 0.14, 2.25, 0.14)).pbr(0.88, 0.20));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(gx, f_orig.y + 1.75 + gov_spread * 0.55, gz_gov, 0.34, 0.28, 0.34)).pbr(0.86, 0.22));
        for side in [-1.0_f32, 1.0_f32] {
            let gm = Mat4::from_translation(Vec3::new(gx, f_orig.y + 2.95, gz_gov))
                * Mat4::from_rotation_y(gov_ang)
                * Mat4::from_rotation_z(side * gov_spread);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, gm * tr(0.0, -0.58, 0.0, 0.07, 1.18, 0.07)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, gm * tr(0.0, -1.18, 0.0, 0.36, 0.36, 0.36)).pbr(0.88, 0.18));
        }
        // Roaring deep orange-amber coal hearth recessed behind 6 vertical cast-iron grate bars + wide bloom halo
        let flicker = 1.0 + (t * 7.2).sin() * 0.08 + (t * 13.7).cos() * 0.04;
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, tr(f_orig.x - 2.65, f_orig.y + 1.4, f_orig.z, 0.45, 1.78, 2.75)).color(1.0, 0.34, 0.05, 1.0).emissive(1.0, 0.32, 0.04, 2.8 * flicker).unlit());
        // Glowing molten copper slag trough beside the Foundry boiler
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(-33.4, 4.14, 6.8, 2.4, 0.22, 0.72)).pbr(0.78, 0.34).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, tr(-33.4, 4.24, 6.8, 2.15, 0.06, 0.48)).color(1.0, 0.42, 0.06, 1.0).emissive(1.0, 0.36, 0.05, 2.4 * flicker).unlit().no_shadow());
        for gb in 0..6 {
            let gz = f_orig.z - 1.15 + gb as f32 * 0.46;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(f_orig.x - 2.38, f_orig.y + 1.4, gz, 0.09, 1.88, 0.09)).pbr(0.76, 0.36));
        }
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(f_orig.x - 2.05, f_orig.y + 1.4, f_orig.z, Quat::from_rotation_y(FRAC_PI_2), 5.6, 4.0, 1.0)).color(1.0, 0.44, 0.08, 0.42).emissive(1.0, 0.36, 0.06, 1.2 * flicker).unlit().translucent());
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Iron, trr(f_orig.x - 1.5, f_orig.y + 3.6, f_orig.z - 7.2, Quat::from_rotation_z(-t * if state.foundry_solved { 2.6 } else { 0.45 }), 2.8, 2.8, 2.2)).pbr(0.75, 0.38));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(f_orig.x - 0.8, f_orig.y + 4.9, f_orig.z, 1.1, 0.65, 8.8)).pbr(0.72, 0.40));
        // 3 TRUE CIRCULAR brass-bezeled analog pressure gauges + needles
        let gauge_texs = [TexId::GaugeAlpha, TexId::GaugeBeta, TexId::GaugeGamma];
        for i in 0..3 {
            let gz = f_orig.z + (i as f32 - 1.0) * 2.5;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(f_orig.x - 0.6, f_orig.y + 3.7, gz, Quat::from_rotation_z(FRAC_PI_2), 2.06, 0.28, 2.06)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(f_orig.x - 0.42, f_orig.y + 3.7, gz, Quat::from_rotation_z(FRAC_PI_2), 0.96, 0.9, 0.96)).pbr(0.88, 0.20));
            draws.push(DrawCmd::opaque(MeshId::Disc, gauge_texs[i], trr(f_orig.x - 0.43, f_orig.y + 3.7, gz, Quat::from_rotation_y(FRAC_PI_2), 1.84, 1.84, 1.0)).unlit());
            let nrot = Quat::from_rotation_x(self.gauge_angles[i]);
            let needle_base = Mat4::from_translation(Vec3::new(f_orig.x - 0.37, f_orig.y + 3.7, gz)) * Mat4::from_quat(nrot) * tr(0.0, 0.28, 0.0, 0.04, 0.68, 0.07);
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, needle_base).color(0.12, 0.06, 0.03, 1.0));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(f_orig.x - 0.35, f_orig.y + 3.7, gz, 0.16, 0.16, 0.16)).pbr(0.88, 0.20));
            // Glossy curved glass dome cover over analog gauge dial
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(f_orig.x - 0.35, f_orig.y + 3.7, gz, 0.18, 1.82, 1.82)).color(0.88, 0.95, 1.0, 0.11).pbr(0.15, 0.06).translucent());
        }
        // Manifold rack + 4 valves + plaques
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(f_orig.x + 0.35, f_orig.y + 0.62, f_orig.z, 1.4, 1.25, 8.8)).pbr(0.7, 0.45));
        let v_texs = [TexId::ValvePlaque0, TexId::ValvePlaque1, TexId::ValvePlaque2, TexId::ValvePlaque3];
        for i in 0..4 {
            let vz = f_orig.z + (i as f32 - 1.5) * 2.05;
            let act = InteractAction::ToggleValve(i);
            let open = state.foundry_valves[i];
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, trr(f_orig.x + 1.05, f_orig.y + 1.48, vz, Quat::from_rotation_z(FRAC_PI_2), 0.26, 0.55, 0.26)).pbr(0.6, 0.4));
            let w_m = Mat4::from_translation(Vec3::new(f_orig.x + 1.33, f_orig.y + 1.48, vz)) * Mat4::from_quat(Quat::from_rotation_x(self.valve_rot[i]) * Quat::from_rotation_z(FRAC_PI_2));
            draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, w_m * Mat4::from_scale(Vec3::splat(0.44))).pbr(0.86, 0.22), act));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(f_orig.x + 1.0, f_orig.y + 1.9, vz, 0.08, 0.52, 0.08)).pbr(0.75, 0.35));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(f_orig.x + 1.0, f_orig.y + 2.2, vz, 0.28, 0.28, 0.28)).color(if open { 0.23 } else { 0.52 }, if open { 0.92 } else { 0.18 }, if open { 0.64 } else { 0.12 }, 1.0).emissive(if open { 0.23 } else { 0.42 }, if open { 0.92 } else { 0.08 }, if open { 0.64 } else { 0.04 }, if open { 2.1 } else { 0.35 }));
            draws.push(DrawCmd::opaque(MeshId::Plane, v_texs[i], trr(f_orig.x + 1.16, f_orig.y + 0.7, vz, Quat::from_rotation_y(FRAC_PI_2), 1.42, 0.48, 1.0)).unlit());
            if open || state.valve_burst[i] > 0.02 {
                let burst = state.valve_burst[i];
                let count = if open { 5 + if burst > 0.02 { 4 } else { 0 } } else { 4 };
                for k in 0..count {
                    let p = ((t * if burst > 0.02 { 1.45 } else { 0.82 } + i as f32 * 0.29 + k as f32 / count as f32) % 1.0).clamp(0.0, 1.0);
                    let pos = Vec3::new(f_orig.x + 1.0, f_orig.y + 2.34 + p.powf(0.88) * (2.15 + burst * 1.2), vz) + wind * (p * p * 0.95);
                    let w_sz = 0.32 + p * (0.82 + burst * 0.35);
                    let h_sz = 0.68 + p * (0.92 + burst * 0.45);
                    let stretch = (1.0 - p) * 0.85;
                    let alpha = steam_env(p) * (if open { 0.60 } else { 0.56 * burst });
                    push_steam_jet(&mut draws, pos, w_sz, h_sz, (Vec3::Y + wind * p * 0.3).normalize(), stretch, [0.96, 0.94, 0.91], alpha, p * 2.8 + i as f32, p, 96.0 + i as f32 * 3.1 + k as f32 * 1.4, 1.20);
                }
            }
        }
        // Vent Reset lever (with spring-back kick animation)
        let bl_kick = self.bleed_lever_kick;
        let bl_m = Mat4::from_translation(Vec3::new(f_orig.x + 2.4, f_orig.y + 0.92, f_orig.z + 5.2))
            * Mat4::from_rotation_z(-0.35 + bl_kick * 0.82);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(f_orig.x + 2.4, f_orig.y + 0.5, f_orig.z + 5.2, 0.72, 1.0, 0.72)));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, bl_m * tr(0.0, 0.45, 0.0, 0.1, 1.0, 0.1)));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, bl_m * tr(0.0, 0.96, 0.0, 0.28, 0.28, 0.28)).color(0.82, 0.25, 0.18, 1.0), InteractAction::ResetValves));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignVentReset, trr(f_orig.x + 2.86, f_orig.y + 0.62, f_orig.z + 5.2, Quat::from_rotation_y(FRAC_PI_2), 1.18, 0.44, 1.0)).unlit());

        // 6. RESONANCE CONSERVATORY (32, 4.05, 4)
        let c_orig = Vec3::new(32.0, 4.05, 4.0);
        for i in 0..8 {
            let a = (i as f32 / 8.0) * TAU + PI / 8.0;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(c_orig.x + a.cos() * 8.8, c_orig.y + 3.6, c_orig.z + a.sin() * 8.8, 0.72, 7.2, 0.72)).pbr(0.55, 0.42));
            let mid_a = a + PI / 8.0;
            if mid_a.cos() >= -0.65 {
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, trr(c_orig.x + mid_a.cos() * 8.1, c_orig.y + 3.2, c_orig.z + mid_a.sin() * 8.1, Quat::from_rotation_y(-mid_a), 0.16, 6.2, 6.1)).color(0.60, 0.94, 0.83, 0.14).translucent());
            }
            let rib_a = (i as f32 / 8.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Copper, trr(c_orig.x, c_orig.y + 7.05, c_orig.z, Quat::from_rotation_y(rib_a), 8.8, 8.8, 8.8)).pbr(0.55, 0.42));
        }
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Copper, trr(c_orig.x, c_orig.y + 7.05, c_orig.z, Quat::IDENTITY, 8.8, 3.2, 8.8)).pbr(0.55, 0.42));
        // Cupola crown ring & tall brass dome finial seated right at the apex of the 8 vertical dome ribs (y = 7.05 + 8.8 = 15.85)
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(c_orig.x, c_orig.y + 15.72, c_orig.z, 1.35, 1.2, 1.35)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(c_orig.x, c_orig.y + 16.95, c_orig.z, 0.24, 2.5, 0.24)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(c_orig.x, c_orig.y + 18.30, c_orig.z, 0.42, 0.42, 0.42)).pbr(0.88, 0.20));
        push_prism(&mut draws, Vec3::new(c_orig.x, c_orig.y + 10.6, c_orig.z), 1.8, [0.5, 1.0, 0.85], if state.conservatory_solved { 2.2 } else { 0.35 }, t * if state.conservatory_solved { 2.4 } else { 0.6 }, None);
        // Suspended emerald-gold crystal chandelier hung seamlessly from the dome apex
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(c_orig.x, c_orig.y + 11.82, c_orig.z, 0.09, 7.85, 0.09)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(c_orig.x, c_orig.y + 7.9, c_orig.z, 1.65, 0.45, 1.65)).pbr(0.86, 0.22));
        for k in 0..6 {
            let ca = (k as f32 / 6.0) * TAU + t * 0.15;
            draws.push(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(c_orig.x + ca.cos() * 1.65, c_orig.y + 7.65, c_orig.z + ca.sin() * 1.65, Quat::from_rotation_y(ca), 0.30, 0.48, 0.30)).color(0.45, 1.0, 0.78, 1.0).emissive(0.28, 0.92, 0.64, if state.conservatory_solved { 2.2 } else { 1.1 }).unlit());
        }
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(c_orig.x - 8.84, c_orig.y + 6.2, c_orig.z, 0.16, 1.35, 5.32)).pbr(0.72, 0.38));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignConservatory, trr(c_orig.x - 8.95, c_orig.y + 6.2, c_orig.z, Quat::from_rotation_y(-FRAC_PI_2), 5.2, 1.25, 1.0)).unlit());
        // Organ console & 4 pipes with flared brass bells
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(c_orig.x + 2.2, c_orig.y + 0.75, c_orig.z, 2.0, 1.5, 8.6)));
        let p_texs = [TexId::PipePlaque0, TexId::PipePlaque1, TexId::PipePlaque2, TexId::PipePlaque3];
        for i in 0..4 {
            let pz = c_orig.z + (i as f32 - 1.5) * 1.95;
            let h = self.pipe_heights[i];
            let act = InteractAction::CycleOrganPipe(i);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(c_orig.x + 2.6, c_orig.y + 1.5 + h * 0.5, pz, 0.58, h, 0.58)).pbr(0.84, 0.25));
            draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, trr(c_orig.x + 2.6, c_orig.y + 1.5 + h + 0.22, pz, Quat::from_rotation_x(PI), 0.96, 0.58, 0.96)).pbr(0.86, 0.22));
            let glow = if state.conservatory_solved { 1.8 } else { 0.1 + state.organ_pulse[i] * 2.2 };
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::White, tr(c_orig.x + 2.6, c_orig.y + 1.5 + h * 0.6, pz, 0.42, 0.7, 0.42)).color(0.23, 0.88, 0.64, 1.0).emissive(0.23, 0.88, 0.64, glow));
            // Expanding harmonic acoustic ring rising from pulsing pipe mouth
            if state.organ_pulse[i] > 0.04 {
                let prog = (1.0 - (state.organ_pulse[i] / 1.2)).clamp(0.0, 1.0);
                let ring_r = 0.58 + prog * 1.45;
                let ring_y = c_orig.y + 1.5 + h + 0.48 + prog * 1.85;
                let ring_a = (1.0 - prog) * 0.68;
                draws.push(
                    DrawCmd::opaque(MeshId::Torus, TexId::White, tr(c_orig.x + 2.6, ring_y, pz, ring_r, 0.35, ring_r))
                        .color(0.28, 0.96, 0.72, ring_a)
                        .emissive(0.24, 0.94, 0.68, 2.0 * (1.0 - prog))
                        .unlit()
                        .translucent(),
                );
            }
            draws.push(DrawCmd::opaque(MeshId::Plane, p_texs[i], trr(c_orig.x + 1.14, c_orig.y + 1.0, pz, Quat::from_rotation_y(-FRAC_PI_2), 1.15, 0.58, 1.0)).unlit());
            draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(c_orig.x + 1.05, c_orig.y + 1.75, pz, 0.4, 0.4, 0.4)).pbr(0.84, 0.24), act));
        }
        // Relocated Antique Brass Phonograph in Central Clockwork Plaza (facing plaza center)
        let phono_m = Mat4::from_rotation_translation(Quat::from_rotation_y(-0.85), Vec3::new(5.8, 4.05, -2.0));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, phono_m * tr(0.0, 0.58, 0.0, 1.1, 1.15, 1.1)));
        draws.push(hl(DrawCmd::opaque(MeshId::Cone, TexId::Brass, phono_m * trr(-0.2, 1.85, 0.0, Quat::from_rotation_z(2.45), 1.25, 1.25, 1.25)).pbr(0.86, 0.22), InteractAction::PlayPhonograph));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignPhono, phono_m * trr(-0.62, 0.72, 0.0, Quat::from_rotation_y(-FRAC_PI_2), 1.18, 0.44, 1.0)).unlit());
        let phono_active = state.pending_melody.is_some() || state.phono_spin_timer > 0.0;
        let cyl_spin = if phono_active { t * 6.5 } else { 0.0 };
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, phono_m * trr(0.18, 1.24, 0.0, Quat::from_rotation_x(cyl_spin) * Quat::from_rotation_z(FRAC_PI_2), 0.20, 0.42, 0.20)).pbr(0.88, 0.18).no_shadow());
        if phono_active {
            for mi in 0..6 {
                let mp = ((t * 0.65 + mi as f32 / 6.0) % 1.0).clamp(0.0, 1.0);
                let base_w = phono_m.transform_point3(Vec3::new(-0.55, 2.25, 0.0));
                let mpos = base_w + Vec3::new((t * 2.1 + mi as f32 * 1.4).sin() * 0.45 * mp, mp * 2.6, (t * 1.7 + mi as f32 * 1.9).cos() * 0.45 * mp);
                let mfc = (cam_pos.x - mpos.x).atan2(cam_pos.z - mpos.z);
                let ma = (1.0 - mp) * (mp * 5.0).min(1.0);
                draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(mpos.x, mpos.y, mpos.z, Quat::from_rotation_y(mfc), 0.34, 0.34, 1.0)).color(1.0, 0.88, 0.48, 0.62 * ma).emissive(1.0, 0.80, 0.34, 2.2 * ma).unlit().translucent());
            }
        }

        // Sound Organ lever (with spring-back kick animation)
        let ol_m = Mat4::from_translation(Vec3::new(c_orig.x - 0.6, c_orig.y + 0.92, c_orig.z + 4.6))
            * Mat4::from_rotation_z(0.35 - self.organ_lever_kick * 0.82);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(c_orig.x - 0.6, c_orig.y + 0.55, c_orig.z + 4.6, 0.78, 1.1, 0.78)));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, ol_m * tr(0.0, 0.52, 0.0, 0.12, 1.1, 0.12)));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, ol_m * tr(0.0, 1.06, 0.0, 0.32, 0.32, 0.32)).color(0.23, 0.88, 0.64, 1.0).emissive(0.1, 0.65, 0.45, 0.7), InteractAction::TestOrganChord));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignSoundOrgan, trr(c_orig.x - 1.05, c_orig.y + 0.74, c_orig.z + 4.6, Quat::from_rotation_y(-FRAC_PI_2), 1.24, 0.44, 1.0)).unlit());
        // Twin Pumping Concertina Organ Bellows beside console
        for side in [-1.0_f32, 1.0_f32] {
            let bz = c_orig.z + side * 5.1;
            let breath = (t * 1.9 + side).sin() * 0.14;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(c_orig.x + 2.6, c_orig.y + 0.20, bz, 1.45, 0.18, 1.15)).pbr(0.12, 0.72));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(c_orig.x + 2.6, c_orig.y + 0.50 + breath * 0.5, bz, 1.28, 0.44 + breath, 0.98)).color(0.28, 0.20, 0.16, 1.0).pbr(0.1, 0.82));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, trr(c_orig.x + 2.6, c_orig.y + 0.80 + breath, bz, Quat::from_rotation_z(breath * 0.45), 1.48, 0.16, 1.18)).pbr(0.12, 0.72));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, trr(c_orig.x + 2.4, c_orig.y + 0.42, bz - side * 0.65, Quat::from_rotation_x(FRAC_PI_2), 0.22, 0.85, 0.22)).pbr(0.64, 0.36));
        }
        // Twin Tall Brass Harmonic Tuning-Fork Resonators flanking west entrance
        for side in [-1.0_f32, 1.0_f32] {
            let fx = c_orig.x - 5.8;
            let fz = c_orig.z + side * 4.4;
            let vib = if state.conservatory_solved { (t * 34.0 + side).sin() * 0.03 } else { 0.0 };
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(fx, c_orig.y + 0.38, fz, 0.92, 0.76, 0.92)).pbr(0.10, 0.75));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(fx, c_orig.y + 1.05, fz, 0.16, 0.65, 0.16)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(fx, c_orig.y + 1.38, fz, 0.14, 0.14, 0.72)).pbr(0.86, 0.22));
            for pr in [-0.28_f32, 0.28_f32] {
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(fx, c_orig.y + 2.28, fz + pr + vib * pr.signum(), 0.11, 1.75, 0.11)).pbr(0.88, 0.18));
            }
            let fc = (cam_pos.x - fx).atan2(cam_pos.z - fz);
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(fx, c_orig.y + 2.65, fz, Quat::from_rotation_y(fc), 1.65, 1.65, 1.0)).color(0.24, 0.92, 0.66, if state.conservatory_solved { 0.38 } else { 0.16 }).emissive(0.22, 0.90, 0.64, if state.conservatory_solved { 1.4 } else { 0.5 }).unlit().translucent());
        }

        // 7. CELESTIAL OBSERVATORY (-22, 6.55, -22) & LOOKOUT (20, 5.55, -20)
        let o_orig = Vec3::new(-22.0, 6.55, -22.0);
        for i in 0..12 {
            let a = (i as f32 / 12.0) * TAU;
            let diff = ((a - FRAC_PI_4).sin()).atan2((a - FRAC_PI_4).cos()).abs();
            if diff < 0.62 { continue; }
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, trr(o_orig.x + a.cos() * 8.1, o_orig.y + 2.7, o_orig.z + a.sin() * 8.1, Quat::from_rotation_y(-a), 0.85, 5.4, 4.3)));
        }
        // Open dome arch ribs rotating gently when solved
        for i in 0..6 {
            let a = self.dome_rot + (i as f32 / 6.0) * PI;
            draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Copper, trr(o_orig.x, o_orig.y + 5.4, o_orig.z, Quat::from_rotation_y(a), 8.2, 8.2, 8.2)).pbr(0.55, 0.42));
        }
        // Brass refracting telescope tube angled through the dome slit with counterweight & sapphire lens
        let tele_rot = Quat::from_rotation_y(self.dome_rot + 0.45) * Quat::from_rotation_x(-0.62);
        let tele_piv = Vec3::new(o_orig.x, o_orig.y + 7.2, o_orig.z);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(tele_piv.x, tele_piv.y, tele_piv.z, tele_rot * Quat::from_rotation_x(FRAC_PI_2), 0.72, 9.2, 0.72)).pbr(0.86, 0.22));
        let lens_p = tele_piv + tele_rot * Vec3::new(0.0, 0.0, -4.65);
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(lens_p.x, lens_p.y, lens_p.z, 0.68, 0.68, 0.68)).color(0.45, 0.78, 1.0, 1.0).emissive(0.32, 0.68, 1.0, if state.observatory_solved { 2.4 } else { 1.1 }).unlit());
        let cw_p = tele_piv + tele_rot * Vec3::new(0.0, 0.0, 3.8);
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Iron, tr(cw_p.x, cw_p.y, cw_p.z, 1.05, 1.05, 1.05)).pbr(0.76, 0.36));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr(o_orig.x + 5.32, o_orig.y + 5.8, o_orig.z + 5.32, Quat::from_rotation_y(FRAC_PI_4), 4.92, 1.32, 0.16)).pbr(0.72, 0.38));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignObservatory, trr(o_orig.x + 5.4, o_orig.y + 5.8, o_orig.z + 5.4, Quat::from_rotation_y(FRAC_PI_4), 4.8, 1.2, 1.0)).unlit());
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Stone, tr(o_orig.x, o_orig.y + 0.7, o_orig.z, 2.6, 1.4, 2.6)).uv_scale(0.45).triplanar());
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(o_orig.x, o_orig.y + 3.2, o_orig.z, 3.65, 1.6, 3.65)).pbr(0.84, 0.25));
        // Cardinal compass markers facing player billboarded toward camera
        for (tex, ang) in [(TexId::CompassN, 0.0_f32), (TexId::CompassE, FRAC_PI_2), (TexId::CompassS, PI), (TexId::CompassW, -FRAC_PI_2)] {
            let mp = Vec3::new(o_orig.x + ang.sin() * 3.9, o_orig.y + 3.72, o_orig.z - ang.cos() * 3.9);
            let face_cam = (cam_pos.x - mp.x).atan2(cam_pos.z - mp.z);
            draws.push(DrawCmd::opaque(MeshId::Plane, tex, trr(mp.x, mp.y, mp.z, Quat::from_rotation_y(face_cam), 0.92, 0.92, 1.0)).unlit());
        }
        // 3 concentric rotating astrolabe rings with Ruby / Sapphire / Emerald lenses
        let ring_defs = [(3.1_f32, [1.0, 0.42, 0.32]), (2.35, [0.36, 0.70, 1.0]), (1.6, [0.23, 0.88, 0.64])];
        for (i, (rad, col)) in ring_defs.iter().enumerate() {
            let ry = o_orig.y + 3.2 + (i as f32 - 1.0) * 0.18;
            let rot = Quat::from_rotation_y(self.ring_angles[i]);
            draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(o_orig.x, ry, o_orig.z, rot, *rad, 1.2, *rad)).pbr(0.84, 0.25));
            let lp = Vec3::new(o_orig.x, ry, o_orig.z) + rot * Vec3::new(0.0, 0.0, -*rad);
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(lp.x, lp.y, lp.z, 0.64, 0.64, 0.64)).color(col[0], col[1], col[2], 1.0).emissive(col[0], col[1], col[2], 1.4));
        }
        // Core + Starlight beam
        push_prism(&mut draws, Vec3::new(o_orig.x, o_orig.y + 3.2, o_orig.z), 1.3, [0.55, 0.78, 1.0], if state.observatory_solved { 2.2 } else { 0.35 }, t * if state.observatory_solved { 2.5 } else { 0.7 }, None);
        if state.observatory_solved {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::White, tr(o_orig.x, o_orig.y + 8.5, o_orig.z, 1.4, 14.0, 1.4)).color(0.6, 0.85, 1.0, 0.36).emissive(0.6, 0.85, 1.0, 0.9).unlit().translucent());
        }
        // Console + bearing readout + 3 wheels + Align lever
        let con_m = Mat4::from_rotation_translation(Quat::from_rotation_y(FRAC_PI_4), Vec3::new(-18.8, 6.55, -18.8));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, con_m * tr(0.0, 0.6, 0.0, 5.6, 1.2, 1.2)));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::AstrolabeReadout, con_m * tr(0.0, 2.05, 0.25, 4.6, 1.42, 1.0)).unlit());
        for i in 0..3 {
            let wx = (i as f32 - 1.0) * 1.6;
            let col = ring_defs[i].1;
            draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, con_m * trr(wx, 1.1, 0.68, Quat::from_rotation_x(FRAC_PI_2), 0.4, 0.7, 0.4)).pbr(0.84, 0.24), InteractAction::RotateAstrolabe(i)));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, con_m * tr(wx, 1.1, 0.72, 0.28, 0.28, 0.28)).color(col[0], col[1], col[2], 1.0).emissive(col[0], col[1], col[2], 1.0));
        }
        let al_m = con_m * Mat4::from_translation(Vec3::new(2.4, 0.92, 0.25)) * Mat4::from_rotation_x(0.35 + self.align_lever_kick * 0.72);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, al_m * tr(0.0, 0.45, 0.0, 0.1, 0.95, 0.1)));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, al_m * tr(0.0, 0.92, 0.0, 0.3, 0.3, 0.3)).color(0.36, 0.70, 1.0, 1.0).emissive(0.2, 0.55, 1.0, 0.8), InteractAction::AlignAstrolabe));

        // Artificer's Lookout Gazebo (20, 5.55, -20)
        let l_orig = Vec3::new(20.0, 5.55, -20.0);
        for i in 0..6 {
            let a = (i as f32 / 6.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(l_orig.x + a.cos() * 5.2, l_orig.y + 2.1, l_orig.z + a.sin() * 5.2, 0.6, 4.2, 0.6)));
            // Perimeter brass railings leaving segment i=2 open for the SW ramp entrance
            if i != 2 {
                let a2 = ((i + 1) as f32 / 6.0) * TAU;
                let p1 = Vec3::new(l_orig.x + a.cos() * 5.2, l_orig.y, l_orig.z + a.sin() * 5.2);
                let p2 = Vec3::new(l_orig.x + a2.cos() * 5.2, l_orig.y, l_orig.z + a2.sin() * 5.2);
                let span = (p2.x - p1.x).hypot(p2.z - p1.z);
                let yaw = -(p2.z - p1.z).atan2(p2.x - p1.x);
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr((p1.x + p2.x) * 0.5, l_orig.y + 1.05, (p1.z + p2.z) * 0.5, Quat::from_rotation_y(yaw), span, 0.08, 0.10)).pbr(0.86, 0.22));
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, trr((p1.x + p2.x) * 0.5, l_orig.y + 0.58, (p1.z + p2.z) * 0.5, Quat::from_rotation_y(yaw), span, 0.06, 0.07)).pbr(0.76, 0.36));
            }
        }
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, tr(l_orig.x, l_orig.y + 5.4, l_orig.z, 12.0, 2.8, 12.0)).pbr(0.52, 0.45));
        // Spinning brass 4-blade wind-vane / anemometer atop the Lookout Gazebo roof
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(l_orig.x, l_orig.y + 6.95, l_orig.z, 0.12, 0.95, 0.12)).pbr(0.86, 0.22));
        for b in 0..4 {
            let ba = -t * 1.15 + (b as f32) * FRAC_PI_2;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, trr(l_orig.x + ba.cos() * 0.44, l_orig.y + 7.36, l_orig.z + ba.sin() * 0.44, Quat::from_rotation_y(-ba), 0.88, 0.05, 0.07)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(l_orig.x + ba.cos() * 0.88, l_orig.y + 7.36, l_orig.z + ba.sin() * 0.88, 0.19, 0.19, 0.19)).pbr(0.88, 0.20));
        }
        // Hanging warm gazebo lantern under the conical roof
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(l_orig.x, l_orig.y + 3.9, l_orig.z, 0.06, 1.0, 0.06)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(l_orig.x, l_orig.y + 3.35, l_orig.z, 0.32, 0.40, 0.32)).color(1.0, 0.86, 0.48, 1.0).emissive(1.0, 0.72, 0.28, 2.2).unlit());
        let gz_fc = (cam_pos.x - l_orig.x).atan2(cam_pos.z - l_orig.z);
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(l_orig.x, l_orig.y + 3.35, l_orig.z, Quat::from_rotation_y(gz_fc), 2.8, 2.8, 1.0)).color(1.0, 0.72, 0.28, 0.34).emissive(1.0, 0.68, 0.24, 0.8).unlit().translucent());
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(l_orig.x - 1.6, l_orig.y + 0.75, l_orig.z - 1.2, 0.18, 1.5, 0.18)).pbr(0.84, 0.25));
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(l_orig.x - 1.6, l_orig.y + 1.55, l_orig.z - 1.2, Quat::from_rotation_y(FRAC_PI_4) * Quat::from_rotation_x(FRAC_PI_2 - 0.32), 0.22, 1.45, 0.22)).pbr(0.86, 0.22), InteractAction::OpenSpyglass));

        // 8. MASTER IGNITION, DRAWBRIDGE & CHRONO-VAULT SANCTUM
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(0.0, 4.7, -12.6, 2.8, 1.3, 1.2)));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, tr(0.0, 5.37, -12.6, 2.92, 0.12, 1.32)).pbr(0.82, 0.28));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignMaster, tr(0.0, 4.9, -11.98, 2.35, 0.66, 1.0)).unlit());
        for (lit, sx, col) in [
            (state.foundry_solved, -0.9_f32, [1.0, 0.72, 0.3]),
            (state.conservatory_solved, -0.3, [0.23, 0.88, 0.64]),
            (state.observatory_solved, 0.3, [0.36, 0.7, 1.0]),
            (state.chrono_solved, 0.9, [0.76, 0.48, 1.0]),
        ] {
            draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(sx, 5.51, -12.35, 0.30, 0.30, 0.30)).color(col[0], col[1], col[2], 1.0).emissive(col[0], col[1], col[2], if lit { 2.2 } else { 0.1 }));
        }
        let ml_ang = self.master_lever_ang;
        let ml_m = Mat4::from_translation(Vec3::new(0.0, 5.35, -12.85)) * Mat4::from_rotation_x(ml_ang);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, ml_m * tr(0.0, 0.55, 0.0, 0.12, 1.15, 0.12)).pbr(0.84, 0.24));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, ml_m * tr(0.0, 1.15, 0.0, 0.36, 0.36, 0.36)).color(1.0, 0.89, 0.52, 1.0).emissive(1.0, 0.72, 0.28, 0.8), InteractAction::PullMasterIgnition));

        // Drawbridge + Gate Towers + twin rotating brass pulley wheels
        let pulley_spin = if (state.bridge_angle - if state.bridge_lowered { 0.0 } else { 1.32 }).abs() > 0.02 { t * 2.8 } else { t * 0.15 };
        for sx in [-3.9_f32, 3.9] {
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(sx, 8.6, -13.9, 1.5, 9.5, 1.5)));
            draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, trr(sx, 14.2, -13.9, Quat::from_rotation_y(FRAC_PI_4), 2.5, 1.8, 2.5)).pbr(0.52, 0.45));
            let p_dir = if sx < 0.0 { 1.0_f32 } else { -1.0_f32 };
            draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(sx + p_dir * 0.92, 11.4, -13.9, Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(pulley_spin * p_dir), 1.45, 1.45, 0.45)).pbr(0.86, 0.22));
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, trr(sx + p_dir * 0.55, 11.4, -13.9, Quat::from_rotation_z(FRAC_PI_2), 0.24, 0.95, 0.24)).pbr(0.76, 0.34));
        }
        let br_m = Mat4::from_translation(Vec3::new(0.0, 4.02, -13.6)) * Mat4::from_rotation_x(state.bridge_angle);
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, br_m * tr(0.0, -0.1, -10.1, 6.0, 0.44, 20.2)).uv_scale(2.5));
        for sx in [-2.9, 2.9] {
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, br_m * tr(sx, 0.45, -10.1, 0.28, 0.9, 20.2)).pbr(0.82, 0.28));
        }

        // Chrono-Vault Sanctum Temple (0, 4.05, -42)
        let s_orig = Vec3::new(0.0, 4.05, -42.0);
        for i in 0..8 {
            let a = (i as f32 / 8.0) * TAU + PI / 8.0;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(s_orig.x + a.cos() * 8.2, s_orig.y + 4.6, s_orig.z + a.sin() * 8.2, 1.2, 9.2, 1.2)));
            let ra = (i as f32 / 8.0) * TAU;
            draws.push(DrawCmd::opaque(MeshId::TorusHalf, TexId::Brass, trr(s_orig.x, s_orig.y + 9.2, s_orig.z, Quat::from_rotation_y(ra), 8.2, 8.2, 8.2)).pbr(0.84, 0.24));
        }
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(s_orig.x, s_orig.y + 9.2, s_orig.z, 8.2, 3.8, 8.2)).pbr(0.84, 0.25));
        draws.push(DrawCmd::opaque(MeshId::CylinderHi, TexId::Brass, tr(s_orig.x, s_orig.y + 0.3, s_orig.z, 7.2, 0.6, 7.2)).pbr(0.82, 0.28));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(s_orig.x, s_orig.y + 8.2, s_orig.z + 7.49, 4.92, 1.26, 0.16)).pbr(0.72, 0.38));
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SignSanctum, tr(s_orig.x, s_orig.y + 8.2, s_orig.z + 7.6, 4.8, 1.15, 1.0)).unlit());

        // 4 Chrono-Vault Resonator Pedestals & Aether Containment Cage
        let vault_texs = [TexId::VaultSeal0, TexId::VaultSeal1, TexId::VaultSeal2, TexId::VaultSeal3];
        for (slot, &(vx, vz)) in [(-3.6_f32, -38.4_f32), (3.6, -38.4), (-3.6, -45.6), (3.6, -45.6)].iter().enumerate() {
            let sym = state.vault_seals[slot].min(3);
            let col = CONDUIT_SYMBOLS[sym].2;
            let matched = state.vault_unlocked || sym == state.vault_target[slot];
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(vx, s_orig.y + 0.55, vz, 1.05, 1.1, 1.05)).uv_scale(0.5).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(vx, s_orig.y + 1.12, vz, 0.52, 0.38, 0.52)).pbr(0.86, 0.22));
            let face_p = Vec3::new(0.0 - vx, 0.0, -35.0 - vz).normalize_or(Vec3::Z);
            let yaw = face_p.x.atan2(face_p.z);
            draws.push(DrawCmd::opaque(MeshId::Plane, vault_texs[slot], trr(vx + face_p.x * 0.54, s_orig.y + 0.62, vz + face_p.z * 0.54, Quat::from_rotation_y(yaw), 0.78, 0.39, 1.0)).unlit());
            push_prism(
                &mut draws,
                Vec3::new(vx, s_orig.y + 1.72 + (t * 2.2 + slot as f32).sin() * 0.08, vz),
                0.78,
                col,
                if matched && state.vault_unlocked { 2.4 } else { 1.15 },
                t * 1.4 + slot as f32,
                Some(InteractAction::CycleVaultSeal(slot)),
            );
        }

        // Levitating Aetherium Linking Engine Gyroscope
        let es = if state.awakened { 3.8 } else { 0.7 };
        let ey = s_orig.y + 3.5 + (t * if state.awakened { 3.4 } else { 1.4 }).sin() * 0.22;
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Brass, trr(s_orig.x, ey, s_orig.z, Quat::from_rotation_z(t * 0.6 * es), 2.5, 2.5, 1.6)).pbr(0.86, 0.22));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Copper, trr(s_orig.x, ey, s_orig.z, Quat::from_rotation_x(t * 1.1 * es) * Quat::from_rotation_y(t * 0.5 * es), 1.75, 1.75, 1.75)).pbr(0.62, 0.38));
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, trr(s_orig.x, ey, s_orig.z, Quat::from_rotation_y(-t * 1.4 * es), 1.2, 1.2, 1.2)).pbr(0.86, 0.22));
        push_prism(&mut draws, Vec3::new(s_orig.x, ey, s_orig.z), 1.65, [1.0, 0.94, 0.72], if state.awakened { 3.2 } else { 1.5 }, t * 1.6 * es, Some(InteractAction::ActivateLinkingEngine));

        // Linking Engine golden dawn sky-column when awakened
        if state.awakened {
            let rise = (state.awakened_timer / 1.8).clamp(0.0, 1.0);
            let col_h = 40.5 * rise;
            let cone_r = 2.6 + 5.8 * rise;
            draws.push(
                DrawCmd::opaque(MeshId::OpenCone, TexId::White, trr(s_orig.x, s_orig.y + 3.5 + col_h * 0.5, s_orig.z, Quat::from_rotation_x(PI), cone_r, col_h, cone_r))
                    .color(1.0, 0.90, 0.54, 0.24 * rise)
                    .emissive(1.0, 0.82, 0.42, 1.8 * rise)
                    .volumetric(),
            );
            draws.push(
                DrawCmd::opaque(MeshId::Cylinder, TexId::White, tr(s_orig.x, s_orig.y + 3.5 + col_h * 0.5, s_orig.z, 0.75 * rise, col_h, 0.75 * rise))
                    .color(1.0, 0.95, 0.74, 0.48 * rise)
                    .emissive(1.0, 0.88, 0.52, 2.8 * rise)
                    .unlit()
                    .translucent(),
            );
        }

        if !state.vault_unlocked {
            for (r, rx, ry) in [(2.55_f32, t * 0.7, t * 0.35), (2.85, -t * 0.55, t * 0.8), (3.15, t * 0.4, -t * 0.65)] {
                draws.push(
                    DrawCmd::opaque(MeshId::Torus, TexId::White, trr(s_orig.x, ey, s_orig.z, Quat::from_rotation_x(rx) * Quat::from_rotation_y(ry), r, r, r))
                        .color(0.76, 0.48, 1.0, 0.34)
                        .emissive(0.76, 0.48, 1.0, 1.65)
                        .unlit()
                        .translucent(),
                );
            }
            for rib in 0..4 {
                let ra = (rib as f32 / 4.0) * TAU + t * 0.25;
                draws.push(
                    DrawCmd::opaque(MeshId::Cylinder, TexId::White, tr(s_orig.x + ra.cos() * 2.4, ey, s_orig.z + ra.sin() * 2.4, 0.14, 4.2, 0.14))
                        .color(0.88, 0.64, 1.0, 0.22)
                        .emissive(0.78, 0.50, 1.0, 1.4)
                        .unlit()
                        .translucent(),
                );
            }
        }

        // 9. Animated Energy Pulse Orbs gliding piecewise along curved conduit paths
        let f_way = crate::geometry::smooth_polyline(&[
            Vec3::new(-28.0, 4.35, 6.18),
            Vec3::new(-10.2, 4.35, 6.18),
            Vec3::new(-6.8, 4.35, 4.2),
            Vec3::new(-3.2, 4.45, 1.5),
        ], 2);
        let c_way = crate::geometry::smooth_polyline(&[
            Vec3::new(28.0, 4.35, 6.18),
            Vec3::new(10.2, 4.35, 6.18),
            Vec3::new(6.8, 4.35, 4.2),
            Vec3::new(3.2, 4.45, 1.5),
        ], 2);
        let o_way = crate::geometry::smooth_polyline(&[
            Vec3::new(-18.8, 6.85, -18.8),
            Vec3::new(-18.4, 6.68, -14.2),
            Vec3::new(-14.4, 5.42, -10.0),
            Vec3::new(-10.8, 4.35, -6.2),
            Vec3::new(-6.8, 4.32, -4.4),
            Vec3::new(-2.0, 4.45, -2.8),
        ], 2);
        let ch_way: Vec<Vec3> = vec![
            Vec3::new(6.8, 4.55, 8.8),
            Vec3::new(5.8, 4.55, 2.6),
            Vec3::new(2.0, 4.55, -2.8),
        ];
        let conduits_pulse = [
            (state.foundry_solved, f_way.as_slice(), [1.0, 0.72, 0.30]),
            (state.conservatory_solved, c_way.as_slice(), [0.23, 0.88, 0.64]),
            (state.observatory_solved, o_way.as_slice(), [0.36, 0.70, 1.0]),
            (state.chrono_solved, ch_way.as_slice(), [0.76, 0.48, 1.0]),
        ];
        for (lit, pts, col) in conduits_pulse {
            if !lit { continue; }
            let total_len: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
            for k in 0..3 {
                let target_d = ((t * 0.36 + k as f32 * 0.333) % 1.0) * total_len;
                let mut acc = 0.0_f32;
                let mut pos = pts[0];
                for w in pts.windows(2) {
                    let seg = (w[1] - w[0]).length();
                    if acc + seg >= target_d || w[1] == *pts.last().unwrap() {
                        let frac = ((target_d - acc) / seg.max(0.001)).clamp(0.0, 1.0);
                        pos = w[0].lerp(w[1], frac);
                        break;
                    }
                    acc += seg;
                }
                let fc = (cam_pos.x - pos.x).atan2(cam_pos.z - pos.z);
                draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(pos.x, pos.y + 0.14, pos.z, Quat::from_rotation_y(fc), 1.35, 1.35, 1.0)).color(col[0], col[1], col[2], 0.88).emissive(col[0], col[1], col[2], 2.3).unlit().translucent());
            }
        }

        // Ambient golden dusk fireflies / Aether motes + rising Foundry ember sparks
        for i in 0..20 {
            let fi = i as f32;
            let center = if i < 12 { Vec3::new(0.0, 6.2, 0.0) } else { Vec3::new(32.0, 6.6, 4.0) };
            let rad = if i < 12 { 8.5 } else { 6.2 };
            let ang = fi * 1.73 + t * (0.14 + (fi * 0.37).fract() * 0.14);
            let px = center.x + ang.cos() * (rad * (0.45 + 0.55 * (fi * 0.91).sin().abs()));
            let pz = center.z + ang.sin() * (rad * (0.45 + 0.55 * (fi * 0.67).cos().abs()));
            let py = center.y + (t * 0.9 + fi * 2.1).sin() * 1.35;
            let pulse = 0.45 + 0.55 * (t * 2.4 + fi * 1.9).sin().max(0.0);
            let fc = (cam_pos.x - px).atan2(cam_pos.z - pz);
            let col = if i < 12 { [1.0, 0.84, 0.46] } else { [0.38, 0.96, 0.74] };
            draws.push(
                DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(px, py, pz, Quat::from_rotation_y(fc), 0.24, 0.24, 1.0))
                    .color(col[0], col[1], col[2], 0.55 * pulse)
                    .emissive(col[0], col[1], col[2], 2.1 * pulse)
                    .unlit()
                    .translucent(),
            );
        }
        for i in 0..10 {
            let fi = i as f32;
            let p = ((t * 0.42 + fi * 0.10) % 1.0).clamp(0.0, 1.0);
            let sx = if i % 2 == 0 { -35.0 } else { -37.0 };
            let sz = if i % 2 == 0 { 1.5 } else { 6.5 };
            let ex = sx + (t * 1.3 + fi * 2.4).sin() * 1.4 + wind.x * p * 3.8;
            let ez = sz + (t * 1.1 + fi * 1.7).cos() * 1.4 + wind.z * p * 3.8;
            let ey = 16.0 + p * 8.2;
            let alpha = (1.0 - p) * (p * 4.0).min(1.0);
            let fc = (cam_pos.x - ex).atan2(cam_pos.z - ez);
            draws.push(
                DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(ex, ey, ez, Quat::from_rotation_y(fc), 0.22, 0.22, 1.0))
                    .color(1.0, 0.56, 0.18, 0.72 * alpha)
                    .emissive(1.0, 0.50, 0.12, 2.8 * alpha)
                    .unlit()
                    .translucent(),
            );
        }

        // 9b. Giant Tidal Clockwork Waterwheel churning the western cove below the Foundry
        let ww_x = -25.4_f32;
        let ww_y = 1.85_f32;
        let ww_z = 15.8_f32;
        let ww_rot = t * 0.48;
        for sz in [-1.05_f32, 1.05_f32] {
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, tr(ww_x, 1.25, ww_z + sz, 1.55, 5.5, 0.82)).uv_scale(0.6).triplanar());
            draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, trr(ww_x, 4.48, ww_z + sz, Quat::from_rotation_y(FRAC_PI_4), 2.15, 0.95, 1.35)).pbr(0.56, 0.42));
        }
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, trr(ww_x, ww_y, ww_z, Quat::from_rotation_x(FRAC_PI_2), 0.42, 3.2, 0.42)).pbr(0.76, 0.34));
        let ww_m = Mat4::from_translation(Vec3::new(ww_x, ww_y, ww_z)) * Mat4::from_quat(Quat::from_rotation_z(ww_rot));
        draws.push(DrawCmd::opaque(MeshId::Gear16, TexId::Brass, ww_m * Mat4::from_scale(Vec3::new(4.4, 4.4, 0.75))).pbr(0.84, 0.26));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Iron, ww_m * Mat4::from_rotation_x(FRAC_PI_2) * Mat4::from_scale(Vec3::new(2.05, 0.85, 2.05))).pbr(0.76, 0.36));
        for p in 0..8 {
            let pa = (p as f32 / 8.0) * TAU;
            let pr = 2.15_f32;
            let pm = ww_m * trr(pa.cos() * pr, pa.sin() * pr, 0.0, Quat::from_rotation_z(pa), 0.78, 0.14, 1.35);
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, pm).uv_scale(1.2).pbr(0.08, 0.68));
        }
        for k in 0..8 {
            let p = ((t * 0.48 + k as f32 / 8.0) % 1.0).clamp(0.0, 1.0);
            let pos = Vec3::new(ww_x + 0.65 - p * 1.55, 0.25 + p.powf(0.85) * 2.0, ww_z + ((k as f32 - 3.5) * 0.24)) + wind * (p * p * 1.6);
            let sz = 1.05 + p * 1.75;
            let alpha = steam_env(p) * 0.46;
            push_steam_puff(&mut draws, pos, sz, [0.84, 0.92, 0.98], alpha, p * 1.9 + k as f32 * 0.8, p, 112.0 + k as f32 * 2.3, 0.85);
        }

        // 9c. Drifting Victorian Steampunk Dirigible Airship circling the island sky
        let air_a = t * 0.045 + 0.85;
        let air_r = 74.0_f32;
        let air_pos = Vec3::new(air_a.cos() * air_r, 35.5 + (t * 0.4).sin() * 1.4, air_a.sin() * air_r);
        let air_yaw = -air_a; // tangent to circular orbit (+Z forward when a=0 moves -X? Wait: d/da(cos, sin) = (-sin, cos), so yaw = -a aligns +Z with (-sin a, cos a)!)
        let air_m = Mat4::from_rotation_translation(Quat::from_rotation_y(air_yaw), air_pos);
        // Warm antique cream-linen canvas envelope + polished brass nose-cone cap
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, air_m * tr(0.0, 0.0, 0.0, 5.8, 5.4, 16.5)).color(0.95, 0.88, 0.74, 1.0).pbr(0.06, 0.72));
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, air_m * trr(0.0, 0.0, 8.35, Quat::from_rotation_x(FRAC_PI_2), 2.1, 1.4, 2.1)).pbr(0.86, 0.22));
        // 3 structural brass belt rings wrapping the gasbag
        for &(bz, br) in &[(-4.5_f32, 2.55_f32), (0.0, 2.95), (4.5, 2.55)] {
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, air_m * trr(0.0, 0.0, bz, Quat::from_rotation_x(FRAC_PI_2), br, 0.9, br * 0.92)).pbr(0.86, 0.22));
        }
        // Cruciform tail stabilizer fins at rear
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, air_m * tr(0.0, 0.0, -7.2, 5.4, 0.16, 2.8)).pbr(0.18, 0.68));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, air_m * tr(0.0, 0.0, -7.2, 0.16, 4.9, 2.8)).pbr(0.18, 0.68));
        // Suspended mahogany/iron gondola + 4 rigging struts + glowing portholes
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, air_m * tr(0.0, -3.8, 0.4, 1.8, 1.35, 5.4)).pbr(0.14, 0.65));
        for &(rx, rz) in &[(-0.75_f32, -1.6_f32), (0.75, -1.6), (-0.75, 2.1), (0.75, 2.1)] {
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, air_m * tr(rx, -2.55, rz, 0.09, 2.4, 0.09)).pbr(0.76, 0.36));
        }
        for pz in [-1.1_f32, 0.4, 1.9] {
            for px in [-0.92_f32, 0.92] {
                draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, air_m * tr(px, -3.75, pz, 0.28, 0.28, 0.28)).color(1.0, 0.84, 0.42, 1.0).emissive(1.0, 0.72, 0.24, 2.2).unlit());
            }
        }
        // Twin spinning rear brass propellers + warm underside navigation beacon
        for px in [-1.15_f32, 1.15] {
            draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, air_m * trr(px, -3.8, -2.45, Quat::from_rotation_z(t * 8.5 * if px < 0.0 { 1.0 } else { -1.0 }), 0.78, 0.78, 0.28)).pbr(0.86, 0.22));
        }
        let nav_w = (air_m * Vec3::new(0.0, -4.65, 0.4).extend(1.0)).truncate();
        let nav_fc = (cam_pos.x - nav_w.x).atan2(cam_pos.z - nav_w.z);
        let dirigible_reply = state.whistle_timer > 0.2 && state.whistle_timer < 2.3;
        let nav_sz = if dirigible_reply { 8.4 } else { 4.6 };
        let nav_int = if dirigible_reply { 2.8 } else { 1.1 };
        draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(nav_w.x, nav_w.y, nav_w.z, Quat::from_rotation_y(nav_fc), nav_sz, nav_sz, 1.0)).color(1.0, 0.78, 0.34, if dirigible_reply { 0.72 } else { 0.42 }).emissive(1.0, 0.72, 0.28, nav_int).unlit().translucent());
        if dirigible_reply {
            for k in 0..4 {
                let p = ((t * 1.5 + k as f32 * 0.25) % 1.0).clamp(0.0, 1.0);
                let sp = nav_w + Vec3::new(0.0, 0.4 - p * 2.2, 0.0) + wind * (p * 3.0);
                push_steam_puff(&mut draws, sp, 1.4 + p * 3.2, [0.98, 0.94, 0.84], steam_env(p) * 0.58, p * 2.0 + k as f32, p, 188.0 + k as f32, 1.1);
            }
        }

        // 9d. Wheeling Coastal Seabirds (8 gliding birds across 2 thermal flocks)
        for flock in 0..2 {
            let cx = if flock == 0 { 16.0_f32 } else { -24.0_f32 };
            let cz = if flock == 0 { 22.0_f32 } else { -16.0_f32 };
            let base_y = if flock == 0 { 16.5_f32 } else { 21.0_f32 };
            let rad_x = if flock == 0 { 20.0_f32 } else { 26.0_f32 };
            let rad_z = if flock == 0 { 17.0_f32 } else { 22.0_f32 };
            for b in 0..4 {
                let bf = b as f32;
                let phase = bf * 1.57 + flock as f32 * 0.9;
                let spd = 0.26 + bf * 0.02;
                let ang = t * spd + phase;
                let bx = cx + ang.cos() * rad_x;
                let bz = cz + ang.sin() * rad_z;
                let by = base_y + bf * 1.1 + (t * 0.8 + phase).sin() * 0.7;
                let dx = -ang.sin() * rad_x;
                let dz = ang.cos() * rad_z;
                let yaw = dx.atan2(dz);
                let bm = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-0.18), Vec3::new(bx, by, bz));
                let flap = (t * 4.8 + phase * 2.1).sin() * 0.48;
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, bm * tr(0.0, 0.0, 0.0, 0.14, 0.10, 0.52)).color(0.18, 0.20, 0.26, 1.0));
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, bm * Mat4::from_translation(Vec3::new(-0.06, 0.02, 0.0)) * Mat4::from_quat(Quat::from_rotation_z(flap)) * tr(-0.46, 0.0, 0.0, 0.95, 0.04, 0.26)).color(0.22, 0.24, 0.30, 1.0));
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, bm * Mat4::from_translation(Vec3::new(0.06, 0.02, 0.0)) * Mat4::from_quat(Quat::from_rotation_z(-flap)) * tr(0.46, 0.0, 0.0, 0.95, 0.04, 0.26)).color(0.22, 0.24, 0.30, 1.0));
            }
        }

        // 9e. Overhead North Chasm Brass Aerial Cableway & Gliding Steam Messenger Shuttle
        // Anchored directly onto Observatory dome rim & Lookout Gazebo copper roof rim with brass mooring pylons
        let cab_a = Vec3::new(-15.2, 11.4, -19.0);
        let cab_b = Vec3::new(15.8, 10.2, -18.8);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(cab_a.x, cab_a.y - 0.55, cab_a.z, 0.26, 1.4, 0.26)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(cab_a.x, cab_a.y, cab_a.z, 0.38, 0.38, 0.38)).pbr(0.88, 0.20));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(cab_b.x, cab_b.y - 0.45, cab_b.z, 0.26, 1.25, 0.26)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, tr(cab_b.x, cab_b.y, cab_b.z, 0.38, 0.38, 0.38)).pbr(0.88, 0.20));
        let cab_mid = (cab_a + cab_b) * 0.5;
        let cab_dx = cab_b.x - cab_a.x;
        let cab_dz = cab_b.z - cab_a.z;
        let cab_span = cab_dx.hypot(cab_dz);
        let cab_yaw = -cab_dz.atan2(cab_dx);
        let cab_pitch = (cab_b.y - cab_a.y).atan2(cab_span);
        let cab_sag_scale = 10.0_f32;
        let cab_sag = 0.14 * cab_sag_scale;
        draws.push(DrawCmd::opaque(MeshId::Catenary, TexId::Brass, trr(cab_mid.x, cab_mid.y, cab_mid.z, Quat::from_rotation_y(cab_yaw) * Quat::from_rotation_z(cab_pitch), cab_span, cab_sag_scale, 1.0)).pbr(0.86, 0.22));
        let u_sh = match state.ride {
            RideState::Cableway { progress, .. } => progress.clamp(0.0, 1.0),
            _ => 0.5 + 0.40 * (t * 0.22).sin(),
        };
        let x_loc = u_sh - 0.5;
        let sh_base = cab_a.lerp(cab_b, u_sh);
        let sh_pos = Vec3::new(sh_base.x, sh_base.y - cab_sag * (1.0 - 4.0 * x_loc * x_loc), sh_base.z);
        let sh_m = Mat4::from_rotation_translation(Quat::from_rotation_y(cab_yaw), sh_pos);
        // Boarding posts at Observatory & Lookout stations (kept well clear of astrolabe & disembark points)
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(-14.2, 7.25, -17.8, 0.22, 1.4, 0.22)).pbr(0.86, 0.22).no_shadow(), InteractAction::BoardCableway(0)));
        draws.push(hl(DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(-14.2, 8.05, -17.8, 0.24, 0.24, 0.24)).color(0.38, 0.84, 1.0, 1.0).emissive(0.32, 0.78, 1.0, 2.1).unlit().no_shadow(), InteractAction::BoardCableway(0)));
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(13.8, 6.25, -18.2, 0.22, 1.4, 0.22)).pbr(0.86, 0.22).no_shadow(), InteractAction::BoardCableway(1)));
        draws.push(hl(DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(13.8, 7.05, -18.2, 0.24, 0.24, 0.24)).color(0.38, 0.84, 1.0, 1.0).emissive(0.32, 0.78, 1.0, 2.1).unlit().no_shadow(), InteractAction::BoardCableway(1)));
        for tx in [-0.45_f32, 0.45_f32] {
            draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, sh_m * trr(tx, 0.10, 0.0, Quat::from_rotation_z(t * 2.4), 0.34, 0.34, 0.20)).pbr(0.86, 0.22));
        }
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, sh_m * tr(0.0, -0.35, 0.0, 0.92, 0.14, 0.14)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, sh_m * tr(0.0, -0.82, 0.0, 0.10, 0.95, 0.10)).pbr(0.76, 0.34));
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Wood, sh_m * trr(0.0, -1.45, 0.0, Quat::from_rotation_z(FRAC_PI_2), 0.88, 1.85, 0.88)).pbr(0.14, 0.68));
        for bx in [-0.65_f32, 0.65_f32] {
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, sh_m * trr(bx, -1.45, 0.0, Quat::from_rotation_z(FRAC_PI_2), 0.46, 0.32, 0.46)).pbr(0.86, 0.22));
        }
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, sh_m * tr(0.0, -1.98, 0.0, 0.22, 0.22, 0.22)).color(1.0, 0.84, 0.46, 1.0).emissive(1.0, 0.72, 0.24, 2.2).unlit());
        for k in 0..5 {
            let sp = ((t * 0.78 + k as f32 / 5.0) % 1.0).clamp(0.0, 1.0);
            let pos = sh_pos + Vec3::new(0.0, -0.62 + sp.powf(0.86) * 1.65, 0.0) + wind * (sp * sp * 1.55);
            let sz = 0.42 + sp * 1.08;
            let alpha = steam_env(sp) * 0.58;
            push_steam_puff(&mut draws, pos, sz, [0.96, 0.94, 0.91], alpha, sp * 2.6 + k as f32, sp, 128.0 + k as f32 * 1.7, 1.15);
        }

        // 10. Monumental Cohesive Wind-Driven Smokestack Plumes & Golden Aether Motes
        for (i, &(ox, oy, oz)) in [(-35.0_f32, 14.5_f32, 1.5_f32), (-37.0, 15.2, 6.5)].iter().enumerate() {
            for k in 0..34 {
                let p = ((t * 0.11 + i as f32 * 0.37 + k as f32 / 34.0) % 1.0).clamp(0.0, 1.0);
                let sz = 2.15 + p * 6.05;
                let a = steam_env(p) * 0.46;
                let pos = Vec3::new(ox, oy + p.powf(0.84) * 13.0, oz)
                    + wind * (p * p * 8.2)
                    + Vec3::new((t * 0.65 + k as f32 * 0.9 + i as f32).sin() * 0.82 * p, (t * 0.5 + k as f32 * 1.7).sin() * 0.25 * p, (t * 0.55 + k as f32 * 1.3).cos() * 0.92 * p);
                let warm_base = [0.99 - p * 0.11, 0.90 + p * 0.03, 0.80 + p * 0.12];
                push_steam_puff(&mut draws, pos, sz, warm_base, a, p * 3.1 + k as f32 * 0.75, p, 140.0 + i as f32 * 29.0 + k as f32 * 1.9, 1.42);
            }
        }
        for k in 0..28 {
            let kf = k as f32;
            let mx = (kf * 1.73).sin() * 34.0;
            let mz = (kf * 2.41).cos() * 34.0 - 6.0;
            let my = if state.awakened { 4.5 + ((t * 3.0 + kf * 1.7) % 18.0) } else { 6.0 + (kf * 0.9).sin() * 4.5 + (t * 0.8 + kf).sin() * 0.9 };
            let fc = (cam_pos.x - mx).atan2(cam_pos.z - mz);
            let msz = 0.17 + (kf * 3.1).sin().abs() * 0.09;
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(mx, my, mz, Quat::from_rotation_y(fc), msz, msz, 1.0)).color(1.0, 0.80, 0.36, 0.42).emissive(1.0, 0.78, 0.32, 1.35).unlit().translucent());
        }

        // 11. Yule / Christmas Landmark Decorations across the Clockwork Isle
        // Pavilion Entrance Evergreen Holly Wreaths
        push_wreath(&mut draws, Vec3::new(-23.0, 11.55, 4.0), Quat::from_rotation_y(FRAC_PI_2), 0.68, 2);
        push_wreath(&mut draws, Vec3::new(23.1, 11.55, 4.0), Quat::from_rotation_y(-FRAC_PI_2), 0.68, 3);
        push_wreath(&mut draws, Vec3::new(-16.5, 11.1, -16.5), Quat::from_rotation_y(FRAC_PI_4), 0.64, 4);
        push_wreath(&mut draws, Vec3::new(0.0, 10.9, -34.3), Quat::IDENTITY, 0.66, 5);

        // Grand Clockwork Yule Tree in Central Plaza (-8.4, 4.05, -2.4)
        let yt = Vec3::new(-8.4, 4.05, -2.4);
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(yt.x, yt.y + 0.28, yt.z, 2.75, 0.56, 2.75)).uv_scale(0.5).triplanar());
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(yt.x, yt.y + 0.55, yt.z, 1.40, 0.46, 1.40)).pbr(0.86, 0.22));
        let yt_sc = 0.82_f32;
        let yt_base = Vec3::new(yt.x, yt.y + 0.12, yt.z);
        let yt_gm = tr(yt_base.x, yt_base.y, yt_base.z, yt_sc, yt_sc, yt_sc);
        draws.push(
            DrawCmd::opaque(MeshId::SpruceTrunk, TexId::PineBark, yt_gm)
                .color(1.0, 1.0, 1.0, 1.0)
                .pbr(0.0, 0.94)
                .tree_sway(),
        );
        let yt_foliage = DrawCmd::opaque(MeshId::SpruceFoliage, TexId::PineFrond, yt_gm)
            .color(0.84, 1.08, 0.88, 1.0)
            .pbr(0.0, 0.56)
            .foliage();
        let yt_foliage = if yule_solved {
            yt_foliage.emissive(0.0, 0.0, 0.0, 1.0 + yule_pat as f32)
        } else {
            yt_foliage
        };
        draws.push(yt_foliage);
        let yt_d2 = (yt_base - cam_pos).length_squared();
        let yt_needle_mesh = if yt_d2 < 19.0 * 19.0 {
            MeshId::SpruceNeedles
        } else if yt_d2 < 42.0 * 42.0 {
            MeshId::SpruceNeedlesMid
        } else {
            MeshId::SpruceNeedlesLo
        };
        let yt_needles = DrawCmd::opaque(yt_needle_mesh, TexId::White, yt_gm)
            .color(0.84, 1.08, 0.88, 1.0)
            .needle_hair();
        let yt_needles = if yule_solved {
            yt_needles.emissive(0.0, 0.0, 0.0, 1.0 + yule_pat as f32)
        } else {
            yt_needles
        };
        draws.push(yt_needles);
        let bauble_cols: [[f32; 3]; 3] = [
            [0.86, 0.12, 0.14], // Glossy crimson
            [0.95, 0.74, 0.22], // Burnished gold
            [0.82, 0.44, 0.22], // Victorian copper
        ];
        for (wi, &(whorl, count)) in [(0usize, 4u32), (1, 3), (3, 3), (6, 2), (8, 2), (11, 1)].iter().enumerate() {
            let n_boughs = crate::geometry::SPRUCE_WHORLS[whorl].1;
            for oi in 0..count {
                let bi = ((oi * n_boughs) / count + wi as u32) % n_boughs;
                let local_bp = crate::geometry::spruce_bough_point(whorl, bi, 0.88);
                let bp = yt_base + local_bp * yt_sc - Vec3::Y * 0.12 + tree_wind_world_cpu(local_bp, yt_base, yt_sc, t);
                let bc = bauble_cols[(wi * 3 + oi as usize) % 3];
                draws.push(
                    DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(bp.x, bp.y, bp.z, 0.20, 0.20, 0.20))
                        .color(bc[0], bc[1], bc[2], 1.0)
                        .pbr(0.88, 0.16)
                        .no_shadow(),
                );
            }
        }
        draws.push(
            DrawCmd::opaque(MeshId::TreeLightCord, TexId::White, yt_gm)
                .color(0.05, 0.16, 0.07, 1.0)
                .pbr(0.08, 0.72)
                .no_shadow()
                .tree_sway(),
        );
        let yt_bulbs = DrawCmd::opaque(MeshId::TreeLightBulbs, TexId::White, yt_gm)
            .light_string(9.3);
        let yt_bulbs = if yule_solved {
            yt_bulbs.emissive(0.0, 0.0, 0.0, -(10.0 + yule_pat as f32))
        } else {
            yt_bulbs
                .color(
                    state.yule_dials[0] as f32,
                    state.yule_dials[1] as f32,
                    state.yule_dials[2] as f32,
                    state.yule_dials[3] as f32,
                )
                .emissive(0.0, 0.0, 0.0, -2.0)
        };
        draws.push(yt_bulbs);
        // Rotating brass clockwork halo gear + golden star topper (accelerates when solstice harmony awakens!)
        let yt_spin = if yule_solved { 2.4 } else { 1.0 };
        let yt_top = Vec3::new(yt.x, yt.y + 6.38, yt.z) + tree_tip_wind(7.63, yt_base, yt_sc, t);
        let (yt_star_col, yt_star_int) = if yule_solved {
            let (sc_c, sc_i) = yule_show_accent(yt_top, 3.0);
            (sc_c, 2.2 + sc_i * 0.72)
        } else {
            ([1.0, 0.88, 0.42], 2.6)
        };
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(yt_top.x, yt_top.y, yt_top.z, Quat::from_rotation_z(t * 0.7 * yt_spin), 0.72, 0.72, 0.26)).pbr(0.88, 0.20).no_shadow());
        draws.push(
            DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(yt_top.x, yt_top.y, yt_top.z, Quat::from_rotation_y(t * 1.1 * yt_spin), 0.56, 0.72, 0.56))
                .color(yt_star_col[0] * 0.35 + 0.15, yt_star_col[1] * 0.35 + 0.15, yt_star_col[2] * 0.35 + 0.15, 1.0)
                .emissive(yt_star_col[0], yt_star_col[1], yt_star_col[2], yt_star_int)
                .unlit(),
        );
        if yule_solved {
            let beam_h = 18.0_f32;
            draws.push(
                DrawCmd::opaque(MeshId::OpenCone, TexId::White, trr(yt_top.x, yt_top.y + beam_h * 0.5, yt_top.z, Quat::from_rotation_x(PI), 1.9, beam_h, 1.9))
                    .color(yt_star_col[0] * 0.65 + 0.28, yt_star_col[1] * 0.65 + 0.28, yt_star_col[2] * 0.65 + 0.28, 0.16 + 0.04 * (t * 2.2).sin())
                    .emissive(yt_star_col[0], yt_star_col[1], yt_star_col[2], 1.35)
                    .volumetric(),
            );
        }
        // 4 Brass Solstice Prism Pedestals around the planter rim (slot I..IV denoted by 1..4 tiny brass pips)
        for (slot, &ang) in [-0.35_f32, 0.35, 1.05, 1.75].iter().enumerate() {
            let px = yt.x + ang.cos() * 1.52;
            let pz = yt.z + ang.sin() * 1.52;
            let c = YULE_COLORS[state.yule_dials[slot].min(4)].1;
            let out_dir = Vec3::new(ang.cos(), 0.0, ang.sin());
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(px, yt.y + 0.40, pz, 0.22, 0.80, 0.22)).pbr(0.86, 0.22).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(px, yt.y + 0.80, pz, 0.14, 0.26, 0.14)).pbr(0.88, 0.20).no_shadow());
            for pip in 0..=slot {
                let perp = Vec3::new(-out_dir.z, 0.0, out_dir.x);
                let off = (pip as f32 - slot as f32 * 0.5) * 0.06;
                let pp = Vec3::new(px, yt.y + 0.66, pz) + out_dir * 0.12 + perp * off;
                draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::Brass, tr(pp.x, pp.y, pp.z, 0.042, 0.042, 0.042)).pbr(0.90, 0.18).no_shadow());
            }
            let bob = (t * 2.1 + slot as f32 * 1.3).sin() * 0.035;
            let cry_int = if state.yule_solved { 2.15 } else { 1.75 };
            draws.push(
                DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(px, yt.y + 1.04 + bob, pz, Quat::from_rotation_y(t * 1.2 + slot as f32), 0.16, 0.24, 0.16))
                    .color(c[0] * 0.22, c[1] * 0.22, c[2] * 0.22, 1.0)
                    .emissive(c[0], c[1], c[2], cry_int)
                    .unlit(),
            );
        }
        // Clara's Clockwork Keepsake Box (replaces the old (1.42, 1.05) present cleanly)
        let bx = yt.x + 1.48;
        let bz = yt.z + 1.12;
        let bm = Mat4::from_rotation_translation(Quat::from_rotation_y(-0.62), Vec3::new(bx, yt.y, bz));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, bm * tr(0.0, 0.16, 0.0, 0.52, 0.32, 0.40)).color(0.42, 0.20, 0.11, 1.0).pbr(0.08, 0.56).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, bm * tr(0.0, 0.16, 0.205, 0.12, 0.14, 0.03)).pbr(0.88, 0.20).no_shadow());
        let lid_ang = if state.yule_solved { -95.0_f32.to_radians() } else { 0.0 };
        let lid_m = bm * Mat4::from_translation(Vec3::new(0.0, 0.32, -0.20)) * Mat4::from_rotation_x(lid_ang);
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, lid_m * tr(0.0, 0.04, 0.20, 0.54, 0.08, 0.42)).color(0.48, 0.24, 0.13, 1.0).pbr(0.10, 0.52).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, lid_m * tr(0.0, 0.085, 0.20, 0.55, 0.025, 0.06)).pbr(0.88, 0.20).no_shadow());
        if state.yule_solved {
            let p_bob = (t * 2.4).sin() * 0.04;
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::White, bm * trr(0.0, 0.34, 0.0, Quat::from_rotation_x(-FRAC_PI_2), 0.28, 0.20, 1.0)).color(0.92, 0.86, 0.72, 1.0).pbr(0.0, 0.85).no_shadow());
            draws.push(
                DrawCmd::opaque(MeshId::Octahedron, TexId::White, bm * trr(0.0, 0.52 + p_bob, 0.0, Quat::from_rotation_y(t * 2.1), 0.14, 0.20, 0.14))
                    .color(1.0, 0.90, 0.54, 1.0)
                    .emissive(1.0, 0.82, 0.38, 2.2)
                    .unlit(),
            );
        }
        // 4 wrapped Victorian presents around the Yule Tree base
        for (px, pz, sx, sy, sz, ry, col) in [
            (-1.55_f32, 0.95_f32, 0.58_f32, 0.46_f32, 0.52_f32, 0.25_f32, [0.76, 0.12, 0.14]),
            (-1.15, -1.35, 0.64, 0.42, 0.48, -0.40, [0.12, 0.52, 0.28]),
            (1.38, -1.18, 0.62, 0.38, 0.58, -0.18, [0.68, 0.14, 0.22]),
            (-0.12, 1.62, 0.52, 0.40, 0.46, 0.12, [0.16, 0.58, 0.44]),
        ] {
            let pm = Mat4::from_rotation_translation(Quat::from_rotation_y(ry), Vec3::new(yt.x + px, yt.y + sy * 0.5, yt.z + pz));
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, pm * Mat4::from_scale(Vec3::new(sx, sy, sz))).color(col[0], col[1], col[2], 1.0).pbr(0.08, 0.58).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, pm * Mat4::from_scale(Vec3::new(sx + 0.025, sy + 0.025, 0.07))).pbr(0.88, 0.20).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, pm * Mat4::from_scale(Vec3::new(0.07, sy + 0.025, sz + 0.025))).pbr(0.88, 0.20).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, pm * tr(0.0, sy * 0.52, 0.0, 0.13, 0.42, 0.13)).pbr(0.88, 0.20).no_shadow());
        }

        // Steampunk Clockwork Snowman beside the southern harbor approach (5.2, y, 20.6)
        let sm_p = Vec3::new(5.2, get_terrain_height(5.2, 20.6, false), 20.6);
        let sm_m = Mat4::from_rotation_translation(Quat::from_rotation_y(-0.32), sm_p);
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, sm_m * tr(0.0, 0.58, 0.0, 1.70, 1.56, 1.70)).color(0.92, 0.95, 1.0, 1.0).pbr(0.0, 0.74));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, sm_m * tr(0.0, 1.58, 0.0, 1.24, 1.18, 1.24)).color(0.94, 0.96, 1.0, 1.0).pbr(0.0, 0.72));
        draws.push(DrawCmd::opaque(MeshId::Sphere, TexId::White, sm_m * tr(0.0, 2.38, 0.0, 0.88, 0.86, 0.88)).color(0.95, 0.97, 1.0, 1.0).pbr(0.0, 0.70));
        // Crimson scarf + trailing end
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::White, sm_m * tr(0.0, 2.02, 0.0, 0.44, 0.95, 0.44)).color(0.78, 0.10, 0.12, 1.0).pbr(0.04, 0.76).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, sm_m * trr(0.28, 1.78, 0.44, Quat::from_rotation_x(-0.22) * Quat::from_rotation_z(-0.24), 0.18, 0.58, 0.08)).color(0.78, 0.10, 0.12, 1.0).pbr(0.04, 0.76).no_shadow());
        // Carrot nose, dark iron eyes, brass monocle & 3 brass buttons
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::White, sm_m * trr(0.0, 2.38, 0.56, Quat::from_rotation_x(FRAC_PI_2), 0.12, 0.42, 0.12)).color(0.96, 0.42, 0.10, 1.0).pbr(0.0, 0.68).no_shadow());
        for ex in [-0.15_f32, 0.15] {
            draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::Iron, sm_m * tr(ex, 2.50, 0.40, 0.09, 0.09, 0.09)).pbr(0.7, 0.3).no_shadow());
        }
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, sm_m * trr(0.15, 2.50, 0.42, Quat::from_rotation_x(FRAC_PI_2), 0.085, 0.25, 0.085)).pbr(0.88, 0.20).no_shadow());
        for by in [1.34_f32, 1.58, 1.82] {
            draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::Brass, sm_m * tr(0.0, by, 0.60, 0.10, 0.10, 0.10)).pbr(0.88, 0.20).no_shadow());
        }
        // Brass top hat with crimson velvet hatband (interactive tip!)
        let tip_env = if state.snowman_tip_timer > 0.0 {
            let u = 1.0 - (state.snowman_tip_timer / 1.6).clamp(0.0, 1.0);
            (u * PI).sin().powf(0.8)
        } else {
            0.0
        };
        let hat_m = sm_m
            * Mat4::from_translation(Vec3::new(0.0, tip_env * 0.34, 0.0))
            * Mat4::from_rotation_z(-tip_env * 0.38);
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, hat_m * tr(0.0, 2.78, 0.0, 0.92, 0.08, 0.92)).pbr(0.86, 0.22).no_shadow(), InteractAction::TipSnowmanHat));
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, hat_m * tr(0.0, 3.08, 0.0, 0.56, 0.58, 0.56)).pbr(0.86, 0.22).no_shadow(), InteractAction::TipSnowmanHat));
        draws.push(DrawCmd::opaque(MeshId::Torus, TexId::White, hat_m * tr(0.0, 2.86, 0.0, 0.295, 0.52, 0.295)).color(0.78, 0.10, 0.12, 1.0).pbr(0.08, 0.65).no_shadow());

        // Interactive Brass Clockwork Owl perched near the Plaza ascent (-4.2, 4.05, 10.6)
        let owl_pos = Vec3::new(-4.2, 4.05, 10.6);
        let d_owl = (cam_pos.x - owl_pos.x).hypot(cam_pos.z - owl_pos.z);
        let owl_face_yaw = (cam_pos.x - owl_pos.x).atan2(cam_pos.z - owl_pos.z);
        let owl_idle_yaw = 0.45 + (t * 0.72).sin() * 0.48;
        let owl_yaw = if d_owl < 15.0 { owl_face_yaw } else { owl_idle_yaw };
        let owl_react = if state.owl_react_timer > 0.0 {
            (state.owl_react_timer / 1.9).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let wing_flap = owl_react * ((t * 16.0).sin().abs() * 0.68 + 0.16);
        let head_bob = owl_react * (t * 9.0).sin() * 0.06;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(owl_pos.x, owl_pos.y + 0.16, owl_pos.z, 0.66, 0.32, 0.66)).uv_scale(0.6).triplanar().no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(owl_pos.x, owl_pos.y + 0.68, owl_pos.z, 0.14, 0.88, 0.14)).pbr(0.86, 0.22).no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, tr(owl_pos.x, owl_pos.y + 1.12, owl_pos.z, 0.68, 0.08, 0.10)).pbr(0.76, 0.34).no_shadow());
        let owl_m = Mat4::from_rotation_translation(Quat::from_rotation_y(owl_yaw), Vec3::new(owl_pos.x, owl_pos.y + 1.46, owl_pos.z));
        // Copper-brass body & spinning dorsal clockwork gear
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Copper, owl_m * tr(0.0, 0.0, 0.0, 0.50, 0.66, 0.44)).pbr(0.72, 0.30).no_shadow(), InteractAction::InteractClockworkOwl));
        draws.push(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, owl_m * trr(0.0, 0.05, -0.22, Quat::from_rotation_z(t * (1.2 + owl_react * 5.0)), 0.28, 0.28, 0.12)).pbr(0.88, 0.20).no_shadow());
        // Articulated brass wings
        for side in [-1.0_f32, 1.0_f32] {
            let wm = owl_m * Mat4::from_translation(Vec3::new(side * 0.22, 0.10, 0.0)) * Mat4::from_rotation_z(side * (0.14 + wing_flap));
            draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::Brass, wm * tr(side * 0.10, -0.06, -0.02, 0.16, 0.42, 0.30)).pbr(0.86, 0.22).no_shadow(), InteractAction::InteractClockworkOwl));
        }
        // Rotating tufted head, hooked beak & glowing amber (or Solstice) lens eyes
        let head_m = owl_m * Mat4::from_translation(Vec3::new(0.0, 0.42 + head_bob, 0.0));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::Brass, head_m * tr(0.0, 0.0, 0.0, 0.44, 0.38, 0.40)).pbr(0.88, 0.20).no_shadow(), InteractAction::InteractClockworkOwl));
        draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Brass, head_m * trr(0.0, -0.02, 0.22, Quat::from_rotation_x(FRAC_PI_2 + 0.25), 0.10, 0.18, 0.10)).pbr(0.86, 0.22).no_shadow());
        let blink = if (t * 0.8).sin() > 0.96 && owl_react <= 0.0 { 0.22 } else { 1.0 };
        let (eye_col, eye_int) = if yule_solved {
            let (ec, ei) = yule_show_accent(owl_pos, 1.2);
            (ec, 1.4 + ei * 0.55)
        } else {
            ([1.0, 0.78, 0.26], 1.8 + owl_react * 1.1)
        };
        for side in [-1.0_f32, 1.0_f32] {
            draws.push(DrawCmd::opaque(MeshId::Cone, TexId::Copper, head_m * trr(side * 0.15, 0.22, 0.02, Quat::from_rotation_z(-side * 0.35), 0.12, 0.20, 0.10)).pbr(0.76, 0.28).no_shadow());
            draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::White, head_m * tr(side * 0.11, 0.04, 0.18, 0.11, 0.11 * blink, 0.08)).color(eye_col[0] * 0.3, eye_col[1] * 0.3, eye_col[2] * 0.3, 1.0).emissive(eye_col[0], eye_col[1], eye_col[2], eye_int).unlit().no_shadow());
        }

        // Floating Victorian Sky Lanterns rising over the outer harbor as conduits awaken
        let n_lanterns = (state.conduits_lit_count() * 2 + usize::from(yule_solved) * 2).min(10);
        for li in 0..n_lanterns {
            let lf = li as f32;
            let p = ((t * 0.035 + lf * 0.137) % 1.0).clamp(0.0, 1.0);
            let ang = lf * 2.39996 + t * 0.018 + (t * 0.35 + lf).sin() * 0.06;
            let rad = 44.0 + (lf * 3.7).sin().abs() * 20.0;
            let lx = ang.cos() * rad;
            let lz = ang.sin() * rad;
            let ly = 2.0 + p * 34.0;
            let fade = (p / 0.10).min(1.0) * ((1.0 - p) / 0.16).clamp(0.0, 1.0);
            let fc = (cam_pos.x - lx).atan2(cam_pos.z - lz);
            draws.push(
                DrawCmd::opaque(MeshId::Cylinder, TexId::White, tr(lx, ly, lz, 0.56, 0.78, 0.56))
                    .color(1.0, 0.72, 0.32, fade)
                    .emissive(1.0, 0.62, 0.22, 1.85 * fade)
                    .unlit()
                    .no_shadow(),
            );
            draws.push(
                DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(lx, ly, lz, Quat::from_rotation_y(fc), 2.8, 2.8, 1.0))
                    .color(1.0, 0.74, 0.34, 0.38 * fade)
                    .emissive(1.0, 0.64, 0.24, 1.0 * fade)
                    .unlit()
                    .translucent(),
            );
        }

        // Five Lost Gilded Clockwork Relics across the outer corners of the isle
        for (ri, &(_, _, [rx, rz])) in RELIC_META.iter().enumerate() {
            if state.collected_relics[ri] {
                continue;
            }
            let ry = get_terrain_height(rx, rz, false);
            let act = InteractAction::CollectRelic(ri);
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(rx, ry + 0.14, rz, 0.68, 0.28, 0.68)).uv_scale(0.6).triplanar().no_shadow());
            draws.push(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(rx, ry + 0.30, rz, 0.36, 0.22, 0.36)).pbr(0.88, 0.18).no_shadow());
            let r_bob = (t * 2.4 + ri as f32 * 1.1).sin() * 0.10;
            let ry_orb = ry + 0.96 + r_bob;
            draws.push(hl(DrawCmd::opaque(MeshId::Gear12, TexId::Brass, trr(rx, ry_orb, rz, Quat::from_rotation_y(t * 1.6 + ri as f32) * Quat::from_rotation_x(0.35), 0.56, 0.56, 0.24)).pbr(0.92, 0.14).no_shadow(), act));
            draws.push(hl(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(rx, ry_orb, rz, Quat::from_rotation_y(-t * 2.2), 0.26, 0.26, 0.26)).color(1.0, 0.94, 0.68, 1.0).emissive(1.0, 0.84, 0.34, 2.5).unlit().no_shadow(), act));
            let rfc = (cam_pos.x - rx).atan2(cam_pos.z - rz);
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(rx, ry_orb, rz, Quat::from_rotation_y(rfc), 1.45, 1.45, 1.0)).color(1.0, 0.84, 0.38, 0.36).emissive(1.0, 0.78, 0.28, 1.15).unlit().translucent());
        }

        // Brass Sky Mortar (Solstice Fireworks Launcher) mirroring the Owl on the Plaza ascent (3.8, 4.05, 10.6)
        let mo_p = Vec3::new(3.8, 4.05, 10.6);
        let mo_armed = state.relics_found_count() == 5 || state.awakened;
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(mo_p.x, mo_p.y + 0.18, mo_p.z, 0.92, 0.36, 0.92)).uv_scale(0.6).triplanar().no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, trr(mo_p.x, mo_p.y + 0.92, mo_p.z, Quat::from_rotation_x(-0.22), 0.48, 1.25, 0.48)).pbr(0.72, 0.28).no_shadow(), InteractAction::LaunchSolsticeFireworks));
        draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(mo_p.x, mo_p.y + 1.48, mo_p.z - 0.12, Quat::from_rotation_x(-0.22), 0.28, 0.32, 0.28)).pbr(0.88, 0.18).no_shadow(), InteractAction::LaunchSolsticeFireworks));
        // 5 relic socket gems wrapping the mortar base
        for gi in 0..5 {
            let ga = (gi as f32 / 5.0) * TAU;
            let lit = state.collected_relics[gi] || state.awakened;
            let gp = Vec3::new(mo_p.x + ga.cos() * 0.48, mo_p.y + 0.42, mo_p.z + ga.sin() * 0.48);
            draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(gp.x, gp.y, gp.z, 0.085, 0.085, 0.085))
                .color(if lit { 1.0 } else { 0.24 }, if lit { 0.86 } else { 0.20 }, if lit { 0.32 } else { 0.16 }, 1.0)
                .emissive(1.0, 0.80, 0.28, if lit { 2.4 } else { 0.1 })
                .unlit()
                .no_shadow());
        }
        if mo_armed {
            let mfc = (cam_pos.x - mo_p.x).atan2(cam_pos.z - mo_p.z);
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(mo_p.x, mo_p.y + 1.56, mo_p.z - 0.14, Quat::from_rotation_y(mfc), 1.0, 1.0, 1.0)).color(1.0, 0.86, 0.42, 0.36).emissive(1.0, 0.76, 0.28, 1.2).unlit().translucent());
        }

        // Celestial Solstice Fireworks blooming high above the Grand Orrery!
        let fw_active = state.fireworks_timer > 0.0 || (state.awakened && state.awakened_timer < 10.0);
        if fw_active {
            let fw_t = if state.fireworks_timer > 0.0 {
                7.5 - state.fireworks_timer
            } else {
                state.awakened_timer
            };
            let bursts: [([f32; 3], Vec3, f32); 3] = [
                ([1.0, 0.84, 0.28], Vec3::new(-3.2, 26.5, -2.5), 0.0),
                ([0.22, 0.96, 0.72], Vec3::new(5.6, 29.2, -5.2), 0.85),
                ([1.0, 0.28, 0.42], Vec3::new(-0.8, 31.0, 4.4), 1.65),
            ];
            for (bi, &(col, center, delay)) in bursts.iter().enumerate() {
                let age = ((fw_t - delay + state.fireworks_seed * 0.13) % 3.2).max(0.0);
                if age < 0.05 || age > 2.35 {
                    continue;
                }
                let u = (age / 2.35).clamp(0.0, 1.0);
                let radius = (1.0 - (1.0 - u).powi(3)) * 6.4;
                let droop = u * u * 2.8;
                let alpha = (1.0 - u).powf(1.3);
                for si in 0..16 {
                    let phi = (si as f32 * 2.39996) + bi as f32;
                    let cy = 1.0 - (si as f32 / 7.5) * 1.0;
                    let ry = (1.0 - cy * cy).max(0.0).sqrt();
                    let dir = Vec3::new(phi.cos() * ry, cy, phi.sin() * ry);
                    let sp = center + dir * radius - Vec3::Y * droop;
                    let tw = 0.72 + 0.28 * (t * 14.0 + si as f32 * 2.1).sin();
                    draws.push(
                        DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(sp.x, sp.y, sp.z, 0.34, 0.34, 0.34))
                            .color(col[0] * 0.4 + 0.6, col[1] * 0.4 + 0.6, col[2] * 0.4 + 0.6, alpha)
                            .emissive(col[0], col[1], col[2], 3.0 * alpha * tw)
                            .unlit()
                            .no_shadow(),
                    );
                }
            }
        }

        // Camera-wrapped 3D Falling Snowfield (1 single draw call for 750 snowflakes!)
        // Miniature Clockwork Yule Train looping on brass rail ring around Grand Yule Tree
        let tr_c = Vec3::new(-8.4, 4.10, -2.4);
        let tr_r = 2.25_f32;
        draws.push(DrawCmd::opaque(MeshId::TorusHi, TexId::Brass, tr(tr_c.x, tr_c.y + 0.04, tr_c.z, tr_r, 0.14, tr_r)).pbr(0.86, 0.22).no_shadow());
        for car in 0..3 {
            let ang = state.train_angle - car as f32 * 0.34;
            let cx = tr_c.x + ang.cos() * tr_r;
            let cz = tr_c.z + ang.sin() * tr_r;
            let cyaw = -ang;
            let cm = Mat4::from_rotation_translation(Quat::from_rotation_y(cyaw), Vec3::new(cx, tr_c.y + 0.22, cz));
            if car == 0 {
                // Copper locomotive boiler + brass funnel + headlamp + puffing miniature steam
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Iron, cm * tr(0.0, -0.06, 0.0, 0.34, 0.16, 0.62)).pbr(0.78, 0.32).no_shadow());
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, cm * trr(0.0, 0.14, 0.08, Quat::from_rotation_x(FRAC_PI_2), 0.28, 0.44, 0.28)).pbr(0.72, 0.28).no_shadow());
                draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, cm * tr(0.0, 0.32, 0.22, 0.10, 0.26, 0.10)).pbr(0.88, 0.18).no_shadow());
                draws.push(DrawCmd::opaque(MeshId::SphereLo, TexId::White, cm * tr(0.0, 0.14, 0.32, 0.10, 0.10, 0.10)).color(1.0, 0.88, 0.50, 1.0).emissive(1.0, 0.82, 0.40, 2.4).unlit().no_shadow());
                if state.train_speed_mode > 0 {
                    for k in 0..3 {
                        let sp = ((t * 1.3 + k as f32 * 0.33) % 1.0).clamp(0.0, 1.0);
                        let wpos = cm.transform_point3(Vec3::new(0.0, 0.46, 0.22)) + Vec3::Y * (sp * 1.15);
                        push_steam_puff(&mut draws, wpos, 0.20 + sp * 0.48, [0.98, 0.96, 0.94], steam_env(sp) * 0.52, sp * 2.0 + k as f32, sp, 211.0 + k as f32, 1.0);
                    }
                }
            } else if car == 1 {
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, cm * tr(0.0, 0.06, 0.0, 0.32, 0.26, 0.48)).color(0.26, 0.18, 0.12, 1.0).no_shadow());
            } else {
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::White, cm * tr(0.0, 0.10, 0.0, 0.34, 0.34, 0.52)).color(0.76, 0.12, 0.14, 1.0).no_shadow());
                draws.push(DrawCmd::opaque(MeshId::Box, TexId::Brass, cm * tr(0.0, 0.29, 0.0, 0.38, 0.05, 0.56)).pbr(0.86, 0.22).no_shadow());
            }
        }
        // Track switch lever beside Yule Tree rail
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Iron, tr(-6.0, 4.30, -2.4, 0.30, 0.50, 0.30)).pbr(0.76, 0.34).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::SphereLo, TexId::Brass, tr(-6.0, 4.78, -2.4, 0.20, 0.20, 0.20)).color(1.0, 0.86, 0.42, 1.0).emissive(1.0, 0.72, 0.24, 1.1).unlit().no_shadow(), InteractAction::ToggleYuleTrain));

        // Brass Weather-Machine (-9.2, 4.05, -6.2)
        let wm_col = match state.weather {
            WeatherMode::Twilight => [0.58, 0.72, 1.0],
            WeatherMode::Blizzard => [0.68, 0.94, 1.0],
            WeatherMode::AuroraSurge => [0.16, 0.96, 0.68],
            WeatherMode::GoldenMist => [1.0, 0.80, 0.34],
        };
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(-9.2, 4.38, -6.2, 0.88, 0.66, 0.88)).uv_scale(0.6).triplanar().no_shadow());
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(-9.2, 5.10, -6.2, 0.26, 0.95, 0.26)).pbr(0.86, 0.22).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, trr(-9.2, 5.65, -6.2, Quat::from_rotation_y(t * 0.9) * Quat::from_rotation_x(FRAC_PI_2), 0.46, 0.30, 0.46)).pbr(0.88, 0.18).no_shadow(), InteractAction::CycleWeather));
        draws.push(hl(DrawCmd::opaque(MeshId::Sphere, TexId::White, tr(-9.2, 5.65, -6.2, 0.50, 0.50, 0.50)).color(wm_col[0] * 0.4 + 0.2, wm_col[1] * 0.4 + 0.2, wm_col[2] * 0.4 + 0.2, 1.0).emissive(wm_col[0], wm_col[1], wm_col[2], 2.2).unlit().no_shadow(), InteractAction::CycleWeather));

        // Pneumatic Brass Message-Tube Station (9.4, 4.05, -5.8) + zipping message capsule
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Stone, tr(9.4, 4.38, -5.8, 0.88, 0.66, 0.88)).uv_scale(0.6).triplanar().no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Copper, tr(9.4, 5.65, -5.8, 0.36, 2.2, 0.36)).pbr(0.72, 0.28).no_shadow(), InteractAction::FirePneumaticTube));
        draws.push(hl(DrawCmd::opaque(MeshId::Torus, TexId::Brass, tr(9.4, 6.72, -5.8, 0.26, 0.36, 0.26)).pbr(0.88, 0.18).no_shadow(), InteractAction::FirePneumaticTube));
        if state.pneumatic_timer > 0.0 {
            let pu = ((3.6 - state.pneumatic_timer) / 3.6).clamp(0.0, 1.0);
            let p_start = Vec3::new(9.4, 6.8, -5.8);
            let p_mid = Vec3::new(14.0, 11.2, 0.5);
            let p_end = Vec3::new(28.0, 7.6, 4.0);
            let cap_p = (1.0 - pu) * (1.0 - pu) * p_start + 2.0 * (1.0 - pu) * pu * p_mid + pu * pu * p_end;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::White, tr(cap_p.x, cap_p.y, cap_p.z, 0.34, 0.64, 0.34)).color(1.0, 0.90, 0.52, 1.0).emissive(1.0, 0.82, 0.34, 3.0).unlit().no_shadow());
            let cfc = (cam_pos.x - cap_p.x).atan2(cam_pos.z - cap_p.z);
            draws.push(DrawCmd::opaque(MeshId::Plane, TexId::SoftPuff, trr(cap_p.x, cap_p.y, cap_p.z, Quat::from_rotation_y(cfc), 2.2, 2.2, 1.0)).color(1.0, 0.84, 0.42, 0.55).emissive(1.0, 0.78, 0.30, 1.8).unlit().translucent());
        }

        // Hidden Tidepool Sea-Cave Grotto SE of Lighthouse Terrace (20.8, 0.95, 35.8)
        for step in 0..5 {
            let su = step as f32 / 4.0;
            let sx = 16.6 + su * 2.8;
            let sz = 30.8 + su * 3.2;
            let sy = 2.6 - su * 1.65;
            draws.push(DrawCmd::opaque(MeshId::Box, TexId::Stone, trr(sx, sy - 0.14, sz, Quat::from_rotation_y(-0.82), 1.9, 0.32, 0.85)).uv_scale(0.8).triplanar().no_shadow());
        }
        // Vaulted basalt sea-cave arch & glowing bioluminescent tidepool crystals
        for &(bx, by, bz, sx, sy, sz, ry) in &[
            (23.0_f32, 2.4_f32, 34.4_f32, 2.6_f32, 3.4_f32, 2.8_f32, 0.4_f32),
            (23.2, 2.5, 37.6, 2.8, 3.6, 2.6, 1.8),
            (20.6, 2.3, 39.2, 3.2, 3.2, 2.4, 2.4),
            (18.0, 2.2, 37.2, 2.4, 3.0, 2.5, 0.9),
            (21.4, 4.3, 36.2, 5.4, 1.8, 4.8, 0.6),
        ] {
            draws.push(DrawCmd::opaque(MeshId::Boulder, TexId::CliffRock, trr(bx, by, bz, Quat::from_rotation_y(ry), sx, sy, sz)).uv_scale(0.32).triplanar().no_shadow());
        }
        for (ci, &(cx, cy, cz, h)) in [
            (22.2_f32, 1.25_f32, 34.8_f32, 0.72_f32),
            (22.8, 1.18, 37.8, 0.84),
            (20.4, 1.22, 38.2, 0.68),
            (18.8, 1.15, 36.4, 0.56),
            (21.5, 3.55, 35.8, 0.52),
            (20.2, 3.50, 36.8, 0.48),
        ].iter().enumerate() {
            let pulse = 0.76 + 0.24 * (t * 1.9 + ci as f32 * 1.3).sin();
            draws.push(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(cx, cy, cz, Quat::from_rotation_y(ci as f32), 0.24, h, 0.24)).color(0.18, 0.96, 0.88, 1.0).emissive(0.12, 0.92, 0.82, 2.4 * pulse).unlit().no_shadow());
        }
        // Page VIII lectern & Sunken Brass Music Box inside Sea-Cave Grotto
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(22.6, 1.45, 36.2, 0.36, 1.0, 0.36)).pbr(0.84, 0.26).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::White, trr(22.6, 2.02, 36.2, Quat::from_rotation_y(-2.1) * Quat::from_rotation_x(0.42), 0.48, 0.03, 0.36)).color(0.96, 0.90, 0.74, 1.0).emissive(0.4, 0.94, 0.86, 0.85), InteractAction::CollectPage(7)));
        draws.push(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(19.6, 1.32, 37.4, 0.68, 0.52, 0.52)).color(0.38, 0.22, 0.14, 1.0).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, trr(19.6, 1.66, 37.4, Quat::from_rotation_z(FRAC_PI_2), 0.24, 0.42, 0.24)).pbr(0.88, 0.18).no_shadow(), InteractAction::PlayGrottoMusicBox));

        // Frosty Snowball Pile (2.6, y, 20.6) + In-flight snowballs + Ocean splash ring
        let sb_y = get_terrain_height(2.6, 20.6, false);
        for &(ox, oy, oz, r) in &[(0.0_f32, 0.16_f32, 0.0_f32, 0.30_f32), (-0.22, 0.12, 0.16, 0.24), (0.20, 0.12, 0.14, 0.24), (0.04, 0.32, 0.08, 0.22)] {
            draws.push(hl(DrawCmd::opaque(MeshId::SphereLo, TexId::White, tr(2.6 + ox, sb_y + oy, 20.6 + oz, r, r, r)).color(0.92, 0.96, 1.0, 1.0).pbr(0.0, 0.72).no_shadow(), InteractAction::ThrowSnowball));
        }
        // In-flight snowballs, surface splatter decals, burst puffs & ocean splash ring
        crate::realm::push_snowball_fx_draws(&mut draws, state, [0.95, 0.98, 1.0]);

        // Conservatory Harmonic Timbre Stop + Plaza Phonograph Wax Cylinder Rack
        draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(31.4, 4.60, -0.4, 0.28, 1.05, 0.28)).pbr(0.86, 0.22).no_shadow());
        draws.push(hl(DrawCmd::opaque(MeshId::Octahedron, TexId::White, trr(31.4, 5.26, -0.4, Quat::from_rotation_y(t * 1.4), 0.28, 0.36, 0.28)).color(0.26, 0.94, 0.72, 1.0).emissive(0.22, 0.90, 0.66, 1.9).unlit().no_shadow(), InteractAction::CycleOrganTimbre));
        draws.push(hl(DrawCmd::opaque(MeshId::Box, TexId::Wood, tr(5.8, 4.92, -1.25, 0.68, 0.22, 0.36)).color(0.38, 0.22, 0.14, 1.0).no_shadow(), InteractAction::CyclePhonographTrack));
        for ci in 0..4 {
            let cx = 5.58 + ci as f32 * 0.145;
            let got = state.collected_cylinders[ci];
            draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(cx, 5.10, -1.25, 0.09, 0.22, 0.09)).color(if got { 1.0 } else { 0.22 }, if got { 0.84 } else { 0.18 }, if got { 0.32 } else { 0.14 }, 1.0).emissive(1.0, 0.80, 0.28, if got { 1.4 } else { 0.05 }).no_shadow(), InteractAction::CyclePhonographTrack));
        }

        // 4 Collectible Wax Cylinders scattered across the isle
        for (ci, &(_, _, [cx, cz])) in CYLINDER_META.iter().enumerate() {
            if state.collected_cylinders[ci] {
                continue;
            }
            let cy = get_terrain_height(cx, cz, false);
            let act = InteractAction::CollectCylinder(ci);
            let bob = (t * 2.2 + ci as f32).sin() * 0.07;
            draws.push(DrawCmd::opaque(MeshId::Cylinder, TexId::Brass, tr(cx, cy + 0.14, cz, 0.42, 0.24, 0.42)).pbr(0.86, 0.22).no_shadow());
            draws.push(hl(DrawCmd::opaque(MeshId::Cylinder, TexId::White, trr(cx, cy + 0.62 + bob, cz, Quat::from_rotation_y(t * 1.8) * Quat::from_rotation_z(0.28), 0.20, 0.44, 0.20)).color(1.0, 0.86, 0.42, 1.0).emissive(1.0, 0.78, 0.32, 2.0).unlit().no_shadow(), act));
        }

        // Camera-wrapped 3D Falling Snowfield (1 single draw call for 750 snowflakes!)
        draws.push(DrawCmd::snowfield(cam_pos));

        (frame, draws)
    }
}
