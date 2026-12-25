#[derive(Debug, Clone, Copy)]
pub struct Obstacle {
    pub x: f32,
    pub z: f32,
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

pub fn is_walkable(x: f32, z: f32, bridge_lowered: bool, obstacles: &[Obstacle]) -> bool {
    for o in obstacles {
        if (x - o.x).hypot(z - o.z) < o.radius {
            return false;
        }
    }

    if x.abs() <= 3.6 && (21.8..=37.4).contains(&z) {
        return true;
    }
    if x.abs() <= 3.4 && (11.5..=22.4).contains(&z) {
        return true;
    }
    if x.hypot(z) <= 13.4 {
        return true;
    }
    if (-25.0..=-9.5).contains(&x) && (-0.6..=6.6).contains(&z) {
        return true;
    }
    if (x + 32.0).hypot(z - 4.0) <= 10.6 {
        return true;
    }
    if (9.5..=25.0).contains(&x) && (-0.6..=6.6).contains(&z) {
        return true;
    }
    if (x - 32.0).hypot(z - 4.0) <= 10.6 {
        return true;
    }
    if segment_projection(x, z, -8.5, -8.5, -16.5, -16.5).1 <= 2.9 {
        return true;
    }
    if (x + 22.0).hypot(z + 22.0) <= 9.6 {
        return true;
    }
    if segment_projection(x, z, 8.5, -8.5, 15.2, -15.2).1 <= 2.7 {
        return true;
    }
    if (x - 20.0).hypot(z + 20.0) <= 8.5 {
        return true;
    }
    if bridge_lowered && x.abs() <= 2.9 && (-34.2..=-12.5).contains(&z) {
        return true;
    }
    if x.hypot(z + 42.0) <= 10.2 {
        return true;
    }
    false
}

pub fn get_region_name(x: f32, z: f32) -> &'static str {
    if z > 22.0 {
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
    use crate::state::{GameState, ASTROLABE_TARGETS, ORGAN_TARGET};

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
        assert!(!is_walkable(0.0, -22.0, false, &obs));
        assert!(is_walkable(0.0, -22.0, true, &obs));
        assert!(is_walkable(-2.5, -22.0, true, &obs));
        assert!(!is_walkable(4.5, -22.0, true, &obs));
    }

    #[test]
    fn foundry_has_unique_six_bar_solution() {
        let mut solutions = Vec::new();
        for mask in 0..16u8 {
            let mut st = GameState::default();
            for i in 0..4 {
                st.foundry_valves[i] = (mask >> i) & 1 == 1;
            }
            if st.is_foundry_equilibrium() {
                solutions.push(st.foundry_valves);
            }
        }
        assert_eq!(solutions.len(), 1);
        assert_eq!(solutions[0], [true, false, true, true]);
    }

    #[test]
    fn organ_and_astrolabe_validation_and_master_gate() {
        let mut st = GameState::default();
        assert!(!st.is_organ_tuned());
        assert!(!st.is_astrolabe_aligned());
        assert!(st.try_lower_bridge().is_err());

        st.foundry_solved = true;
        assert!(st.try_lower_bridge().is_err());
        st.conservatory_solved = true;
        assert!(st.try_lower_bridge().is_err());
        st.observatory_solved = true;
        assert!(st.try_lower_bridge().is_ok());
        assert!(st.bridge_lowered);

        st.organ_stops = ORGAN_TARGET;
        assert!(st.is_organ_tuned());
        st.astrolabe_steps = ASTROLABE_TARGETS;
        assert!(st.is_astrolabe_aligned());
    }
}
