use glam::{Mat4, Vec3};
use std::collections::HashSet;
use winit::keyboard::KeyCode;

use crate::scene::Interactable;
use crate::world::{get_terrain_height, is_walkable, Obstacle, WallSegment};

pub struct PlayerController {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub eye_height: f32,
    pub keys: HashSet<KeyCode>,
    pub dragging: bool,
    pub drag_moved: bool,
    pub last_mouse: Option<(f32, f32)>,
    pub mouse_pos: (f32, f32),
    pub mouse_locked: bool,
    pub bob_timer: f32,
    pub bob_offset: f32,
    pub jump_offset: f32,
    pub jump_vel: f32,
    pub shake_offset: Vec3,
    pub step_accum: f32,
    pub hovered_idx: Option<usize>,
    pub touch_move: (f32, f32), // (strafe, forward) in [-1.0, 1.0]
    pub gamepad_move: (f32, f32),
    pub gamepad_sprint: bool,
    pub zoom_held: bool,
}

impl PlayerController {
    pub fn new() -> Self {
        let eye_height = 1.75;
        Self {
            pos: Vec3::new(0.0, get_terrain_height(0.0, 35.0, false) + eye_height, 35.0),
            yaw: 0.0,
            pitch: 0.03,
            eye_height,
            keys: HashSet::new(),
            dragging: false,
            drag_moved: false,
            last_mouse: None,
            mouse_pos: (0.0, 0.0),
            mouse_locked: false,
            bob_timer: 0.0,
            bob_offset: 0.0,
            jump_offset: 0.0,
            jump_vel: 0.0,
            shake_offset: Vec3::ZERO,
            step_accum: 0.0,
            hovered_idx: None,
            touch_move: (0.0, 0.0),
            gamepad_move: (0.0, 0.0),
            gamepad_sprint: false,
            zoom_held: false,
        }
    }

    pub fn reset(&mut self) {
        self.reset_at(
            Vec3::new(0.0, get_terrain_height(0.0, 35.0, false) + self.eye_height, 35.0),
            0.0,
        );
    }

    pub fn reset_at(&mut self, pos: Vec3, yaw: f32) {
        self.pos = pos;
        self.yaw = yaw;
        self.pitch = 0.03;
        self.keys.clear();
        self.dragging = false;
        self.mouse_locked = false;
        self.bob_offset = 0.0;
        self.jump_offset = 0.0;
        self.jump_vel = 0.0;
        self.shake_offset = Vec3::ZERO;
        self.hovered_idx = None;
        self.touch_move = (0.0, 0.0);
        self.gamepad_move = (0.0, 0.0);
        self.gamepad_sprint = false;
        self.zoom_held = false;
    }

    pub fn try_jump(&mut self) -> bool {
        if self.jump_offset <= 0.001 && self.jump_vel <= 0.0 {
            self.jump_vel = 5.4;
            true
        } else {
            false
        }
    }

