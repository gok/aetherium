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
}
