pub mod clockwork_isle;
pub mod solaris_atoll;

pub use clockwork_isle::ClockworkIsleRealm;
pub use solaris_atoll::SolarisAtollRealm;

use crate::realm::{Realm, RealmId};

pub fn create_realm(id: RealmId) -> Box<dyn Realm> {
    match id {
        RealmId::ClockworkIsle => Box::new(ClockworkIsleRealm::new()),
        RealmId::SolarisAtoll => Box::new(SolarisAtollRealm::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realm::validate_realm_reachability;
    use crate::renderer::MAX_DRAWS;
    use crate::state::GameState;
    use glam::{Mat4, Vec3};

    #[test]
    fn all_realms_pass_bfs_reachability_and_build_frame() {
        for id in RealmId::ALL {
            let mut realm = create_realm(id);
            let mut state = GameState::with_seed(1337);
            state.realm_id = id;
            realm.update_labels(&state);

            let cells = validate_realm_reachability(realm.as_ref())
                .unwrap_or_else(|e| panic!("Reachability failed for {}: {e}", id.title()));
            assert!(
                cells >= 200,
                "{} should have substantial walkable area (got {cells} cells)",
                id.title()
            );

            let (spawn, _) = realm.spawn_pose();
            let proj = Mat4::perspective_rh(62.0_f32.to_radians(), 16.0 / 9.0, 0.06, 340.0);
            let view = Mat4::look_at_rh(spawn, Vec3::new(0.0, 5.0, 0.0), Vec3::Y);
            let (_frame_u, draws) = realm.build_frame(&state, 1.5, proj * view, spawn, None);
            assert!(
                !draws.is_empty() && draws.len() < MAX_DRAWS,
                "{} draw count {} out of bounds (MAX_DRAWS={MAX_DRAWS})",
                id.title(),
                draws.len()
            );
        }
    }

    #[test]
    fn snowball_splatters_on_walls_obstacles_and_ground() {
        // Clockwork Isle: hit Boiler Foundry west wall, Central Plaza obelisk/spire, and plaza floor
        let ci = create_realm(RealmId::ClockworkIsle);
        let wall_hit = ci.collide_snowball(Vec3::new(-38.0, 5.2, 4.0), Vec3::new(-43.0, 5.2, 4.0), false);
        let (_wp, wn) = wall_hit.expect("expected Foundry west wall hit");
        assert!((wn.length() - 1.0).abs() < 0.01);
        assert!(wn.x > 0.5, "Foundry west wall normal should point inward (+X), got {wn:?}");

        let obs_hit = ci.collide_snowball(Vec3::new(0.0, 5.5, 5.0), Vec3::new(0.0, 5.5, 0.5), false);
        let (_op, on) = obs_hit.expect("expected Central Orrery obstacle hit");
        assert!((on.length() - 1.0).abs() < 0.01);
        assert!(on.z > 0.5, "Orrery south side normal should point +Z, got {on:?}");

        let floor_hit = ci.collide_snowball(Vec3::new(6.0, 4.5, 2.0), Vec3::new(6.0, 3.8, 2.0), false);
        let (_fp, fn_) = floor_hit.expect("expected Central Plaza floor hit");
        assert!((fn_.length() - 1.0).abs() < 0.01);
        assert!(fn_.y > 0.9, "Plaza floor normal should point +Y, got {fn_:?}");

        // Solaris Sun-Atoll: hit Golden Sun Obelisk and sandstone floor
        let sa = create_realm(RealmId::SolarisAtoll);
        let sa_obs = sa.collide_snowball(Vec3::new(0.0, 5.2, 4.0), Vec3::new(0.0, 5.2, 0.5), false);
        let (_sop, son) = sa_obs.expect("expected Golden Obelisk hit");
        assert!((son.length() - 1.0).abs() < 0.01);
        assert!(son.z > 0.5, "Obelisk south side normal should point +Z, got {son:?}");

        let sa_floor = sa.collide_snowball(Vec3::new(6.0, 4.4, 2.0), Vec3::new(6.0, 3.6, 2.0), false);
        let (_sfp, sfn) = sa_floor.expect("expected Sun-Dial Plaza floor hit");
        assert!((sfn.length() - 1.0).abs() < 0.01);
        assert!(sfn.y > 0.9, "Sandstone floor normal should point +Y, got {sfn:?}");
    }

    #[test]
    fn cableway_disembark_stays_clear_of_boarding_posts() {
        use crate::player::PlayerController;
        use crate::state::{InteractAction, RideState};

        let ci = create_realm(RealmId::ClockworkIsle);
        let (west_pos, _) = ci.disembark_pose(RideState::Cableway { progress: 0.0, dir: -1.0 }, false);
        let (east_pos, _) = ci.disembark_pose(RideState::Cableway { progress: 1.0, dir: 1.0 }, false);
        assert!(ci.is_walkable(west_pos.x, west_pos.z, false), "west disembark should be walkable: {west_pos:?}");
        assert!(ci.is_walkable(east_pos.x, east_pos.z, false), "east disembark should be walkable: {east_pos:?}");

        let posts: Vec<Vec3> = ci
            .interactables()
            .iter()
            .filter(|i| matches!(i.action, InteractAction::BoardCableway(_)))
            .map(|i| (i.min + i.max) * 0.5)
            .collect();
        assert_eq!(posts.len(), 2);
        for p in &posts {
            assert!((west_pos.x - p.x).hypot(west_pos.z - p.z) >= 2.0, "west disembark too close to post {p:?}");
            assert!((east_pos.x - p.x).hypot(east_pos.z - p.z) >= 2.0, "east disembark too close to post {p:?}");
        }

        // Looking from west disembark toward the Observatory astrolabe console must NOT hover BoardCableway(0)
        let mut player = PlayerController::new();
        let look = (Vec3::new(-18.8, 7.6, -18.8) - west_pos).normalize();
        player.pos = west_pos - Vec3::Y * 0.0;
        player.yaw = (-look.x).atan2(-look.z);
        player.pitch = look.y.clamp(-1.0, 1.0).asin();
        let vp = Mat4::perspective_rh(62.0_f32.to_radians(), 16.0 / 9.0, 0.06, 340.0) * player.view_matrix();
        player.update_hover(ci.interactables(), vp, 1280.0, 720.0, true);
        if let Some(idx) = player.hovered_idx {
            assert!(
                !matches!(ci.interactables()[idx].action, InteractAction::BoardCableway(_)),
                "expected not to hover cableway when looking at Observatory astrolabe"
            );
        }
    }
}
