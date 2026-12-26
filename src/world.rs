#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceKind {
    Wood,
    IronGrate,
    SnowStone,
}

#[derive(Debug, Clone, Copy)]
pub struct Obstacle {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct WallSegment {
    pub ax: f32,
    pub az: f32,
    pub bx: f32,
    pub bz: f32,
    pub radius: f32,
}

fn segment_projection(x: f32, z: f32, ax: f32, az: f32, bx: f32, bz: f32) -> (f32, f32) {
    let dx = bx - ax;
    let dz = bz - az;
    let len_sq = (dx * dx + dz * dz).max(1e-6);
    let t = (((x - ax) * dx + (z - az) * dz) / len_sq).clamp(0.0, 1.0);
    let px = ax + t * dx;
    let pz = az + t * dz;
    let dist = (x - px).hypot(z - pz);
    (t, dist)
}

fn smooth_plateau(x: f32, z: f32, cx: f32, cz: f32, r: f32, edge: f32, height: f32) -> f32 {
    let d = (x - cx).hypot(z - cz);
    if d <= r {
        return height;
    }
    if d >= r + edge {
        return -3.6;
    }
    let t = 1.0 - (d - r) / edge;
    let s = t * t * (3.0 - 2.0 * t);
    -3.6 + (height + 3.6) * s
}

/// Authoritative terrain elevation — single source of truth for mesh, props, and player.
pub fn get_terrain_height(x: f32, z: f32, bridge_lowered: bool) -> f32 {
    let mut h = -3.6_f32;

    h = h.max(smooth_plateau(x, z, 0.0, 0.0, 13.5, 4.5, 4.0)); // Central Plaza
    h = h.max(smooth_plateau(x, z, -32.0, 4.0, 11.2, 4.8, 4.0)); // Boiler Foundry
    h = h.max(smooth_plateau(x, z, 32.0, 4.0, 11.2, 4.8, 4.0)); // Conservatory
    h = h.max(smooth_plateau(x, z, -22.0, -22.0, 10.2, 5.2, 6.5)); // Observatory
    h = h.max(smooth_plateau(x, z, 20.0, -20.0, 9.0, 4.8, 5.5)); // Lookout Terrace
    h = h.max(smooth_plateau(x, z, 0.0, -42.0, 10.8, 5.0, 4.0)); // Sanctum Islet
    h = h.max(smooth_plateau(x, z, 14.2, 27.5, 4.8, 3.6, 2.6)); // Harbor Lighthouse Terrace

    // East Lighthouse Trestle ramp: Pier (x=3.2 y=1.6) -> Lighthouse Terrace (x=9.8 y=2.6)
    if (2.8..=10.2).contains(&x) && (26.0..=29.0).contains(&z) {
        let t = ((x - 3.2) / 6.6).clamp(0.0, 1.0);
        h = h.max(1.6 + t * 1.0);
    }

    // Tidepool Sea-Cave Grotto rocky shelf SE of Lighthouse Terrace + descending stair ramp
    h = h.max(smooth_plateau(x, z, 20.8, 35.8, 3.4, 2.8, 0.95));
    let (gr_t, gr_d) = segment_projection(x, z, 16.6, 30.8, 19.4, 34.0);
    if gr_d <= 2.0 {
        h = h.max(2.6 - gr_t * 1.65);
    }

    // West & East causeways
    if (-24.0..=-10.0).contains(&x) && (-1.2..=7.2).contains(&z) {
        h = h.max(4.0);
    }
    if (10.0..=24.0).contains(&x) && (-1.2..=7.2).contains(&z) {
        h = h.max(4.0);
    }

    // South Ramp (Pier z=22 y=1.6 -> Plaza z=12 y=4.0)
    if (-3.8..=3.8).contains(&x) && (11.0..=22.4).contains(&z) {
        let t = ((22.0 - z) / 10.0).clamp(0.0, 1.0);
        h = h.max(1.6 + t * 2.4);
    }

    // Arrival Pier
    if (-4.2..=4.2).contains(&x) && (21.8..=38.2).contains(&z) {
        h = h.max(1.6);
    }

    // NW diagonal ramp: (-8.5, -8.5) y=4.0 -> (-16.5, -16.5) y=6.5
    let (nw_t, nw_d) = segment_projection(x, z, -8.5, -8.5, -16.5, -16.5);
    if nw_d <= 3.5 {
        h = h.max(4.0 + nw_t * 2.5);
    }

    // NE diagonal ramp: (8.5, -8.5) y=4.0 -> (15.2, -15.2) y=5.5
    let (ne_t, ne_d) = segment_projection(x, z, 8.5, -8.5, 15.2, -15.2);
    if ne_d <= 3.2 {
        h = h.max(4.0 + ne_t * 1.5);
    }

    // Carve North Chasm cleanly between plaza & sanctum
    if x > -8.5 && x < 8.5 && z < -14.2 && z > -32.2 {
        if bridge_lowered && x.abs() <= 3.4 {
            return 4.1;
        }
        let edge_x = (8.5 - x.abs()).min(3.0) / 3.0;
        let edge_z = ((z + 14.2).abs().min((z + 32.2).abs()).min(2.5)) / 2.5;
        let carve = edge_x.min(edge_z).clamp(0.0, 1.0);
        h = h * (1.0 - carve) + -3.2 * carve;
    }

    if bridge_lowered && x.abs() <= 3.4 && (-34.0..=-13.2).contains(&z) {
        h = h.max(4.1);
    }

    h
}

pub fn is_walkable(x: f32, z: f32, bridge_lowered: bool, obstacles: &[Obstacle], walls: &[WallSegment]) -> bool {
    for o in obstacles {
        if (x - o.x).hypot(z - o.z) < o.radius {
            return false;
        }
    }
    for w in walls {
        if segment_projection(x, z, w.ax, w.az, w.bx, w.bz).1 < w.radius {
            return false;
        }
    }

    if x.abs() <= 2.92 && (21.8..=37.4).contains(&z) {
        return true;
    }
    if (2.6..=10.2).contains(&x) && (26.35..=28.65).contains(&z) {
        return true;
    }
    if (x - 14.2).hypot(z - 27.5) <= 4.45 {
        return true;
    }
    if segment_projection(x, z, 16.6, 30.8, 19.4, 34.0).1 <= 1.45 {
        return true;
    }
    if (x - 20.8).hypot(z - 35.8) <= 3.15 {
        return true;
    }
    if x.abs() <= 2.85 && (11.5..=22.4).contains(&z) {
        return true;
    }
    if x.hypot(z) <= 13.4 {
        return true;
    }
    if (-25.0..=-9.5).contains(&x) && (0.25..=5.75).contains(&z) {
        return true;
    }
    if (x + 32.0).hypot(z - 4.0) <= 10.6 {
        return true;
    }
    if (9.5..=25.0).contains(&x) && (0.25..=5.75).contains(&z) {
        return true;
    }
    if (x - 32.0).hypot(z - 4.0) <= 10.6 {
        return true;
    }
    if segment_projection(x, z, -8.5, -8.5, -16.5, -16.5).1 <= 2.45 {
        return true;
    }
    if (x + 22.0).hypot(z + 22.0) <= 9.6 {
        return true;
    }
    if segment_projection(x, z, 8.5, -8.5, 15.2, -15.2).1 <= 2.25 {
        return true;
    }
    if (x - 20.0).hypot(z + 20.0) <= 8.5 {
        return true;
    }
    if bridge_lowered && x.abs() <= 2.30 && (-34.2..=-12.5).contains(&z) {
        return true;
    }
    if x.hypot(z + 42.0) <= 10.2 {
        return true;
    }
    false
}

pub fn get_surface_kind(x: f32, z: f32, bridge_lowered: bool) -> SurfaceKind {
    for &(gx, gz) in &[(-5.2_f32, 4.8_f32), (5.2, 4.8), (-5.6, -4.8), (5.6, -4.8)] {
        if (x - gx).hypot(z - gz) < 0.88 {
            return SurfaceKind::IronGrate;
        }
    }
    if (x.abs() <= 4.0 && z >= 21.8)
        || ((3.1..=9.9).contains(&x) && (26.0..=29.0).contains(&z))
        || (bridge_lowered && x.abs() <= 3.2 && (-33.8..=-13.2).contains(&z))
    {
        return SurfaceKind::Wood;
    }
    SurfaceKind::SnowStone
}

pub fn get_region_name(x: f32, z: f32) -> &'static str {
    if (x - 20.8).hypot(z - 35.8) < 4.5 {
        "Tidepool Sea-Cave Grotto"
    } else if (x - 14.2).hypot(z - 27.5) < 5.8 {
        "Harbor Lighthouse"
    } else if x > 3.2 && x < 10.2 && z > 25.4 && z < 29.6 {
        "Lighthouse Trestle"
    } else if z > 22.0 {
        "Arrival Pier"
    } else if z > 12.0 && x.abs() < 5.0 {
        "Harbor Ascent"
    } else if (x + 32.0).hypot(z - 4.0) < 12.0 {
        "Boiler Foundry"
    } else if x < -11.0 && x > -23.0 && z > -2.0 && z < 8.0 {
        "West Steam Causeway"
    } else if (x - 32.0).hypot(z - 4.0) < 12.0 {
        "Resonance Conservatory"
    } else if x > 11.0 && x < 23.0 && z > -2.0 && z < 8.0 {
        "East Harmonic Causeway"
    } else if (x + 22.0).hypot(z + 22.0) < 11.5 {
        "Celestial Observatory"
    } else if (x - 20.0).hypot(z + 20.0) < 10.5 {
        "Artificer's Lookout"
    } else if z < -31.0 {
        "Chrono-Vault Sanctum"
    } else if z < -13.5 && x.abs() < 4.0 {
        "Sanctum Drawbridge"
    } else {
        "Central Clockwork Plaza"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::GameState;

    #[test]
    fn terrain_heights_on_plateaus_and_ramps() {
        assert!((get_terrain_height(0.0, 30.0, false) - 1.6).abs() < 0.01);
        assert!((get_terrain_height(0.0, 0.0, false) - 4.0).abs() < 0.01);
        assert!((get_terrain_height(-32.0, 4.0, false) - 4.0).abs() < 0.01);
        assert!((get_terrain_height(32.0, 4.0, false) - 4.0).abs() < 0.01);
        assert!((get_terrain_height(-22.0, -22.0, false) - 6.5).abs() < 0.01);
        assert!((get_terrain_height(20.0, -20.0, false) - 5.5).abs() < 0.01);
        assert!((get_terrain_height(0.0, -42.0, false) - 4.0).abs() < 0.01);
        // Ramp midpoint
        assert!((get_terrain_height(0.0, 17.0, false) - 2.8).abs() < 0.05);
        // Chasm submerged until bridge lowers
        assert!(get_terrain_height(0.0, -23.0, false) < 0.0);
        assert!((get_terrain_height(0.0, -23.0, true) - 4.1).abs() < 0.01);
    }

    #[test]
    fn drawbridge_walkability_gate() {
        let obs = Vec::new();
        let walls = Vec::new();
        assert!(!is_walkable(0.0, -22.0, false, &obs, &walls));
        assert!(is_walkable(0.0, -22.0, true, &obs, &walls));
        assert!(is_walkable(-2.1, -22.0, true, &obs, &walls));
        assert!(!is_walkable(-2.8, -22.0, true, &obs, &walls));
        assert!(!is_walkable(2.8, -22.0, true, &obs, &walls));
        assert!(!is_walkable(4.5, -22.0, true, &obs, &walls));
    }

    #[test]
    fn railings_block_walking_through_while_entrances_stay_open() {
        use std::f32::consts::TAU;
        let scene = crate::scene::WorldScene::new();
        let ok = |x: f32, z: f32| is_walkable(x, z, true, &scene.obstacles, &scene.walls);

        // Arrival Pier & Lectern I approach
        assert!(ok(0.0, 35.0));
        assert!(ok(0.0, 30.0));
        assert!(ok(1.4, 29.0));
        assert!(!ok(-3.4, 30.0));
        assert!(!ok(3.4, 30.0));
        assert!(!ok(-3.1, 30.0));
        assert!(!ok(3.1, 30.0));

        // Central Plaza balustrades
        for ang in [0.92_f32, 2.22_f32] {
            assert!(!ok(ang.cos() * 13.0, ang.sin() * 13.0));
            assert!(!ok(ang.cos() * 12.7, ang.sin() * 12.7));
            assert!(ok(ang.cos() * 9.0, ang.sin() * 9.0));
        }

        // West & East causeway railings
        for sx in [-17.25_f32, 17.25_f32] {
            assert!(ok(sx, 3.0));
            assert!(!ok(sx, -0.26));
            assert!(!ok(sx, 6.26));
        }

        // Lookout Gazebo perimeter railings (i=2 stays open)
        assert!(ok(20.0, -20.0));
        for i in 0..6 {
            let a1 = (i as f32 / 6.0) * TAU;
            let a2 = ((i + 1) as f32 / 6.0) * TAU;
            let mx = 20.0 + (a1.cos() + a2.cos()) * 0.5 * 5.2;
            let mz = -20.0 + (a1.sin() + a2.sin()) * 0.5 * 5.2;
            if i == 2 {
                assert!(ok(mx, mz), "gazebo entrance should be open");
            } else {
                assert!(!ok(mx, mz), "gazebo railing segment {i} should block");
            }
        }
        // Relocated Brass Phonograph in Central Plaza (old Conservatory spot is now clear)
        assert!(!ok(5.8, -2.0));
        assert!(ok(4.6, -1.2));
        assert!(ok(30.4, -0.6));

        // 4th Orrery beacon, Page V lectern, and 4 Sanctum Vault Resonators
        assert!(!ok(2.0, -2.8));
        assert!(!ok(-25.2, -18.6));
        for &(vx, vz) in &[(-3.6_f32, -38.4_f32), (3.6, -38.4), (-3.6, -45.6), (3.6, -45.6)] {
            assert!(!ok(vx, vz));
        }
        assert!(ok(0.0, -40.0));
        assert!(!ok(0.0, -42.0), "Linking Engine core should block");

        // Pavilion solid walls block while entrances remain open
        assert!(ok(-24.0, 4.0), "Foundry east entrance should be open");
        assert!(!ok(-41.0, 4.0), "Foundry west wall should block");
        assert!(ok(24.0, 4.0), "Conservatory west entrance should be open");
        assert!(!ok(40.1, 4.0), "Conservatory east wall should block");
        assert!(ok(-16.5, -16.5), "Observatory SE entrance should be open");
        assert!(!ok(-30.1, -22.0), "Observatory west wall should block");
    }

    #[test]
    fn randomized_puzzles_are_uniquely_solvable_and_varied() {
        use std::collections::HashSet;
        let mut foundry_targets = HashSet::new();
        let mut organ_targets = HashSet::new();
        let mut astrolabe_targets = HashSet::new();
        let mut chrono_targets = HashSet::new();
        let mut vault_targets = HashSet::new();
        let mut yule_targets = HashSet::new();

        for seed in 1u64..=60 {
            let mut st = GameState::with_seed(seed);
            assert!([5, 6, 7].contains(&st.foundry_target));
            assert!(!st.is_foundry_equilibrium());
            foundry_targets.insert(st.foundry_target);

            let mut solutions = 0usize;
            for mask in 1u8..16 {
                for i in 0..4 {
                    st.foundry_valves[i] = (mask >> i) & 1 == 1;
                }
                if st.is_foundry_equilibrium() {
                    solutions += 1;
                }
            }
            assert_eq!(solutions, 1, "seed {seed} should have unique foundry solution");

            let distinct_notes: HashSet<usize> = st.organ_target.iter().copied().collect();
            assert!(distinct_notes.len() >= 3);
            assert!(!((st.organ_target[0] == st.organ_target[1] && st.organ_target[1] == st.organ_target[2])
                || (st.organ_target[1] == st.organ_target[2] && st.organ_target[2] == st.organ_target[3])));
            assert_ne!(st.organ_stops, st.organ_target);
            organ_targets.insert(st.organ_target);

            let distinct_bearings: HashSet<usize> = st.astrolabe_targets.iter().copied().collect();
            assert_eq!(distinct_bearings.len(), 3);
            for i in 0..3 {
                assert_ne!(st.astrolabe_steps[i], st.astrolabe_targets[i]);
            }
            astrolabe_targets.insert(st.astrolabe_targets);

            assert!((1..=12).contains(&st.chrono_target_hour));
            assert!(st.chrono_target_quarter < 4);
            assert!(st.chrono_target_tide < 4);
            assert!(!st.is_chrono_aligned());
            chrono_targets.insert((st.chrono_target_hour, st.chrono_target_quarter, st.chrono_target_tide));

            let distinct_vault: HashSet<usize> = st.vault_target.iter().copied().collect();
            assert_eq!(distinct_vault.len(), 4);
            assert!(!st.is_vault_aligned());
            vault_targets.insert(st.vault_target);

            let distinct_yule_colors: HashSet<usize> = st.yule_target.iter().copied().collect();
            assert_eq!(distinct_yule_colors.len(), 4);
            assert!(st.yule_target.iter().all(|&c| c < 5));
            let distinct_sentinels: HashSet<usize> = st.yule_sentinel_order.iter().copied().collect();
            assert_eq!(distinct_sentinels.len(), 4);
            assert!(st.yule_sentinel_order.iter().all(|&t| t < 4));
            assert!(!st.is_yule_aligned());
            for slot in 0..4 {
                let ti = st.yule_sentinel_order[slot];
                assert_eq!(st.sentinel_tree_signal(ti), Some((slot + 1, st.yule_target[slot])));
            }
            assert_eq!(st.sentinel_tree_signal(4), None);
            yule_targets.insert((st.yule_target, st.yule_sentinel_order));

            for page_idx in 0..6 {
                assert!(!st.journal_page_prose(page_idx).is_empty());
            }
        }
        assert!(foundry_targets.len() >= 2);
        assert!(organ_targets.len() >= 20);
        assert!(astrolabe_targets.len() >= 20);
        assert!(chrono_targets.len() >= 20);
        assert!(vault_targets.len() >= 10);
        assert!(yule_targets.len() >= 20);
    }

    #[test]
    fn organ_and_astrolabe_validation_and_master_gate() {
        let mut st = GameState::with_seed(42);
        assert!(!st.is_organ_tuned());
        assert!(!st.is_astrolabe_aligned());
        assert!(!st.is_chrono_aligned());
        assert!(!st.is_vault_aligned());
        assert!(st.try_lower_bridge().is_err());

        st.foundry_solved = true;
        assert!(st.try_lower_bridge().is_err());
        st.conservatory_solved = true;
        assert!(st.try_lower_bridge().is_err());
        st.observatory_solved = true;
        assert!(st.try_lower_bridge().is_err());
        st.chrono_solved = true;
        assert!(st.try_lower_bridge().is_ok());
        assert!(st.bridge_lowered);

        st.organ_stops = st.organ_target;
        assert!(st.is_organ_tuned());
        st.astrolabe_steps = st.astrolabe_targets;
        assert!(st.is_astrolabe_aligned());
        st.chrono_hour = st.chrono_target_hour;
        st.chrono_quarter = st.chrono_target_quarter;
        st.chrono_tide = st.chrono_target_tide;
        assert!(st.is_chrono_aligned());
        st.vault_seals = st.vault_target;
        assert!(st.is_vault_aligned());
        assert!(!st.is_yule_aligned());
        assert_eq!(st.yule_pattern, 0);
        assert_eq!(crate::state::YULE_PATTERNS.len(), 5);
        st.yule_dials = st.yule_target;
        assert!(st.is_yule_aligned());
    }

    #[test]
    fn surface_kinds_match_world_materials() {
        assert_eq!(get_surface_kind(0.0, 30.0, false), SurfaceKind::Wood);
        assert_eq!(get_surface_kind(6.5, 27.5, false), SurfaceKind::Wood);
        assert_eq!(get_surface_kind(0.0, -22.0, false), SurfaceKind::SnowStone);
        assert_eq!(get_surface_kind(0.0, -22.0, true), SurfaceKind::Wood);
        assert_eq!(get_surface_kind(-5.2, 4.8, false), SurfaceKind::IronGrate);
        assert_eq!(get_surface_kind(0.0, 6.0, false), SurfaceKind::SnowStone);
        assert_eq!(get_surface_kind(-32.0, 4.0, false), SurfaceKind::SnowStone);
    }

    #[test]
    fn lighthouse_and_relics_are_walkable_and_reachable() {
        let scene = crate::scene::WorldScene::new();
        let ok = |x: f32, z: f32| is_walkable(x, z, true, &scene.obstacles, &scene.walls);

        // Pier east railing stays blocked at z=30.0 while trestle opening at z=27.5 is passable
        assert!(!ok(3.4, 30.0));
        assert!(!ok(3.1, 30.0));
        assert!(ok(2.2, 27.5));
        assert!(ok(6.5, 27.5));
        assert!(ok(10.6, 27.5));
        assert!(ok(14.2, 24.0));
        assert!(ok(17.6, 27.5));
        assert!(ok(14.2, 31.0));

        // Tower core & outer terrace/trestle railings block
        assert!(!ok(14.2, 27.5));
        assert!(!ok(14.2, 22.8));
        assert!(!ok(19.0, 27.5));
        assert!(!ok(6.5, 25.8));
        assert!(!ok(6.5, 29.2));

        // Region names resolve properly
        assert_eq!(get_region_name(6.5, 27.5), "Lighthouse Trestle");
        assert_eq!(get_region_name(14.2, 24.0), "Harbor Lighthouse");

        // Adjacent standing positions for all 5 Clockwork Relics
        for &(sx, sz) in &[
            (15.0_f32, 24.6_f32),
            (-34.6, -2.5),
            (29.4, -0.5),
            (-25.2, -25.6),
            (22.0, -17.8),
        ] {
            assert!(ok(sx, sz), "relic stand spot ({sx}, {sz}) should be walkable");
        }
    }

    #[test]
    fn save_string_round_trip_and_resilience() {
        let mut st = GameState::with_seed(0x1234_5678_9ABC_DEF0);
        st.foundry_solved = true;
        st.chrono_solved = true;
        st.vault_unlocked = false;
        st.bridge_lowered = false;
        st.collected_pages[0] = true;
        st.collected_pages[6] = true;
        st.collected_relics = [true, false, true, false, true];
        st.lighthouse_tint = 2;
        st.yule_solved = true;
        st.yule_pattern = 3;
        st.lantern_on = true;
        st.elapsed_sec = 184.5;
        st.foundry_valves = [true, false, true, false];
        st.organ_stops = [4, 2, 1, 0];
        st.astrolabe_steps = [7, 3, 1];
        st.chrono_hour = 9;
        st.chrono_quarter = 2;
        st.chrono_tide = 3;
        st.vault_seals = [2, 0, 3, 1];
        st.yule_dials = [4, 3, 2, 1];

        let saved = st.to_save_string();
        let loaded = GameState::from_save_string(&saved).expect("valid save should parse");
        assert_eq!(loaded.puzzle_seed, st.puzzle_seed);
        assert_eq!(loaded.foundry_solved, true);
        assert_eq!(loaded.conservatory_solved, false);
        assert_eq!(loaded.chrono_solved, true);
        assert_eq!(loaded.collected_pages, st.collected_pages);
        assert_eq!(loaded.collected_relics, st.collected_relics);
        assert_eq!(loaded.lighthouse_tint, 2);
        assert_eq!(loaded.yule_solved, true);
        assert_eq!(loaded.yule_pattern, 3);
        assert_eq!(loaded.lantern_on, true);
        assert!((loaded.elapsed_sec - 184.5).abs() < 0.2);
        assert_eq!(loaded.foundry_valves, st.foundry_valves);
        assert_eq!(loaded.organ_stops, st.organ_stops);
        assert_eq!(loaded.astrolabe_steps, st.astrolabe_steps);
        assert_eq!(loaded.chrono_hour, 9);
        assert_eq!(loaded.chrono_quarter, 2);
        assert_eq!(loaded.chrono_tide, 3);
        assert_eq!(loaded.vault_seals, st.vault_seals);
        assert_eq!(loaded.yule_dials, st.yule_dials);

        assert!(GameState::from_save_string("").is_none());
        assert!(GameState::from_save_string("corrupt garbage data").is_none());
    }

    #[test]
    fn grotto_and_new_props_are_walkable() {
        let scene = crate::scene::WorldScene::new();
        let ok = |x: f32, z: f32| is_walkable(x, z, true, &scene.obstacles, &scene.walls);

        // Lighthouse terrace outer walls remain sealed except west bridge & SE grotto stair
        assert!(!ok(19.0, 27.5));
        assert!(!ok(14.2, 22.8));

        // Walk down SE stair into the Tidepool Sea-Cave Grotto
        assert!(ok(16.8, 31.0));
        assert!(ok(18.0, 32.4));
        assert!(ok(20.8, 35.8));
        assert_eq!(get_region_name(20.8, 35.8), "Tidepool Sea-Cave Grotto");

        // Plaza Weather-Machine & Pneumatic Mail Station block center, clear adjacent standing spots
        assert!(!ok(-9.2, -6.2));
        assert!(ok(-8.0, -5.6));
        assert!(!ok(9.4, -5.8));
        assert!(ok(8.2, -5.2));
    }
}