    pub fn eye_pos(&self) -> Vec3 {
        self.pos + Vec3::new(0.0, self.bob_offset + self.jump_offset, 0.0) + self.shake_offset
    }

    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
        let (sp, cp) = (self.pitch.sin(), self.pitch.cos());
        Vec3::new(-sy * cp, sp, -cy * cp).normalize()
    }

    pub fn view_matrix(&self) -> Mat4 {
        let eye = self.eye_pos();
        let target = eye + self.forward();
        Mat4::look_at_rh(eye, target, Vec3::Y)
    }

    /// Returns true if a footstep sound should play this tick.
    pub fn update_movement(&mut self, dt: f32, bridge_lowered: bool, obstacles: &[Obstacle], walls: &[WallSegment], can_control: bool) -> bool {
        self.update_movement_with(
            dt,
            can_control,
            |x, z| is_walkable(x, z, bridge_lowered, obstacles, walls),
            |x, z| get_terrain_height(x, z, bridge_lowered),
        )
    }

    pub fn update_movement_with(
        &mut self,
        dt: f32,
        can_control: bool,
        walkable_fn: impl Fn(f32, f32) -> bool,
        height_fn: impl Fn(f32, f32) -> f32,
    ) -> bool {
        let mut step_sound = false;
        if can_control {
            if self.keys.contains(&KeyCode::ArrowLeft) {
                self.yaw += 1.85 * dt;
            }
            if self.keys.contains(&KeyCode::ArrowRight) {
                self.yaw -= 1.85 * dt;
            }

            let mut fwd = self.touch_move.1 + self.gamepad_move.1;
            let mut strafe = self.touch_move.0 + self.gamepad_move.0;
            if self.keys.contains(&KeyCode::KeyW) || self.keys.contains(&KeyCode::ArrowUp) {
                fwd += 1.0;
            }
            if self.keys.contains(&KeyCode::KeyS) || self.keys.contains(&KeyCode::ArrowDown) {
                fwd -= 1.0;
            }
            if self.keys.contains(&KeyCode::KeyD) {
                strafe += 1.0;
            }
            if self.keys.contains(&KeyCode::KeyA) {
                strafe -= 1.0;
            }

            let raw_len = fwd.hypot(strafe);
            if raw_len > 0.02 {
                let mag = raw_len.min(1.0);
                fwd = (fwd / raw_len) * mag;
                strafe = (strafe / raw_len) * mag;
                let shift = self.keys.contains(&KeyCode::ShiftLeft)
                    || self.keys.contains(&KeyCode::ShiftRight)
                    || self.gamepad_sprint;
                let stick_run = self.touch_move.0.hypot(self.touch_move.1) > 0.88;
                let speed = if shift {
                    9.4
                } else if stick_run {
                    8.4
                } else {
                    6.0
                };
                let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
                let dx = (-sy * fwd + cy * strafe) * speed * dt;
                let dz = (-cy * fwd - sy * strafe) * speed * dt;

                if walkable_fn(self.pos.x + dx, self.pos.z) {
                    self.pos.x += dx;
                }
                if walkable_fn(self.pos.x, self.pos.z + dz) {
                    self.pos.z += dz;
                }

                if self.jump_offset > 0.01 {
                    self.bob_offset *= (1.0 - dt * 10.0).max(0.0);
                } else {
                    self.bob_timer += dt * if shift || stick_run { 12.0 } else { 8.5 };
                    self.bob_offset = self.bob_timer.sin() * 0.06;
                    self.step_accum += dt * speed;
                    if self.step_accum > 2.45 {
                        self.step_accum = 0.0;
                        step_sound = true;
                    }
                }
            } else {
                self.bob_offset *= (1.0 - dt * 10.0).max(0.0);
            }

            if self.jump_offset > 0.0 || self.jump_vel > 0.0 {
                self.jump_vel -= 17.5 * dt;
                self.jump_offset += self.jump_vel * dt;
                if self.jump_offset <= 0.0 {
                    self.jump_offset = 0.0;
                    self.jump_vel = 0.0;
                    step_sound = true;
                }
            }

            let target_y = height_fn(self.pos.x, self.pos.z) + self.eye_height;
            self.pos.y += (target_y - self.pos.y) * (dt * 12.0).min(1.0);
        }
        step_sound
    }

    pub fn ray_from_screen(&self, view_proj: Mat4, screen_w: f32, screen_h: f32, use_center: bool) -> (Vec3, Vec3) {
        let eye = self.eye_pos();
        if use_center || screen_w <= 1.0 || screen_h <= 1.0 {
            return (eye, self.forward());
        }
        let ndc_x = (self.mouse_pos.0 / screen_w) * 2.0 - 1.0;
        let ndc_y = 1.0 - (self.mouse_pos.1 / screen_h) * 2.0;
        let inv = view_proj.inverse();
        let near = inv.project_point3(Vec3::new(ndc_x, ndc_y, 0.0));
        let far = inv.project_point3(Vec3::new(ndc_x, ndc_y, 1.0));
        let dir = (far - near).normalize_or_zero();
        (eye, dir)
    }

    pub fn pick_at(
        &self,
        interactables: &[Interactable],
        view_proj: Mat4,
        screen_w: f32,
        screen_h: f32,
        pt: (f32, f32),
        max_dist: f32,
    ) -> Option<usize> {
        let eye = self.eye_pos();
        let mut best: Option<(usize, f32)> = None;
        if screen_w > 1.0 && screen_h > 1.0 {
            let ndc_x = (pt.0 / screen_w) * 2.0 - 1.0;
            let ndc_y = 1.0 - (pt.1 / screen_h) * 2.0;
            let inv = view_proj.inverse();
            let near = inv.project_point3(Vec3::new(ndc_x, ndc_y, 0.0));
            let far = inv.project_point3(Vec3::new(ndc_x, ndc_y, 1.0));
            let dir = (far - near).normalize_or_zero();
            for (i, item) in interactables.iter().enumerate() {
                if !item.enabled { continue; }
                if let Some(t) = ray_aabb(eye, dir, item.min, item.max) {
                    if t >= 0.0 && t <= max_dist && best.map_or(true, |(_, bt)| t < bt) {
                        best = Some((i, t));
                    }
                }
            }
        }
        if best.is_none() {
            let dir_c = self.forward();
            for (i, item) in interactables.iter().enumerate() {
                if !item.enabled { continue; }
                if let Some(t) = ray_aabb(eye, dir_c, item.min, item.max) {
                    if t >= 0.0 && t <= max_dist && best.map_or(true, |(_, bt)| t < bt) {
                        best = Some((i, t));
                    }
                }
            }
        }
        best.map(|(i, _)| i)
    }

    pub fn update_hover(&mut self, interactables: &[Interactable], view_proj: Mat4, screen_w: f32, screen_h: f32, can_control: bool) {
        if !can_control {
            self.hovered_idx = None;
            return;
        }
        // Check center reticle first (great for keyboard 'E' play and locked mouse look).
        // Only fall back to free cursor ray when pointer is unlocked.
        let mut best: Option<(usize, f32)> = None;
        let (orig_c, dir_c) = self.ray_from_screen(view_proj, screen_w, screen_h, true);
        let max_dist = 7.4;

        for (i, item) in interactables.iter().enumerate() {
            if !item.enabled { continue; }
            if let Some(t) = ray_aabb(orig_c, dir_c, item.min, item.max) {
                if t >= 0.0 && t <= max_dist && best.map_or(true, |(_, bt)| t < bt) {
                    best = Some((i, t));
                }
            }
        }
        if best.is_none() && !self.mouse_locked {
            let (orig_m, dir_m) = self.ray_from_screen(view_proj, screen_w, screen_h, false);
            for (i, item) in interactables.iter().enumerate() {
                if !item.enabled { continue; }
                if let Some(t) = ray_aabb(orig_m, dir_m, item.min, item.max) {
                    if t >= 0.0 && t <= max_dist && best.map_or(true, |(_, bt)| t < bt) {
                        best = Some((i, t));
                    }
                }
            }
        }
        self.hovered_idx = best.map(|(i, _)| i);
    }
}

fn ray_aabb(orig: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;

    for axis in 0..3 {
        let d = dir[axis];
        let o = orig[axis];
        if d.abs() < 1e-6 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (min[axis] - o) * inv;
            let mut t2 = (max[axis] - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmax < 0.0 {
        None
    } else {
        Some(if tmin >= 0.0 { tmin } else { tmax })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_arc_and_landing_work() {
        let mut p = PlayerController::new();
        assert!(p.try_jump());
        // Mid-air double jump ignored
        assert!(!p.try_jump());
        let mut peak = 0.0_f32;
        let mut landed_sound = false;
        for _ in 0..80 {
            if p.update_movement_with(0.016, true, |_, _| true, |_, _| 4.0) {
                landed_sound = true;
            }
            peak = peak.max(p.jump_offset);
        }
        assert!(peak > 0.5, "expected noticeable jump arc, got {peak}");
        assert_eq!(p.jump_offset, 0.0);
        assert_eq!(p.jump_vel, 0.0);
        assert!(landed_sound, "expected landing footstep thud");
        // Can jump again once grounded
        assert!(p.try_jump());
    }
}
