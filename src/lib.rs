pub mod audio;
pub mod daily;
pub mod gamepad;
pub mod geometry;
pub mod player;
pub mod realm;
pub mod realms;
pub mod renderer;
pub mod scene;
pub mod state;
pub mod textures;
pub mod ui;
pub mod world;

use std::sync::Arc;
use glam::{Mat4, Vec3};
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use audio::AudioEngine;
use daily::{format_share_card, DailyChallenge, DailyStats};
use gamepad::GamepadManager;
use player::PlayerController;
use realm::{Realm, RealmId};
use renderer::{MeshId, Renderer};
use state::{
    ActiveModal, Daguerreotype, GameState, InteractAction, JournalTab, PendingMelody, RideState,
    SnowParticle, SnowSplat, Snowball, COMPASS_LABELS, CYLINDER_META, ORGAN_NOTES, ORGAN_TIMBRES,
};
use textures::{
    render_astrolabe_readout_rgba, render_beacon_seal_rgba, render_chronometer_dial_rgba,
    render_gauge_rgba, render_pipe_plaque_rgba, render_valve_plaque_rgba, render_vault_seal_rgba,
    TexId,
};

pub struct GpuContext {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
}

impl GpuContext {
    async fn init(window: Arc<Window>) -> Result<Self, String> {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        // On WASM, try pure WebGPU first with its own matching (instance, surface),
        // then fall back to WebGL2 with matching (instance, surface).
        let (surface, adapter) = {
            #[cfg(target_arch = "wasm32")]
            {
                let mut chosen: Option<(wgpu::Surface<'static>, wgpu::Adapter)> = None;
                for backends in [wgpu::Backends::BROWSER_WEBGPU, wgpu::Backends::GL] {
                    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                        backends,
                        ..Default::default()
                    });
                    if let Ok(surf) = inst.create_surface(window.clone()) {
                        if let Ok(ad) = Renderer::request_adapter_for(&inst, Some(&surf)).await {
                            chosen = Some((surf, ad));
                            break;
                        }
                    }
                }
                chosen.ok_or_else(|| "Neither WebGPU nor WebGL2 adapter available in this browser".to_string())?
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                    backends: Renderer::preferred_backends(),
                    ..Default::default()
                });
                let surf = inst
                    .create_surface(window.clone())
                    .map_err(|e| format!("Failed to create surface: {e}"))?;
                let ad = Renderer::request_adapter_for(&inst, Some(&surf)).await?;
                (surf, ad)
            }
        };

        let is_gl = adapter.get_info().backend == wgpu::Backend::Gl;
        let required_limits = if is_gl {
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())
        } else {
            wgpu::Limits::default()
        };

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("aetherium-device"),
                    required_features: wgpu::Features::empty(),
                    required_limits,
                    memory_hints: Default::default(),
                },
                None,
            )
            .await
            .map_err(|e| format!("Failed to request device: {e}"))?;

        let caps = surface.get_capabilities(&adapter);
        let surface_format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let renderer = Renderer::new(device, queue, &adapter, surface_format, width, height).await;
        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&renderer.device, surface_format, None, 1, false);

        Ok(Self {
            window,
            surface,
            config,
            renderer,
            egui_ctx,
            egui_state,
            egui_renderer,
        })
    }

    fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 {
            return;
        }
        self.config.width = new_size.width;
        self.config.height = new_size.height;
        self.surface.configure(&self.renderer.device, &self.config);
        self.renderer.ensure_depth_size(new_size.width, new_size.height);
    }
}

pub enum AppEvent {
    GpuReady(Box<GpuContext>),
    GpuFailed(String),
}

pub struct App {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    proxy: EventLoopProxy<AppEvent>,
    gpu: Option<GpuContext>,
    state: GameState,
    realm: Box<dyn Realm>,
    daily: DailyChallenge,
    daily_stats: DailyStats,
    meshes_realm_id: RealmId,
    player: PlayerController,
    audio: AudioEngine,
    gamepad: GamepadManager,
    last_frame: Instant,
    init_started: bool,
    prev_modal_open: bool,
    return_to_mouse_look: bool,
    ignore_motion_timer: f32,
    suppress_click_interact_timer: f32,
    ride_board_cooldown: f32,
    suppress_next_egui_release: bool,
    touch_mode: bool,
    move_touch_id: Option<u64>,
    move_touch_origin: (f32, f32),
    look_touch_id: Option<u64>,
    look_touch_start: (f32, f32),
    look_touch_last: (f32, f32),
    look_touch_moved: bool,
    look_touch_time: f32,
    last_view_proj: Mat4,
    last_logical_size: (f32, f32),
}

#[cfg(target_arch = "wasm32")]
fn wasm_viewport_size(touch_mode: bool) -> (f64, f64, u32, u32) {
    let win = web_sys::window();
    let doc = win.as_ref().and_then(|w| w.document());
    let (iw, ih) = win
        .as_ref()
        .map(|w| {
            (
                w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0),
                w.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(760.0),
            )
        })
        .unwrap_or((1280.0, 760.0));
    let (cw, ch) = doc
        .and_then(|d| d.get_element_by_id("aetherium-canvas"))
        .map(|el| {
            let w = el.client_width() as f64;
            let h = el.client_height() as f64;
            if w > 0.0 && h > 0.0 {
                (w, h)
            } else {
                (iw, ih)
            }
        })
        .unwrap_or((iw, ih));
    let raw_dpr = win.as_ref().map(|w| w.device_pixel_ratio()).unwrap_or(1.0);
    let render_dpr = if touch_mode {
        raw_dpr.clamp(1.0, 1.5)
    } else {
        raw_dpr.clamp(1.0, 2.0)
    };
    let pw = (cw * render_dpr).round().max(1.0) as u32;
    let ph = (ch * render_dpr).round().max(1.0) as u32;
    (cw, ch, pw, ph)
}

#[cfg(target_arch = "wasm32")]
fn detect_touch_device() -> bool {
    web_sys::window()
        .map(|w| w.navigator().max_touch_points() > 0)
        .unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
fn wasm_supports_pointer_lock() -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let Some(doc) = win.document() else {
        return false;
    };
    let has_exit = js_sys::Reflect::get(doc.as_ref(), &wasm_bindgen::JsValue::from_str("exitPointerLock"))
        .map(|v| v.is_function())
        .unwrap_or(false);
    let has_request = doc
        .get_element_by_id("aetherium-canvas")
        .and_then(|el| {
            js_sys::Reflect::get(el.as_ref(), &wasm_bindgen::JsValue::from_str("requestPointerLock"))
                .ok()
                .map(|v| v.is_function())
        })
        .unwrap_or(false);
    has_exit && has_request
}

#[cfg(target_arch = "wasm32")]
fn is_wasm_pointer_locked() -> bool {
    if !wasm_supports_pointer_lock() {
        return false;
    }
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.pointer_lock_element())
        .is_some()
}

fn apply_mouse_look(
    window: &Window,
    player: &mut PlayerController,
    ignore_motion_timer: &mut f32,
    locked: bool,
) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let sz = window.inner_size();
        let center = winit::dpi::PhysicalPosition::new(sz.width as f64 * 0.5, sz.height as f64 * 0.5);
        if locked {
            let _ = window.set_cursor_position(center);
            let grabbed = window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                .is_ok();
            if grabbed {
                window.set_cursor_visible(false);
                if !player.mouse_locked {
                    *ignore_motion_timer = 0.06;
                }
                player.mouse_locked = true;
                player.dragging = false;
                player.last_mouse = None;
            } else {
                player.mouse_locked = false;
            }
        } else {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            let _ = window.set_cursor_position(center);
            let sf = window.scale_factor() as f32;
            player.mouse_pos = (
                center.x as f32 / sf.max(0.1),
                center.y as f32 / sf.max(0.1),
            );
            window.set_cursor_visible(true);
            player.mouse_locked = false;
            player.dragging = false;
            player.last_mouse = None;
        }
    }

    #[cfg(target_arch = "wasm32")]
    {
        let _ = ignore_motion_timer;
        if !wasm_supports_pointer_lock() {
            player.mouse_locked = false;
            player.dragging = false;
            player.last_mouse = None;
            return;
        }
        if locked {
            let _ = window.set_cursor_grab(CursorGrabMode::Locked);
            if is_wasm_pointer_locked() {
                player.mouse_locked = true;
                player.dragging = false;
                player.last_mouse = None;
            } else {
                player.mouse_locked = false;
            }
        } else {
            if is_wasm_pointer_locked() {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    doc.exit_pointer_lock();
                }
            }
            window.set_cursor_visible(true);
            player.mouse_locked = false;
            player.dragging = false;
            player.last_mouse = None;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_modal_transition_inner(
    window: Option<&Window>,
    state: &GameState,
    player: &mut PlayerController,
    prev_modal_open: &mut bool,
    return_to_mouse_look: &mut bool,
    ignore_motion_timer: &mut f32,
    suppress_click_interact_timer: &mut f32,
    closed_by_click: bool,
) {
    let modal_open = !matches!(state.modal, ActiveModal::None);
    if !*prev_modal_open && modal_open {
        *prev_modal_open = true;
        *return_to_mouse_look = player.mouse_locked;
        player.keys.clear();
        player.touch_move = (0.0, 0.0);
        if let Some(w) = window {
            apply_mouse_look(w, player, ignore_motion_timer, false);
        } else {
            player.mouse_locked = false;
            player.dragging = false;
            player.last_mouse = None;
        }
    } else if *prev_modal_open && !modal_open {
        *prev_modal_open = false;
        *suppress_click_interact_timer = 0.35;
        let should_relock = *return_to_mouse_look;
        *return_to_mouse_look = false;
        #[cfg(not(target_arch = "wasm32"))]
        let relock = should_relock && state.started;
        #[cfg(target_arch = "wasm32")]
        let relock = should_relock && state.started && closed_by_click;
        if relock {
            if let Some(w) = window {
                apply_mouse_look(w, player, ignore_motion_timer, true);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = closed_by_click;
}

impl App {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Self {
        let daily = DailyChallenge::today_utc();
        let daily_stats = load_daily_stats();
        let mut state = GameState::with_seed(daily.seed);
        state.realm_id = daily.realm_id;
        state.is_daily = true;
        state.daily_date = Some(daily.date_str.clone());
        state.has_saved_game = load_saved_progress().is_some();
        let mut realm = realms::create_realm(state.realm_id);
        realm.update_labels(&state);
        let (spawn_pos, spawn_yaw) = realm.spawn_pose();
        let mut player = PlayerController::new();
        player.reset_at(spawn_pos, spawn_yaw);
        state.dirty_gauges = true;
        #[cfg(target_arch = "wasm32")]
        let touch_mode = detect_touch_device();
        #[cfg(not(target_arch = "wasm32"))]
        let touch_mode = false;
        let meshes_realm_id = RealmId::ClockworkIsle;
        Self {
            proxy,
            gpu: None,
            state,
            realm,
            daily,
            daily_stats,
            meshes_realm_id,
            player,
            audio: AudioEngine::new(),
            gamepad: GamepadManager::new(),
            last_frame: Instant::now(),
            init_started: false,
            prev_modal_open: false,
            return_to_mouse_look: false,
            ignore_motion_timer: 0.0,
            suppress_click_interact_timer: 0.0,
            ride_board_cooldown: 0.0,
            suppress_next_egui_release: false,
            touch_mode,
            move_touch_id: None,
            move_touch_origin: (78.0, 600.0),
            look_touch_id: None,
            look_touch_start: (0.0, 0.0),
            look_touch_last: (0.0, 0.0),
            look_touch_moved: false,
            look_touch_time: 0.0,
            last_view_proj: Mat4::IDENTITY,
            last_logical_size: (1280.0, 760.0),
        }
    }

    fn save_progress(&self) {
        save_state_to_storage(&self.state);
    }

    fn sync_realm_meshes(&mut self) {
        let target = self.realm.id();
        if self.meshes_realm_id == target {
            return;
        }
        if let Some(gpu) = self.gpu.as_mut() {
            let terrain = geometry::make_terrain_mesh_with(140.0, 110, |x, z| {
                self.realm.terrain_height(x, z, false)
            });
            let ocean = geometry::make_ocean_mesh_with(380.0, 110, |x, z| {
                self.realm.terrain_height(x, z, false)
            });
            gpu.renderer.replace_mesh(MeshId::Terrain, &terrain);
            gpu.renderer.replace_mesh(MeshId::Ocean, &ocean);
            self.meshes_realm_id = target;
        }
    }

    fn load_realm(&mut self, realm_id: RealmId, seed: u64, is_daily: bool, daily_date: Option<String>, start_now: bool) {
        let has_saved = self.state.has_saved_game;
        self.state.reset_with(realm_id, seed, is_daily, daily_date);
        self.state.started = start_now;
        self.state.has_saved_game = has_saved;
        self.realm = realms::create_realm(realm_id);
        self.realm.update_labels(&self.state);
        let (spawn_pos, spawn_yaw) = self.realm.spawn_pose();
        self.player.reset_at(spawn_pos, spawn_yaw);
        self.sync_realm_meshes();
    }

    fn throw_snowball(&mut self) {
        self.audio.unlock();
        if self.state.snowballs.len() >= 6 {
            self.state.snowballs.remove(0);
        }
        let fwd = self.player.forward();
        self.state.snowballs.push(Snowball {
            pos: self.player.eye_pos() + fwd * 0.7,
            vel: fwd * 21.0 + Vec3::Y * 3.8,
            age: 0.0,
        });
        self.audio.play_snowball_throw();
    }

    fn disembark_ride(&mut self) {
        if matches!(self.state.ride, RideState::Walking) {
            return;
        }
        let ride = self.state.ride;
        self.state.ride = RideState::Walking;
        self.ride_board_cooldown = 0.85;
        self.player.hovered_idx = None;
        let (pos, msg) = self.realm.disembark_pose(ride, self.state.bridge_lowered);
        self.player.pos = pos;
        self.audio.play_footstep_surface(world::SurfaceKind::Wood);
        if !msg.is_empty() {
            self.state.show_toast(msg, 2.8);
        }
    }

    fn snap_daguerreotype(&mut self) {
        self.audio.unlock();
        self.state.shutter_flash = 1.0;
        self.audio.play_camera_shutter();
        self.gamepad.trigger_rumble(120, 0.25, 0.35);
        if self.state.gallery.len() >= 12 {
            self.state.gallery.remove(0);
        }
        let region = self.realm.region_name(self.player.pos.x, self.player.pos.z).to_string();
        let heading = ((-self.player.yaw).rem_euclid(std::f32::consts::TAU)).to_degrees();
        let heading_label = COMPASS_LABELS[(((heading + 22.5) / 45.0) as usize) % 8];
        let plate_num = self.state.gallery.len() + 1;
        let seed = ((self.state.puzzle_seed ^ (self.state.puzzle_seed >> 32)) as u32)
            .wrapping_add((plate_num as u32).wrapping_mul(7919))
            ^ (self.state.total_time.to_bits().rotate_left(7));
        self.state.gallery.push(Daguerreotype {
            title: format!("Plate {:02} — {}", plate_num, region),
            region,
            weather: self.state.weather.name(),
            heading_label,
            time_str: self.state.format_time(),
            conduits: self.state.conduits_lit_count(),
            seed,
        });
        self.state.show_toast("Daguerreotype plate exposed — saved to Journal → Gallery.", 3.2);
    }

    fn play_phono_track(&mut self, track: usize) {
        self.state.phono_spin_timer = 5.5;
        match track {
            1 => {
                self.audio.play_carol_clockwork_waltz();
                self.state.show_toast("Now spinning: Clockwork Waltz.", 4.2);
            }
            2 => {
                self.audio.play_carol_o_holy_night();
                self.state.show_toast("Now spinning: O Holy Night.", 4.2);
            }
            3 => {
                self.audio.play_carol_silent_night();
                self.state.show_toast("Now spinning: Solstice Lullaby.", 4.2);
            }
            4 => {
                self.audio.play_carol_sea_shanty();
                self.state.show_toast("Now spinning: Keeper's Sea Shanty.", 4.2);
            }
            _ => {
                if self.state.conservatory_solved {
                    self.audio.play_carol_silent_night();
                    self.state.show_toast(
                        "The wax cylinder turns — Clara's winter hymn drifts across the plaza.",
                        5.2,
                    );
                } else {
                    self.state.pending_melody = Some(PendingMelody {
                        timer: 0.0,
                        next_step: 0,
                        is_target_clue: true,
                        notes: self.state.organ_target,
                        step_interval: 0.62,
                        test_on_finish: false,
                    });
                    self.state.melody_strip = Some((5.0, -1));
                }
            }
        }
    }

    fn clear_touch_state(&mut self) {
        self.move_touch_id = None;
        self.look_touch_id = None;
        self.look_touch_moved = false;
        self.player.touch_move = (0.0, 0.0);
    }

    fn set_mouse_look(&mut self, locked: bool) {
        if locked && self.touch_mode {
            return;
        }
        if let Some(gpu) = &self.gpu {
            apply_mouse_look(
                &gpu.window,
                &mut self.player,
                &mut self.ignore_motion_timer,
                locked,
            );
        } else if !locked {
            self.player.mouse_locked = false;
            self.player.dragging = false;
            self.player.last_mouse = None;
        }
    }

    fn sync_wasm_pointer_lock(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            let locked = is_wasm_pointer_locked();
            if locked && !(self.state.started && matches!(self.state.modal, ActiveModal::None)) {
                self.set_mouse_look(false);
                return;
            }
            if locked && !self.player.mouse_locked {
                self.player.mouse_locked = true;
                self.player.dragging = false;
                self.player.last_mouse = None;
                self.ignore_motion_timer = 0.06;
                self.suppress_click_interact_timer = 0.25;
            } else if !locked && self.player.mouse_locked {
                self.player.mouse_locked = false;
                self.player.dragging = false;
                self.player.last_mouse = None;
            }
        }
    }

    fn sync_modal_transition(&mut self, closed_by_click: bool) {
        if !matches!(self.state.modal, ActiveModal::None) {
            self.clear_touch_state();
        }
        let win = self.gpu.as_ref().map(|g| &*g.window);
        sync_modal_transition_inner(
            win,
            &self.state,
            &mut self.player,
            &mut self.prev_modal_open,
            &mut self.return_to_mouse_look,
            &mut self.ignore_motion_timer,
            &mut self.suppress_click_interact_timer,
            closed_by_click,
        );
    }

    fn handle_action(&mut self, action: InteractAction) {
        self.audio.unlock();
        match action {
            InteractAction::CollectPage(idx) => {
                if idx < state::JOURNAL_PAGES.len() {
                    let is_new = !self.state.collected_pages[idx];
                    self.state.collected_pages[idx] = true;
                    if idx == 6 && is_new {
                        self.audio.play_carol_greensleeves();
                    } else {
                        self.audio.play_page();
                    }
                    self.state.modal = ActiveModal::Journal { tab: JournalTab::Page(idx) };
                    if is_new {
                        self.state.show_toast("Recovered a weathered leaf — tucked into your Journal.", 4.0);
                    }
                }
            }
            InteractAction::ToggleValve(idx) => {
                self.state.foundry_valves[idx] = !self.state.foundry_valves[idx];
                let open = self.state.foundry_valves[idx];
                self.state.valve_burst[idx] = 1.0;
                self.audio.play_valve(open);
                self.state.dirty_gauges = true;
                if self.state.is_foundry_equilibrium() && !self.state.foundry_solved {
                    self.state.foundry_solved = true;
                    self.state.dirty_beacons = true;
                    self.audio.play_carol_deck_the_halls();
                    self.state.show_toast(
                        "A deep hum settles through the iron manifold — the amber conduit ignites.",
                        5.2,
                    );
                    self.check_all_conduits();
                } else if !self.state.foundry_solved {
                    let p = self.state.foundry_pressures();
                    if p[0] > 7 || p[1] > 7 || p[2] > 7 {
                        self.state.show_toast(
                            "The pipes shudder under uneven pressure, then hiss into silence.",
                            4.0,
                        );
                    }
                }
            }
            InteractAction::ResetValves => {
                self.state.foundry_valves = [false; 4];
                self.state.valve_burst = [1.0; 4];
                self.state.dirty_gauges = true;
                self.audio.play_steam();
                self.state.show_toast("Steam hisses into the rafters as the manifold vents.", 3.5);
            }
            InteractAction::CycleOrganPipe(idx) => {
                let next = (self.state.organ_stops[idx] + 1) % ORGAN_NOTES.len();
                self.state.organ_stops[idx] = next;
                self.state.organ_pulse[idx] = 1.0;
                self.state.dirty_pipes[idx] = true;
                self.audio.play_organ(ORGAN_NOTES[next].1, 0.55);
            }
            InteractAction::PlayPhonograph => {
                let track = self.state.phono_track;
                if track > 0 && self.state.collected_cylinders[track - 1] {
                    self.play_phono_track(track);
                } else {
                    self.play_phono_track(0);
                }
            }
            InteractAction::TestOrganChord => {
                self.audio.play_lever();
                self.state.pending_melody = Some(PendingMelody {
                    timer: 0.12,
                    next_step: 0,
                    is_target_clue: false,
                    notes: self.state.organ_stops,
                    step_interval: 0.38,
                    test_on_finish: true,
                });
            }
            InteractAction::RotateAstrolabe(idx) => {
                self.state.astrolabe_steps[idx] = (self.state.astrolabe_steps[idx] + 1) % 8;
                self.state.dirty_astrolabe = true;
                self.audio.play_ratchet();
            }
            InteractAction::AlignAstrolabe => {
                self.audio.play_lever();
                if self.state.is_astrolabe_aligned() {
                    if !self.state.observatory_solved {
                        self.state.observatory_solved = true;
                        self.state.dirty_beacons = true;
                        self.audio.play_carol_we_three_kings();
                        self.state.show_toast("Starlight floods the dome as the sapphire conduit awakens.", 5.2);
                        self.check_all_conduits();
                    }
                } else {
                    self.state.show_toast("The brass rings shudder, then slip out of focus.", 4.0);
                }
            }
            InteractAction::OpenSpyglass => {
                self.audio.play_spyglass_chime();
                self.state.modal = ActiveModal::Spyglass;
            }
            InteractAction::InspectTelegraph => {
                self.audio.play_harbor_bells();
                self.state.modal = ActiveModal::Telegraph;
            }
            InteractAction::CycleChronoHour => {
                self.state.chrono_hour = (self.state.chrono_hour % 12) + 1;
                self.state.dirty_chrono = true;
                self.audio.play_ratchet();
            }
            InteractAction::CycleChronoQuarter => {
                self.state.chrono_quarter = (self.state.chrono_quarter + 1) % 4;
                self.state.dirty_chrono = true;
                self.audio.play_ratchet();
            }
            InteractAction::CycleChronoTide => {
                self.state.chrono_tide = (self.state.chrono_tide + 1) % 4;
                self.state.dirty_chrono = true;
                self.audio.play_ratchet();
            }
            InteractAction::TestChronometer => {
                self.audio.play_lever();
                if self.state.is_chrono_aligned() {
                    if !self.state.chrono_solved {
                        self.state.chrono_solved = true;
                        self.state.dirty_chrono = true;
                        self.state.dirty_beacons = true;
                        self.audio.play_carol_of_the_bells();
                        self.state.show_toast("A harbor bell rings from within the brass — the violet conduit awakens.", 5.4);
                        self.check_all_conduits();
                    }
                } else {
                    self.state.show_toast("The escapement catches against a hidden pawl and refuses to chime.", 4.2);
                }
            }
            InteractAction::CycleVaultSeal(idx) => {
                if !self.state.vault_unlocked {
                    self.state.vault_seals[idx] = (self.state.vault_seals[idx] + 1) % 4;
                    self.state.dirty_vault[idx] = true;
                    self.audio.play_ratchet();
                    if self.state.is_vault_aligned() {
                        self.state.vault_unlocked = true;
                        self.state.dirty_vault = [true; 4];
                        self.audio.play_carol_god_rest_ye_merry();
                        self.state.show_toast("The four seals fracture in a shower of violet sparks.", 5.6);
                    }
                }
            }
            InteractAction::CycleYuleDial(slot) => {
                if !self.state.yule_solved {
                    let next = (self.state.yule_dials[slot] + 1) % 5;
                    self.state.yule_dials[slot] = next;
                    self.audio.play_yule_chime(state::YULE_COLORS[next].2);
                    if self.state.is_yule_aligned() {
                        self.state.yule_solved = true;
                        self.state.collected_pages[5] = true;
                        self.state.yule_pattern = 0;
                        self.audio.play_carol_o_christmas_tree();
                        self.state.show_toast(
                            "Solstice light ripples across the evergreens as a brass clasp springs open beneath the boughs — the four prisms hum with fresh resonance.",
                            6.4,
                        );
                    }
                } else {
                    let next_pat = (self.state.yule_pattern + 1) % state::YULE_PATTERNS.len();
                    self.state.yule_pattern = next_pat;
                    let (name, _) = state::YULE_PATTERNS[next_pat];
                    self.audio.play_yule_pattern_carol(next_pat);
                    self.state.show_toast(format!("The lights shift — {name}."), 3.6);
                }
                self.realm.update_labels(&self.state);
            }
            InteractAction::InspectYuleBox => {
                if self.state.yule_solved {
                    self.audio.play_carol_o_christmas_tree();
                    self.state.modal = ActiveModal::Journal { tab: JournalTab::Page(5) };
                    self.sync_modal_transition(false);
                } else {
                    self.audio.play_ratchet();
                    self.state.show_toast(
                        "The brass clasp holds fast, humming faintly with the winter wind.",
                        4.2,
                    );
                }
            }
            InteractAction::InteractClockworkOwl => {
                self.state.owl_react_timer = 1.9;
                self.state.hints_used += 1;
                self.audio.play_owl_hoot();
                let hint = self.state.owl_hint_message();
                self.state.show_toast(hint, 5.4);
            }
            InteractAction::SoundHarborWhistle => {
                self.state.whistle_timer = 4.2;
                self.audio.play_harbor_whistle();
                self.gamepad.trigger_rumble(520, 0.38, 0.62);
                self.state.show_toast(
                    "A deep brass chord rolls across the winter harbor — far above, the dirigible answers through the mist.",
                    5.2,
                );
            }
            InteractAction::TipSnowmanHat => {
                self.state.snowman_tip_timer = 1.6;
                self.state.snowman_clicks = self.state.snowman_clicks.wrapping_add(1);
                self.audio.play_sleigh_bells();
                let msg = match self.state.snowman_clicks % 3 {
                    1 => "The snowman tips his brass top hat with a bright jingle of sleigh bells.",
                    2 => "His monocle catches the winter twilight as tiny frost chimes answer from the brim.",
                    _ => "A polite bow from the harbor watchman in snow — still waiting for morning.",
                };
                self.state.show_toast(msg, 4.0);
            }
            InteractAction::CycleLighthouseTint => {
                self.state.lighthouse_tint = (self.state.lighthouse_tint + 1) % state::LIGHTHOUSE_TINTS.len();
                let name = state::LIGHTHOUSE_TINTS[self.state.lighthouse_tint].0;
                self.audio.play_lens_click();
                self.state.show_toast(format!("The Fresnel prism locks into place — {name} sweeps across the winter surf."), 4.2);
            }
            InteractAction::RingLighthouseBell => {
                self.state.bell_swing_timer = 3.2;
                self.audio.play_lighthouse_bell();
                self.state.show_toast("A deep bronze toll rolls across the harbor swell.", 4.2);
            }
            InteractAction::CollectRelic(idx) => {
                if idx < 5 && !self.state.collected_relics[idx] {
                    self.state.collected_relics[idx] = true;
                    self.state.orrery_ripple_timer = 1.4;
                    let found = self.state.relics_found_count();
                    let name = state::RELIC_META[idx].0;
                    if found == 5 {
                        self.state.fireworks_timer = 7.5;
                        self.state.fireworks_seed += 1.0;
                        self.audio.play_carol_hark_the_herald();
                        self.state.show_toast(
                            format!("Found {name} (5/5)! The Grand Orrery sings and the Brass Sky Mortar is armed!"),
                            6.4,
                        );
                    } else {
                        self.audio.play_relic_chime(idx);
                        self.state.show_toast(
                            format!("Recovered {name} ({found}/5) — it rises to orbit the Grand Orrery!"),
                            4.8,
                        );
                    }
                }
            }
            InteractAction::LaunchSolsticeFireworks => {
                if self.state.relics_found_count() == 5 || self.state.awakened {
                    self.state.fireworks_timer = 6.5;
                    self.state.fireworks_seed += 1.0;
                    self.state.camera_shake = 0.45;
                    self.audio.play_firework_burst();
                    self.gamepad.trigger_rumble(360, 0.45, 0.72);
                    self.state.show_toast("Solstice fireworks bloom above the Clockwork Spire!", 4.4);
                } else {
                    self.audio.play_ratchet();
                    self.state.show_toast(
                        format!(
                            "Five gilded sockets line the brass mortar — dormant until all relics return ({}/5).",
                            self.state.relics_found_count()
                        ),
                        4.2,
                    );
                }
            }
            InteractAction::CycleWeather => {
                self.state.weather = self.state.weather.next();
                self.audio.play_weather_chime();
                self.state.show_toast(
                    format!("Barometric vane shifts — {} settles across Aetherium.", self.state.weather.name()),
                    4.2,
                );
            }
            InteractAction::BoardCableway(side) => {
                if self.ride_board_cooldown > 0.0 {
                    return;
                }
                let (progress, dir) = if side == 0 { (0.04, 1.0) } else { (0.96, -1.0) };
                self.state.ride = RideState::Cableway { progress, dir };
                self.audio.play_lever();
                self.state.show_toast("Aboard the Aerial Cableway — look around, press Esc / B to disembark.", 4.0);
            }
            InteractAction::BoardSteamSkiff => {
                if self.ride_board_cooldown > 0.0 {
                    return;
                }
                self.state.ride = RideState::SkiffCruise { progress: 0.0 };
                self.audio.play_harbor_whistle();
                self.gamepad.trigger_rumble(450, 0.35, 0.55);
                self.state.show_toast("The harbor steam skiff casts off — press Esc / B to return to the pier.", 4.4);
            }
            InteractAction::PlayGrottoMusicBox => {
                self.audio.play_grotto_nocturne();
                self.state.show_toast("Crystal echoes answer the sunken brass music box beneath the tide.", 4.8);
            }
            InteractAction::ToggleYuleTrain => {
                self.state.train_speed_mode = (self.state.train_speed_mode + 1) % 3;
                self.audio.play_train_whistle();
                let mode_name = match self.state.train_speed_mode {
                    0 => "Idle (Parked)",
                    1 => "Holiday Cruise",
                    _ => "Solstice Express",
                };
                self.state.show_toast(format!("Clockwork Yule Train set to {mode_name}."), 3.6);
            }
            InteractAction::FirePneumaticTube => {
                self.state.pneumatic_timer = 3.6;
                self.audio.play_pneumatic_whoosh();
                self.gamepad.trigger_rumble(260, 0.45, 0.65);
                self.state.show_toast("A brass capsule shoots through the pneumatic conduit toward the Observatory!", 3.8);
            }
            InteractAction::ThrowSnowball => {
                self.throw_snowball();
            }
            InteractAction::CycleOrganTimbre => {
                self.state.organ_timbre = (self.state.organ_timbre + 1) % ORGAN_TIMBRES.len();
                let name = ORGAN_TIMBRES[self.state.organ_timbre];
                self.audio.play_freeplay_note(ORGAN_NOTES[3].1, 0.55, self.state.organ_timbre);
                self.state.show_toast(format!("Acoustic stop shifted — {name} (keys 1–5 to play)."), 3.6);
            }
            InteractAction::CollectCylinder(idx) => {
                if idx < 4 && !self.state.collected_cylinders[idx] {
                    self.state.collected_cylinders[idx] = true;
                    self.audio.play_relic_chime(idx);
                    let found = self.state.cylinders_found_count();
                    let title = CYLINDER_META[idx].0;
                    self.state.show_toast(
                        format!("Collected wax cylinder: {title} ({found}/4) — play it at the Plaza Phonograph!"),
                        4.8,
                    );
                }
            }
            InteractAction::CyclePhonographTrack => {
                let mut available = vec![0usize];
                for i in 0..4 {
                    if self.state.collected_cylinders[i] {
                        available.push(i + 1);
                    }
                }
                if available.len() == 1 {
                    self.play_phono_track(0);
                    self.state.show_toast("Find wax cylinders around the isle to unlock more melodies!", 3.6);
                } else {
                    let cur_pos = available.iter().position(|&t| t == self.state.phono_track).unwrap_or(0);
                    let next_track = available[(cur_pos + 1) % available.len()];
                    self.state.phono_track = next_track;
                    self.play_phono_track(next_track);
                }
            }
            InteractAction::PullMasterIgnition => match self.state.try_lower_bridge() {
                Ok(()) => {
                    self.state.camera_shake = 1.0;
                    self.audio.play_lever();
                    self.audio.play_bridge();
                    self.gamepad.trigger_rumble(650, 0.55, 0.85);
                    self.state.show_toast("Iron chains groan across the northern chasm as the drawbridge descends.", 5.4);
                }
                Err(msg) => {
                    self.audio.play_error();
                    self.state.show_toast(msg, 4.2);
                }
            },
            InteractAction::ActivateLinkingEngine => {
                if !self.state.vault_unlocked {
                    self.audio.play_error();
                    self.state.show_toast("The violet ward hums untouched — four seals still bind the chamber.", 4.6);
                } else if !self.state.awakened {
                    self.state.awakened = true;
                    self.state.awakened_timer = 0.0;
                    self.state.camera_shake = 1.25;
                    self.audio.play_carol_joy_to_the_world();
                    self.gamepad.trigger_rumble(900, 0.65, 1.0);
                    self.state.show_toast("The Chrono-Vault blazes with dawn — the Aetherium Linking Engine opens the threshold!", 4.8);
                }
            }
        }
        self.realm.update_labels(&self.state);
        self.sync_modal_transition(false);
        self.save_progress();
    }

    fn check_all_conduits(&mut self) {
        self.state.orrery_ripple_timer = 1.4;
        if self.state.conduits_lit_count() == 4 {
            self.state.show_toast("A deep harmonic thrums across the plaza as all four conduits ignite.", 5.6);
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = (now.duration_since(self.last_frame).as_secs_f32()).clamp(0.0, 0.05);
        self.last_frame = now;
        self.state.total_time += dt;
        let t = self.state.total_time;

        if self.state.started && !self.state.awakened {
            self.state.elapsed_sec += dt;
        }
        if self.state.awakened && !self.state.victory_shown {
            self.state.awakened_timer += dt;
            if self.state.awakened_timer > 2.4 {
                self.state.victory_shown = true;
                if self.state.is_daily {
                    self.daily_stats.record_completion(&self.daily.date_str, self.state.elapsed_sec.max(0.0) as u32);
                    save_daily_stats(&self.daily_stats);
                }
                self.state.modal = ActiveModal::Victory;
                self.sync_modal_transition(false);
            }
        }
        if let Some((_, rem)) = &mut self.state.toast {
            *rem -= dt;
            if *rem <= 0.0 {
                self.state.toast = None;
            }
        }
        if let Some((rem, _)) = &mut self.state.melody_strip {
            *rem -= dt;
            if *rem <= 0.0 {
                self.state.melody_strip = None;
            }
        }

        // Advance any active phonograph / organ melody sequence
        let mut finish_test = false;
        if let Some(mel) = &mut self.state.pending_melody {
            mel.timer -= dt;
            if mel.timer <= 0.0 {
                if mel.next_step < 4 {
                    let s = mel.next_step;
                    let note_idx = mel.notes[s];
                    self.audio.play_organ(ORGAN_NOTES[note_idx].1, 0.52);
                    if mel.is_target_clue {
                        self.state.melody_strip = Some((4.5, s as i32));
                    } else {
                        self.state.organ_pulse[s] = 1.2;
                    }
                    mel.next_step += 1;
                    mel.timer = mel.step_interval;
                } else {
                    finish_test = mel.test_on_finish;
                    self.state.pending_melody = None;
                }
            }
        }
        if finish_test {
            if self.state.is_organ_tuned() {
                if !self.state.conservatory_solved {
                    self.state.conservatory_solved = true;
                    self.state.dirty_beacons = true;
                    self.audio.play_carol_silent_night();
                    self.state.show_toast("Emerald light floods the glass dome — Clara's cadence rings across the bay!", 5.6);
                    self.check_all_conduits();
                }
            } else {
                self.state.show_toast("A dissonant chord echoes beneath the glass dome, then fades.", 4.2);
            }
        }

        if self.ignore_motion_timer > 0.0 {
            self.ignore_motion_timer = (self.ignore_motion_timer - dt).max(0.0);
        }
        if self.suppress_click_interact_timer > 0.0 {
            self.suppress_click_interact_timer = (self.suppress_click_interact_timer - dt).max(0.0);
        }
        if self.ride_board_cooldown > 0.0 {
            self.ride_board_cooldown = (self.ride_board_cooldown - dt).max(0.0);
        }
        self.sync_wasm_pointer_lock();
        let gp = self.gamepad.poll();
        self.state.gamepad_connected = gp.connected;
        if gp.just_connected {
            self.state.show_toast(
                "Controller connected — A Interact · X Lantern · Y/Start Journal · LT Zoom.",
                4.6,
            );
        }
        let mut gp_continue = false;
        let mut gp_start = false;
        if !self.state.started {
            self.player.gamepad_move = (0.0, 0.0);
            self.player.gamepad_sprint = false;
            if gp.interact {
                if self.state.has_saved_game {
                    gp_continue = true;
                } else {
                    gp_start = true;
                }
            }
        } else if matches!(self.state.modal, ActiveModal::None) {
            self.player.gamepad_move = (gp.move_x, gp.move_y);
            self.player.gamepad_sprint = gp.sprint;
            if gp.look_x != 0.0 || gp.look_y != 0.0 {
                let look_speed = 2.35 * self.state.settings.look_sens;
                let inv = if self.state.settings.invert_y { -1.0 } else { 1.0 };
                self.player.yaw -= gp.look_x * look_speed * dt;
                self.player.pitch = (self.player.pitch + gp.look_y * look_speed * dt * inv).clamp(-1.25, 1.25);
            }
            if gp.interact {
                if self.state.photo_mode {
                    self.snap_daguerreotype();
                } else if let Some(idx) = self.player.hovered_idx {
                    let act = self.realm.interactables()[idx].action;
                    self.handle_action(act);
                }
            }
            if gp.rb_pressed && !self.state.photo_mode {
                self.throw_snowball();
            }
            if gp.back {
                if self.state.photo_mode {
                    self.state.photo_mode = false;
                } else if !matches!(self.state.ride, RideState::Walking) {
                    self.disembark_ride();
                }
            }
            if gp.lantern {
                if self.state.photo_mode {
                    self.snap_daguerreotype();
                } else {
                    self.audio.unlock();
                    self.state.lantern_on = !self.state.lantern_on;
                    self.audio.play_lantern_toggle(self.state.lantern_on);
                    self.state.show_toast(
                        if self.state.lantern_on {
                            "Brass storm lantern lit."
                        } else {
                            "Brass storm lantern shuttered."
                        },
                        2.2,
                    );
                    save_state_to_storage(&self.state);
                }
            }
            if gp.journal {
                self.state.modal = ActiveModal::Journal { tab: JournalTab::Map };
                self.sync_modal_transition(false);
            } else if gp.help {
                self.state.modal = ActiveModal::Help;
                self.sync_modal_transition(false);
            }
            if gp.photo {
                self.state.photo_mode = !self.state.photo_mode;
                if self.state.photo_mode {
                    self.state.show_toast("Scenic Photo Mode — Space / A to snap · B, P, or Esc to exit.", 2.4);
                }
            }
            if gp.mute {
                self.state.muted = !self.state.muted;
                self.audio.set_muted(self.state.muted);
            }
        } else {
            self.player.gamepad_move = (0.0, 0.0);
            self.player.gamepad_sprint = false;
            if gp.back {
                self.state.modal = ActiveModal::None;
                self.sync_modal_transition(false);
            } else if gp.journal && matches!(self.state.modal, ActiveModal::Journal { .. }) {
                self.state.modal = ActiveModal::None;
                self.sync_modal_transition(false);
            } else if gp.help && matches!(self.state.modal, ActiveModal::Help) {
                self.state.modal = ActiveModal::None;
                self.sync_modal_transition(false);
            } else if gp.tab_prev || gp.tab_next {
                if let ActiveModal::Journal { tab } = self.state.modal {
                    let mut tabs = vec![
                        JournalTab::Map,
                        JournalTab::Page(0),
                        JournalTab::Page(1),
                        JournalTab::Page(2),
                        JournalTab::Page(3),
                        JournalTab::Page(4),
                    ];
                    if self.state.collected_pages[5] {
                        tabs.push(JournalTab::Page(5));
                    }
                    if self.state.collected_pages[6] {
                        tabs.push(JournalTab::Page(6));
                    }
                    if self.state.collected_pages[7] {
                        tabs.push(JournalTab::Page(7));
                    }
                    tabs.push(JournalTab::Gallery);
                    let pos = tabs.iter().position(|&t| t == tab).unwrap_or(0);
                    let next_pos = if gp.tab_next {
                        (pos + 1) % tabs.len()
                    } else {
                        (pos + tabs.len() - 1) % tabs.len()
                    };
                    self.state.modal = ActiveModal::Journal { tab: tabs[next_pos] };
                }
            }
        }

        let can_control = self.state.started && matches!(self.state.modal, ActiveModal::None);
        if self.player.mouse_locked && !can_control {
            self.set_mouse_look(false);
        }
        // Advance active scenic rides or normal player locomotion
        let bridge_lowered = self.state.bridge_lowered;
        match self.state.ride {
            RideState::Walking => {
                if self.player.update_movement_with(
                    dt,
                    can_control,
                    |x, z| self.realm.is_walkable(x, z, bridge_lowered),
                    |x, z| self.realm.terrain_height(x, z, bridge_lowered),
                ) {
                    let surf = self.realm.surface_kind(self.player.pos.x, self.player.pos.z, bridge_lowered);
                    self.audio.play_footstep_surface(surf);
                }
            }
            RideState::Cableway { progress, dir } => {
                let next_p = progress + dir * dt * 0.085;
                if next_p >= 1.0 || next_p <= 0.0 {
                    self.state.ride = RideState::Cableway { progress: next_p.clamp(0.0, 1.0), dir };
                    self.disembark_ride();
                } else {
                    self.state.ride = RideState::Cableway { progress: next_p, dir };
                    self.player.pos = self.realm.cableway_pos(next_p) + Vec3::Y * 1.45;
                }
            }
            RideState::SkiffCruise { progress } => {
                let next_p = progress + dt / 42.0;
                if next_p >= 1.0 {
                    self.disembark_ride();
                } else {
                    self.state.ride = RideState::SkiffCruise { progress: next_p };
                    let (skiff_pos, _) = self.realm.skiff_pose(next_p, t);
                    self.player.pos = skiff_pos + Vec3::Y * 1.75;
                }
            }
        }

        // Step flying snowballs, surface splatter decals, and burst puff particles
        let (t_snow, t_bell, t_owl) = self.realm.snowball_targets();
        let mut keep_snowballs = Vec::with_capacity(self.state.snowballs.len());
        let mut hit_snowman = false;
        let mut hit_bell = false;
        let mut hit_owl = false;
        let mut splat_hit = false;
        let mut splash_at: Option<Vec3> = None;
        let spawn_burst = |particles: &mut Vec<SnowParticle>, pos: Vec3, norm: Vec3, seed_base: f32| {
            let n = norm.normalize_or_zero();
            let n = if n.length_squared() < 1e-6 { Vec3::Y } else { n };
            let ref_up = if n.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
            let t1 = n.cross(ref_up).normalize();
            let t2 = n.cross(t1).normalize();
            for i in 0..7 {
                if particles.len() >= 64 {
                    particles.remove(0);
                }
                let ang = seed_base * 6.283 + i as f32 * (std::f32::consts::TAU / 7.0);
                let spread = 1.4 + ((seed_base * 11.3 + i as f32 * 2.7).sin() * 0.5 + 0.5) * 2.4;
                let fwd = 1.6 + ((seed_base * 7.1 + i as f32 * 1.9).cos() * 0.5 + 0.5) * 2.1;
                let vel = n * fwd + (t1 * ang.cos() + t2 * ang.sin()) * spread + Vec3::Y * 1.1;
                particles.push(SnowParticle {
                    pos: pos + n * 0.08,
                    vel,
                    age: 0.0,
                    life: 0.36 + (i as f32 * 0.045),
                    size: 0.065 + ((i % 3) as f32) * 0.022,
                });
            }
        };
        let mut splat_seed = (t * 7.31).fract();
        for mut sb in std::mem::take(&mut self.state.snowballs) {
            let prev = sb.pos;
            sb.age += dt;
            sb.vel.y -= 14.5 * dt;
            sb.pos += sb.vel * dt;
            splat_seed = (splat_seed + 0.371).fract();
            if let Some(sp) = t_snow {
                if (sb.pos.x - sp.x).hypot(sb.pos.z - sp.z) < 1.4 && (sb.pos.y - sp.y).abs() < 1.8 {
                    hit_snowman = true;
                    spawn_burst(&mut self.state.snow_particles, sb.pos, (prev - sb.pos).normalize_or_zero(), splat_seed);
                    continue;
                }
            }
            if let Some(bp) = t_bell {
                if sb.pos.distance(bp) < 1.3 {
                    hit_bell = true;
                    spawn_burst(&mut self.state.snow_particles, sb.pos, (prev - sb.pos).normalize_or_zero(), splat_seed);
                    continue;
                }
            }
            if let Some(op) = t_owl {
                if sb.pos.distance(op) < 0.95 {
                    hit_owl = true;
                    spawn_burst(&mut self.state.snow_particles, sb.pos, (prev - sb.pos).normalize_or_zero(), splat_seed);
                    continue;
                }
            }
            if let Some((hit_pos, norm)) = self.realm.collide_snowball(prev, sb.pos, bridge_lowered) {
                if self.state.snow_splats.len() >= 32 {
                    self.state.snow_splats.remove(0);
                }
                self.state.snow_splats.push(SnowSplat {
                    pos: hit_pos,
                    normal: norm,
                    age: 0.0,
                    radius: 0.34 + splat_seed * 0.14,
                    seed: splat_seed,
                });
                spawn_burst(&mut self.state.snow_particles, hit_pos, norm, splat_seed);
                splat_hit = true;
                continue;
            }
            if sb.pos.y <= 0.15 {
                let sp = Vec3::new(sb.pos.x, 0.2, sb.pos.z);
                splash_at = Some(sp);
                spawn_burst(&mut self.state.snow_particles, sp, Vec3::Y, splat_seed);
                continue;
            }
            if sb.age <= 4.5 {
                keep_snowballs.push(sb);
            }
        }
        self.state.snowballs = keep_snowballs;
        for splat in &mut self.state.snow_splats {
            splat.age += dt;
        }
        self.state.snow_splats.retain(|s| s.age < 24.0);
        for p in &mut self.state.snow_particles {
            p.age += dt;
            p.vel.y -= 14.0 * dt;
            p.pos += p.vel * dt;
        }
        self.state.snow_particles.retain(|p| p.age < p.life);
        if splat_hit {
            self.audio.play_snowball_splat();
        }
        if hit_snowman {
            self.state.snowman_tip_timer = 1.6;
            self.audio.play_sleigh_bells();
            self.state.show_toast("Direct hit! The Clockwork Snowman tips his brass hat with a jingle.", 3.0);
        }
        if hit_bell {
            self.state.bell_swing_timer = 3.2;
            self.audio.play_lighthouse_bell();
            self.state.show_toast("Clang! Your snowball tolls the bronze Harbor Bell.", 3.2);
        }
        if hit_owl {
            self.state.owl_react_timer = 1.9;
            self.audio.play_owl_hoot();
            self.state.show_toast("A startled hoot! The Clockwork Owl ruffles its copper wings.", 3.0);
        }
        if let Some(sp) = splash_at {
            self.state.splash_pos = Some((sp, 1.0));
            self.audio.play_snowball_splash();
        }

        if self.state.started {
            self.audio.update_ambient(
                self.player.pos,
                self.state.conduits_lit_count(),
                self.state.awakened,
                self.state.weather == state::WeatherMode::Blizzard,
                dt,
                &self.state.settings,
            );
        }
        self.realm.step_animations(dt, &mut self.state);
        self.player.shake_offset = if self.state.camera_shake > 0.001 {
            let amp = (self.state.camera_shake * self.state.camera_shake).min(1.5) * 0.036;
            Vec3::new((t * 31.0).sin() * amp * 0.65, (t * 43.0).cos() * amp, (t * 27.0).sin() * amp * 0.45)
        } else {
            Vec3::ZERO
        };

        // Build camera + projection
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        // Sync canvas backing size immediately on WASM using exact client size & clamped DPR
        #[cfg(target_arch = "wasm32")]
        let (logical_w, logical_h) = {
            let (cw, ch, pw, ph) = wasm_viewport_size(self.touch_mode);
            if let Some(el) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("aetherium-canvas"))
            {
                use wasm_bindgen::JsCast;
                if let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() {
                    if gpu.config.width != pw || gpu.config.height != ph {
                        canvas.set_width(pw);
                        canvas.set_height(ph);
                        gpu.resize(PhysicalSize::new(pw, ph));
                    }
                }
            }
            (cw.max(1.0) as f32, ch.max(1.0) as f32)
        };
        #[cfg(not(target_arch = "wasm32"))]
        let (logical_w, logical_h) = {
            let scale_f = gpu.window.scale_factor() as f32;
            (
                (gpu.config.width as f32 / scale_f.max(0.1)).max(1.0),
                (gpu.config.height as f32 / scale_f.max(0.1)).max(1.0),
            )
        };
        self.last_logical_size = (logical_w, logical_h);

        let aspect = (gpu.config.width as f32 / gpu.config.height.max(1) as f32).max(0.1);
        let zoom_target = if (self.player.zoom_held || gp.zoom) && can_control { 1.0 } else { 0.0 };
        self.state.zoom_blend += (zoom_target - self.state.zoom_blend) * (dt * 10.0).min(1.0);
        let base_fov = if aspect < 1.0 {
            (62.0 / aspect.sqrt()).min(88.0)
        } else {
            62.0
        };
        let fov_deg = base_fov + (28.0 - base_fov) * self.state.zoom_blend;
        let proj = Mat4::perspective_rh(fov_deg.to_radians(), aspect, 0.06, 340.0);

        let (cam_pos, view) = if !self.state.started {
            let orbit = t * 0.09 + 0.55;
            let cp = Vec3::new(orbit.sin() * 44.0, 17.0 + (t * 0.2).sin() * 1.4, orbit.cos() * 44.0 - 2.0);
            (cp, Mat4::look_at_rh(cp, Vec3::new(0.0, 6.2, -2.0), Vec3::Y))
        } else {
            (self.player.eye_pos(), self.player.view_matrix())
        };
        let view_proj = proj * view;
        self.last_view_proj = view_proj;

        self.player.update_hover(
            self.realm.interactables(),
            view_proj,
            logical_w,
            logical_h,
            can_control,
        );
        let hovered_action = self.player.hovered_idx.map(|i| self.realm.interactables()[i].action);

        // Sync dynamic textures only when dirty
        if self.state.dirty_gauges {
            self.state.dirty_gauges = false;
            let p = self.state.foundry_pressures();
            let solved = self.state.is_foundry_equilibrium();
            for (tex, lbl, val) in [
                (TexId::GaugeAlpha, "ALPHA", p[0]),
                (TexId::GaugeBeta, "BETA", p[1]),
                (TexId::GaugeGamma, "GAMMA", p[2]),
            ] {
                let (w, h, rgba) = render_gauge_rgba(lbl, val, self.state.foundry_target, solved);
                gpu.renderer.update_texture(tex, w, h, &rgba);
            }
        }
        if self.state.dirty_valves {
            self.state.dirty_valves = false;
            let v_texs = [
                TexId::ValvePlaque0,
                TexId::ValvePlaque1,
                TexId::ValvePlaque2,
                TexId::ValvePlaque3,
            ];
            for i in 0..4 {
                let (w, h, rgba) = render_valve_plaque_rgba(i, self.state.foundry_valve_deltas[i]);
                gpu.renderer.update_texture(v_texs[i], w, h, &rgba);
            }
        }
        for i in 0..4 {
            if self.state.dirty_pipes[i] {
                self.state.dirty_pipes[i] = false;
                let tex = [TexId::PipePlaque0, TexId::PipePlaque1, TexId::PipePlaque2, TexId::PipePlaque3][i];
                let (w, h, rgba) = render_pipe_plaque_rgba(i, self.state.organ_stops[i]);
                gpu.renderer.update_texture(tex, w, h, &rgba);
            }
        }
        if self.state.dirty_astrolabe {
            self.state.dirty_astrolabe = false;
            let (w, h, rgba) = render_astrolabe_readout_rgba(self.state.astrolabe_steps);
            gpu.renderer.update_texture(TexId::AstrolabeReadout, w, h, &rgba);
        }
        if self.state.dirty_chrono {
            self.state.dirty_chrono = false;
            let (w, h, rgba) = render_chronometer_dial_rgba(
                self.state.chrono_hour,
                self.state.chrono_quarter,
                self.state.chrono_tide,
                self.state.chrono_solved,
            );
            gpu.renderer.update_texture(TexId::ChronometerDial, w, h, &rgba);
        }
        if self.state.dirty_beacons {
            self.state.dirty_beacons = false;
            let b_texs = [TexId::BeaconSeal0, TexId::BeaconSeal1, TexId::BeaconSeal2, TexId::BeaconSeal3];
            let lits = [
                self.state.foundry_solved,
                self.state.conservatory_solved,
                self.state.observatory_solved,
                self.state.chrono_solved,
            ];
            for cid in 0..4 {
                let (w, h, rgba) = render_beacon_seal_rgba(cid, self.state.beacon_seal_order(cid), lits[cid]);
                gpu.renderer.update_texture(b_texs[cid], w, h, &rgba);
            }
        }
        let v_seal_texs = [TexId::VaultSeal0, TexId::VaultSeal1, TexId::VaultSeal2, TexId::VaultSeal3];
        for slot in 0..4 {
            if self.state.dirty_vault[slot] {
                self.state.dirty_vault[slot] = false;
                let (w, h, rgba) = render_vault_seal_rgba(slot, self.state.vault_seals[slot], self.state.vault_unlocked);
                gpu.renderer.update_texture(v_seal_texs[slot], w, h, &rgba);
            }
        }

        // Build scene draw commands & frame uniform
        let (frame_u, draws) = self.realm.build_frame(&self.state, t, view_proj, cam_pos, hovered_action);

        // Run egui frame (force logical CSS rect on WASM so DPR 3.0 iPhones match clamped backing buffer 1:1)
        #[allow(unused_mut)]
        let mut raw_input = gpu.egui_state.take_egui_input(&gpu.window);
        #[cfg(target_arch = "wasm32")]
        {
            raw_input.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(logical_w, logical_h),
            ));
        }
        let hovered_ref = self.player.hovered_idx.map(|i| &self.realm.interactables()[i]);
        let touch_mode = self.touch_mode;
        let touch_move = self.player.touch_move;
        let mut ui_actions = ui::UiActions::default();
        let full_output = gpu.egui_ctx.run(raw_input, |ctx| {
            ui_actions = ui::draw_ui(
                ctx,
                &mut self.state,
                self.realm.as_ref(),
                &self.daily,
                &self.daily_stats,
                self.player.pos,
                self.player.yaw,
                hovered_ref,
                self.player.mouse_locked,
                touch_mode,
                touch_move,
            );
        });
        let mut platform_output = full_output.platform_output;
        if self.player.mouse_locked {
            #[cfg(not(target_arch = "wasm32"))]
            {
                platform_output.cursor_icon = egui::CursorIcon::None;
            }
            #[cfg(target_arch = "wasm32")]
            {
                platform_output.cursor_icon = egui::CursorIcon::Default;
            }
        }
        gpu.egui_state.handle_platform_output(&gpu.window, platform_output);

        // Handle UI actions
        let modal_closed_by_click = ui_actions.modal_closed_by_click;
        let continue_clicked = ui_actions.continue_clicked || gp_continue;
        let start_clicked = ui_actions.start_clicked;
        let start_daily = ui_actions.start_daily || gp_start;
        let select_realm = ui_actions.select_realm;
        let copy_share_card = ui_actions.copy_share_card;
        let restart_clicked = ui_actions.restart_clicked;
        let interact_clicked = ui_actions.interact_clicked;
        if copy_share_card {
            let daily_opt = if self.state.is_daily { Some(&self.daily) } else { None };
            let card = format_share_card(daily_opt, self.state.realm_id, &self.state);
            gpu.egui_ctx.copy_text(card);
            self.state.show_toast("Copied result card to clipboard!", 3.2);
        }
        if let Some(target_realm) = select_realm {
            let was_started = self.state.started;
            let next_seed = state::runtime_entropy_seed();
            self.load_realm(target_realm, next_seed, false, None, was_started);
            if was_started {
                save_state_to_storage(&self.state);
                self.state.show_toast(format!("Arrived at {}.", target_realm.title()), 4.2);
            }
        }
        if start_daily {
            let rid = self.daily.realm_id;
            let dseed = self.daily.seed;
            let ddate = self.daily.date_str.clone();
            let dnum = self.daily.day_number;
            self.load_realm(rid, dseed, true, Some(ddate), true);
            self.audio.unlock();
            self.audio.start_ambient();
            save_state_to_storage(&self.state);
            self.state.show_toast(
                format!("Daily #{dnum:03}: {} — explore, solve, and share your time!", rid.title()),
                5.4,
            );
            if !self.touch_mode {
                if let Some(gpu) = &self.gpu {
                    apply_mouse_look(&gpu.window, &mut self.player, &mut self.ignore_motion_timer, true);
                }
            }
        }
        if continue_clicked {
            if let Some(loaded) = load_saved_progress() {
                let backend = self.state.backend_name.clone();
                let adapter = self.state.adapter_name.clone();
                let muted = self.state.muted;
                let gp_conn = self.state.gamepad_connected;
                self.state = loaded;
                self.state.started = true;
                self.state.has_saved_game = true;
                self.state.gamepad_connected = gp_conn;
                self.state.backend_name = backend;
                self.state.adapter_name = adapter;
                self.state.muted = muted;
                self.realm = realms::create_realm(self.state.realm_id);
                self.realm.update_labels(&self.state);
                let (sp, sy) = self.realm.spawn_pose();
                self.player.reset_at(sp, sy);
                self.sync_realm_meshes();
                self.audio.unlock();
                self.audio.start_ambient();
                self.state.show_toast(format!("Welcome back to {} — your expedition resumes.", self.state.realm_id.title()), 4.2);
                if !self.touch_mode {
                    if let Some(gpu) = &self.gpu {
                        apply_mouse_look(&gpu.window, &mut self.player, &mut self.ignore_motion_timer, true);
                    }
                }
            }
        }
        if start_clicked {
            clear_saved_progress();
            let rid = self.state.realm_id;
            let next_seed = state::runtime_entropy_seed();
            self.load_realm(rid, next_seed, false, None, true);
            self.audio.unlock();
            self.audio.start_ambient();
            save_state_to_storage(&self.state);
            self.state.show_toast(format!("Fresh expedition in {}. Read the weathered leaf ahead!", rid.title()), 5.0);
            if !self.touch_mode {
                if let Some(gpu) = &self.gpu {
                    apply_mouse_look(&gpu.window, &mut self.player, &mut self.ignore_motion_timer, true);
                }
            }
        }
        if restart_clicked {
            clear_saved_progress();
            let rid = self.state.realm_id;
            let next_seed = state::runtime_entropy_seed();
            self.load_realm(rid, next_seed, false, None, true);
            save_state_to_storage(&self.state);
            if !self.touch_mode {
                if let Some(gpu) = &self.gpu {
                    apply_mouse_look(&gpu.window, &mut self.player, &mut self.ignore_motion_timer, true);
                }
            }
        }
        if ui_actions.toggle_mute {
            self.state.muted = !self.state.muted;
            self.audio.set_muted(self.state.muted);
        }
        if ui_actions.toggle_lantern {
            self.audio.unlock();
            self.state.lantern_on = !self.state.lantern_on;
            self.audio.play_lantern_toggle(self.state.lantern_on);
            self.state.show_toast(
                if self.state.lantern_on {
                    "Brass storm lantern lit."
                } else {
                    "Brass storm lantern shuttered."
                },
                2.2,
            );
            save_state_to_storage(&self.state);
        }
        if ui_actions.settings_changed {
            save_state_to_storage(&self.state);
        }
        if ui_actions.exit_zoom {
            self.player.zoom_held = false;
        }
        let modal_win = self.gpu.as_ref().map(|g| &*g.window);
        sync_modal_transition_inner(
            modal_win,
            &self.state,
            &mut self.player,
            &mut self.prev_modal_open,
            &mut self.return_to_mouse_look,
            &mut self.ignore_motion_timer,
            &mut self.suppress_click_interact_timer,
            modal_closed_by_click && !self.touch_mode,
        );
        if !matches!(self.state.modal, ActiveModal::None) {
            self.clear_touch_state();
        }
        if interact_clicked && matches!(self.state.modal, ActiveModal::None) {
            if let Some(idx) = self.player.hovered_idx {
                let act = self.realm.interactables()[idx].action;
                self.handle_action(act);
            }
        }

        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        #[cfg(target_arch = "wasm32")]
        let effective_ppp = (gpu.config.width as f32 / logical_w.max(1.0)).max(0.5);
        #[cfg(not(target_arch = "wasm32"))]
        let effective_ppp = full_output.pixels_per_point;
        let tris = gpu.egui_ctx.tessellate(full_output.shapes, effective_ppp);
        let screen_desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [gpu.config.width, gpu.config.height],
            pixels_per_point: effective_ppp,
        };

        let output = match gpu.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                gpu.surface.configure(&gpu.renderer.device, &gpu.config);
                return;
            }
            Err(_) => return,
        };
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        // 1. 3D Scene Pass (Metal / WebGPU)
        gpu.renderer.render_scene(&view, &frame_u, &draws);

        let mut encoder = gpu.renderer.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("egui-encoder"),
        });

        // 2. Shared Victorian egui Overlay Pass
        for (id, delta) in &full_output.textures_delta.set {
            gpu.egui_renderer.update_texture(&gpu.renderer.device, &gpu.renderer.queue, *id, delta);
        }
        gpu.egui_renderer.update_buffers(&gpu.renderer.device, &gpu.renderer.queue, &mut encoder, &tris, &screen_desc);
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            gpu.egui_renderer.render(&mut pass.forget_lifetime(), &tris, &screen_desc);
        }
        for id in &full_output.textures_delta.free {
            gpu.egui_renderer.free_texture(id);
        }

        gpu.renderer.queue.submit(Some(encoder.finish()));
        output.present();
    }
}

impl ApplicationHandler<AppEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.init_started {
            return;
        }
        self.init_started = true;

        #[allow(unused_mut)]
        let mut attrs = Window::default_attributes()
            .with_title("AETHERIUM — The Clockwork Isle (Rust / wgpu)")
            .with_inner_size(PhysicalSize::new(1280, 760));

        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAttributesExtWebSys;
            let win = web_sys::window().expect("window");
            let doc = win.document().expect("document");
            let (_, _, pw, ph) = wasm_viewport_size(self.touch_mode);

            let canvas = doc
                .create_element("canvas")
                .expect("canvas")
                .dyn_into::<web_sys::HtmlCanvasElement>()
                .expect("HtmlCanvasElement");
            canvas.set_id("aetherium-canvas");
            canvas.set_width(pw);
            canvas.set_height(ph);
            if let Some(container) = doc.get_element_by_id("canvas-container") {
                let _ = container.append_child(&canvas);
            }
            attrs = attrs
                .with_inner_size(PhysicalSize::new(pw, ph))
                .with_canvas(Some(canvas));
        }

        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));

        #[cfg(not(target_arch = "wasm32"))]
        {
            match pollster::block_on(GpuContext::init(window)) {
                Ok(gpu) => {
                    self.state.backend_name = gpu.renderer.backend_name.clone();
                    self.state.adapter_name = gpu.renderer.adapter_name.clone();
                    self.gpu = Some(gpu);
                    self.sync_realm_meshes();
                }
                Err(e) => {
                    log::error!("GPU initialization failed: {e}");
                    event_loop.exit();
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let proxy = self.proxy.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match GpuContext::init(window).await {
                    Ok(gpu) => {
                        let _ = proxy.send_event(AppEvent::GpuReady(Box::new(gpu)));
                    }
                    Err(e) => {
                        let _ = proxy.send_event(AppEvent::GpuFailed(e));
                    }
                }
            });
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: AppEvent) {
        match event {
            #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
            AppEvent::GpuReady(mut gpu) => {
                self.state.backend_name = gpu.renderer.backend_name.clone();
                self.state.adapter_name = gpu.renderer.adapter_name.clone();
                #[cfg(target_arch = "wasm32")]
                {
                    if let Some(win) = web_sys::window() {
                        if let Some(doc) = win.document() {
                            if let Some(el) = doc.get_element_by_id("aetherium-canvas") {
                                use wasm_bindgen::JsCast;
                                if let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() {
                                    let (_, _, pw, ph) = wasm_viewport_size(self.touch_mode);
                                    canvas.set_width(pw);
                                    canvas.set_height(ph);
                                    gpu.resize(PhysicalSize::new(pw, ph));
                                }
                            }
                            if let Some(ov) = doc.get_element_by_id("loading-overlay") {
                                let _ = ov.class_list().add_1("hidden");
                            }
                        }
                    }
                }
                gpu.window.request_redraw();
                self.gpu = Some(*gpu);
                self.sync_realm_meshes();
            }
            AppEvent::GpuFailed(msg) => {
                log::error!("Async GPU init failed: {msg}");
                #[cfg(target_arch = "wasm32")]
                {
                    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                        if let Some(el) = doc.get_element_by_id("status-msg") {
                            el.set_text_content(Some(&format!("GPU initialization error: {msg}")));
                        }
                    }
                }
            }
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _device_id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
            self.sync_wasm_pointer_lock();
            if self.player.mouse_locked
                && self.ignore_motion_timer <= 0.0
                && self.state.started
                && matches!(self.state.modal, ActiveModal::None)
            {
                if dx.abs() < 400.0 && dy.abs() < 400.0 {
                    let sens = 0.0024 * self.state.settings.look_sens;
                    let inv = if self.state.settings.invert_y { -1.0 } else { 1.0 };
                    self.player.yaw -= (dx as f32) * sens;
                    self.player.pitch = (self.player.pitch - (dy as f32) * sens * inv).clamp(-1.25, 1.25);
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        self.sync_wasm_pointer_lock();
        let is_suppressed_release = self.suppress_next_egui_release
            && matches!(
                event,
                WindowEvent::MouseInput {
                    state: ElementState::Released,
                    button: MouseButton::Left,
                    ..
                }
            );
        if is_suppressed_release {
            self.suppress_next_egui_release = false;
        }
        let skip_egui = is_suppressed_release
            || (self.player.mouse_locked
                && matches!(event, WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. }));
        let egui_consumed = if skip_egui {
            false
        } else if let Some(gpu) = &mut self.gpu {
            gpu.egui_state.on_window_event(&gpu.window, &event).consumed
        } else {
            false
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Focused(false) => {
                self.player.keys.clear();
                self.player.zoom_held = false;
                self.clear_touch_state();
                self.set_mouse_look(false);
            }
            WindowEvent::Resized(sz) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(sz);
                }
            }
            WindowEvent::RedrawRequested => {
                self.tick();
                if let Some(gpu) = &self.gpu {
                    gpu.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event: ke, .. } => {
                if let PhysicalKey::Code(code) = ke.physical_key {
                    if ke.state == ElementState::Pressed {
                        self.player.keys.insert(code);
                        if self.state.started {
                            match code {
                                KeyCode::KeyE if matches!(self.state.modal, ActiveModal::None) => {
                                    if !matches!(self.state.ride, RideState::Walking) {
                                        self.disembark_ride();
                                    } else if let Some(idx) = self.player.hovered_idx {
                                        let act = self.realm.interactables()[idx].action;
                                        self.handle_action(act);
                                    }
                                }
                                KeyCode::KeyG if !ke.repeat && matches!(self.state.modal, ActiveModal::None) => {
                                    self.throw_snowball();
                                }
                                KeyCode::Space if !ke.repeat && matches!(self.state.modal, ActiveModal::None) => {
                                    if self.state.photo_mode {
                                        self.snap_daguerreotype();
                                    } else if matches!(self.state.ride, RideState::Walking) {
                                        self.audio.unlock();
                                        self.player.try_jump();
                                    }
                                }
                                KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4 | KeyCode::Digit5
                                    if !ke.repeat && matches!(self.state.modal, ActiveModal::None) =>
                                {
                                    let org_c = self.realm.organ_center();
                                    let d_org = (self.player.pos.x - org_c[0]).hypot(self.player.pos.z - org_c[1]);
                                    if d_org < 14.0 || self.state.conservatory_solved {
                                        let note_i = match code {
                                            KeyCode::Digit1 => 0,
                                            KeyCode::Digit2 => 1,
                                            KeyCode::Digit3 => 2,
                                            KeyCode::Digit4 => 3,
                                            _ => 4,
                                        };
                                        self.audio.unlock();
                                        self.audio.play_freeplay_note(ORGAN_NOTES[note_i].1, 0.72, self.state.organ_timbre);
                                        if note_i < 4 {
                                            self.state.organ_pulse[note_i] = 1.0;
                                        }
                                    }
                                }
                                KeyCode::KeyO if !ke.repeat => {
                                    self.state.modal = if matches!(self.state.modal, ActiveModal::Settings) {
                                        ActiveModal::None
                                    } else {
                                        ActiveModal::Settings
                                    };
                                    self.sync_modal_transition(false);
                                }
                                KeyCode::KeyJ if !ke.repeat => {
                                    self.state.modal = if matches!(self.state.modal, ActiveModal::Journal { .. }) {
                                        ActiveModal::None
                                    } else {
                                        ActiveModal::Journal { tab: JournalTab::Map }
                                    };
                                    self.sync_modal_transition(false);
                                }
                                KeyCode::KeyH if !ke.repeat => {
                                    self.state.modal = if matches!(self.state.modal, ActiveModal::Help) {
                                        ActiveModal::None
                                    } else {
                                        ActiveModal::Help
                                    };
                                    self.sync_modal_transition(false);
                                }
                                KeyCode::KeyM if !ke.repeat => {
                                    self.state.muted = !self.state.muted;
                                    self.audio.set_muted(self.state.muted);
                                }
                                KeyCode::KeyF if !ke.repeat => {
                                    self.audio.unlock();
                                    self.state.lantern_on = !self.state.lantern_on;
                                    self.audio.play_lantern_toggle(self.state.lantern_on);
                                    self.state.show_toast(
                                        if self.state.lantern_on {
                                            "Brass storm lantern lit."
                                        } else {
                                            "Brass storm lantern shuttered."
                                        },
                                        2.2,
                                    );
                                    self.save_progress();
                                }
                                KeyCode::KeyZ if !ke.repeat => {
                                    self.player.zoom_held = !self.player.zoom_held;
                                }
                                KeyCode::KeyP if !ke.repeat => {
                                    self.state.photo_mode = !self.state.photo_mode;
                                    if self.state.photo_mode {
                                        self.state.show_toast("Scenic Photo Mode — Space to snap · P or Esc to exit.", 2.4);
                                    }
                                }
                                KeyCode::Escape if !ke.repeat => {
                                    if !matches!(self.state.modal, ActiveModal::None) {
                                        self.state.modal = ActiveModal::None;
                                        self.sync_modal_transition(false);
                                    } else if self.state.photo_mode {
                                        self.state.photo_mode = false;
                                    } else if !matches!(self.state.ride, RideState::Walking) {
                                        self.disembark_ride();
                                    } else if self.player.zoom_held {
                                        self.player.zoom_held = false;
                                    } else if self.player.mouse_locked {
                                        self.set_mouse_look(false);
                                    }
                                }
                                _ => {}
                            }
                        }
                    } else {
                        self.player.keys.remove(&code);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(gpu) = &self.gpu {
                    let sf = gpu.window.scale_factor() as f32;
                    let (lx, ly) = (position.x as f32 / sf.max(0.1), position.y as f32 / sf.max(0.1));
                    self.player.mouse_pos = (lx, ly);
                    if !self.player.mouse_locked
                        && self.player.dragging
                        && !egui_consumed
                        && self.state.started
                        && matches!(self.state.modal, ActiveModal::None)
                    {
                        if let Some((px, py)) = self.player.last_mouse {
                            let dx = lx - px;
                            let dy = ly - py;
                            if dx.hypot(dy) > 3.0 {
                                self.player.drag_moved = true;
                            }
                            let sens = 0.0045 * self.state.settings.look_sens;
                            let inv = if self.state.settings.invert_y { -1.0 } else { 1.0 };
                            self.player.yaw -= dx * sens;
                            self.player.pitch = (self.player.pitch - dy * sens * inv).clamp(-1.2, 1.2);
                        }
                        self.player.last_mouse = Some((lx, ly));
                    }
                }
            }
            WindowEvent::Touch(touch) => {
                self.touch_mode = true;
                if matches!(touch.phase, TouchPhase::Started | TouchPhase::Ended) {
                    self.audio.unlock();
                }
                let Some(gpu) = &self.gpu else {
                    return;
                };
                let sf = gpu.window.scale_factor() as f32;
                let (lx, ly) = (
                    touch.location.x as f32 / sf.max(0.1),
                    touch.location.y as f32 / sf.max(0.1),
                );
                let (logical_w, logical_h) = self.last_logical_size;
                let can_play = self.state.started && matches!(self.state.modal, ActiveModal::None);
                if !can_play {
                    if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                        self.clear_touch_state();
                    }
                    return;
                }
                let stick_center = (78.0_f32, logical_h - 88.0_f32);
                match touch.phase {
                    TouchPhase::Started => {
                        if egui_consumed {
                            return;
                        }
                        let dist_stick = (lx - stick_center.0).hypot(ly - stick_center.1);
                        let in_stick_zone = dist_stick <= 110.0 || (lx < logical_w * 0.36 && ly > logical_h * 0.58);
                        if in_stick_zone && self.move_touch_id.is_none() {
                            self.move_touch_id = Some(touch.id);
                            self.move_touch_origin = stick_center;
                            let mut sx = (lx - stick_center.0) / 48.0;
                            let mut sy = (stick_center.1 - ly) / 48.0;
                            let len = sx.hypot(sy);
                            if len > 1.0 {
                                sx /= len;
                                sy /= len;
                            }
                            self.player.touch_move = (sx, sy);
                        } else if self.look_touch_id.is_none() {
                            self.look_touch_id = Some(touch.id);
                            self.look_touch_start = (lx, ly);
                            self.look_touch_last = (lx, ly);
                            self.look_touch_moved = false;
                            self.look_touch_time = self.state.total_time;
                            self.player.mouse_pos = (lx, ly);
                        }
                    }
                    TouchPhase::Moved => {
                        if self.move_touch_id == Some(touch.id) {
                            let (ox, oy) = self.move_touch_origin;
                            let mut sx = (lx - ox) / 48.0;
                            let mut sy = (oy - ly) / 48.0;
                            let len = sx.hypot(sy);
                            if len > 1.0 {
                                sx /= len;
                                sy /= len;
                            }
                            self.player.touch_move = (sx, sy);
                        } else if self.look_touch_id == Some(touch.id) {
                            let dx = lx - self.look_touch_last.0;
                            let dy = ly - self.look_touch_last.1;
                            if (lx - self.look_touch_start.0).hypot(ly - self.look_touch_start.1) > 12.0 {
                                self.look_touch_moved = true;
                            }
                            let sens = 0.0052 * self.state.settings.look_sens;
                            let inv = if self.state.settings.invert_y { -1.0 } else { 1.0 };
                            self.player.yaw -= dx * sens;
                            self.player.pitch = (self.player.pitch - dy * sens * inv).clamp(-1.25, 1.25);
                            self.look_touch_last = (lx, ly);
                        }
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        if self.move_touch_id == Some(touch.id) {
                            self.move_touch_id = None;
                            self.player.touch_move = (0.0, 0.0);
                        } else if self.look_touch_id == Some(touch.id) {
                            let elapsed = self.state.total_time - self.look_touch_time;
                            let is_tap = touch.phase == TouchPhase::Ended
                                && !self.look_touch_moved
                                && elapsed < 0.45
                                && self.suppress_click_interact_timer <= 0.0;
                            self.look_touch_id = None;
                            if is_tap {
                                if let Some(idx) = self.player.pick_at(
                                    self.realm.interactables(),
                                    self.last_view_proj,
                                    logical_w,
                                    logical_h,
                                    (lx, ly),
                                    8.5,
                                ) {
                                    let act = self.realm.interactables()[idx].action;
                                    self.handle_action(act);
                                }
                            }
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state: btn_state, button: MouseButton::Right, .. } => {
                if !self.touch_mode && self.state.started && matches!(self.state.modal, ActiveModal::None) {
                    self.player.zoom_held = btn_state == ElementState::Pressed;
                }
            }
            WindowEvent::MouseInput { state: btn_state, button: MouseButton::Left, .. } => {
                if self.touch_mode {
                    return;
                }
                if is_suppressed_release {
                    return;
                }
                if self.player.mouse_locked {
                    if btn_state == ElementState::Pressed {
                        self.audio.unlock();
                        if let Some(idx) = self.player.hovered_idx {
                            let act = self.realm.interactables()[idx].action;
                            let was_open = !matches!(self.state.modal, ActiveModal::None);
                            self.handle_action(act);
                            if !was_open && !matches!(self.state.modal, ActiveModal::None) {
                                self.suppress_next_egui_release = true;
                            }
                        }
                    }
                    return;
                }
                if egui_consumed {
                    return;
                }
                if !self.state.started || !matches!(self.state.modal, ActiveModal::None) {
                    return;
                }
                if btn_state == ElementState::Pressed {
                    self.audio.unlock();
                    self.set_mouse_look(true);
                    if !self.player.mouse_locked {
                        // Fallback to click-drag look when pointer lock is unavailable or pending async approval
                        self.player.dragging = true;
                        self.player.drag_moved = false;
                        self.player.last_mouse = Some(self.player.mouse_pos);
                    }
                } else if self.player.dragging {
                    self.player.dragging = false;
                    if !self.player.drag_moved && self.suppress_click_interact_timer <= 0.0 {
                        if let Some(idx) = self.player.hovered_idx {
                            let act = self.realm.interactables()[idx].action;
                            self.handle_action(act);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

fn save_state_to_storage(state: &GameState) {
    if !state.started {
        return;
    }
    let data = state.to_save_string();
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.set_item("aetherium_save_v1", &data);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let path = std::path::PathBuf::from(home).join(".aetherium_save_v1");
            let _ = std::fs::write(path, data);
        }
    }
}

fn load_saved_progress() -> Option<GameState> {
    #[cfg(target_arch = "wasm32")]
    {
        let storage = web_sys::window()?.local_storage().ok()??;
        let raw = storage.get_item("aetherium_save_v1").ok()??;
        GameState::from_save_string(&raw)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let home = std::env::var_os("HOME")?;
        let path = std::path::PathBuf::from(home).join(".aetherium_save_v1");
        let raw = std::fs::read_to_string(path).ok()?;
        GameState::from_save_string(&raw)
    }
}

fn clear_saved_progress() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.remove_item("aetherium_save_v1");
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let path = std::path::PathBuf::from(home).join(".aetherium_save_v1");
            let _ = std::fs::remove_file(path);
        }
    }
}

pub fn run_native() {
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::init();
    let event_loop = EventLoop::<AppEvent>::with_user_event().build().expect("event loop");
    let proxy = event_loop.create_proxy();
    let mut app = App::new(proxy);
    event_loop.run_app(&mut app).expect("run app");
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn run_wasm() {
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);
    let event_loop = EventLoop::<AppEvent>::with_user_event().build().expect("event loop");
    let proxy = event_loop.create_proxy();
    let app = App::new(proxy);
    use winit::platform::web::EventLoopExtWebSys;
    event_loop.spawn_app(app);
}

fn save_daily_stats(stats: &DailyStats) {
    let data = stats.to_storage_string();
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
            let _ = storage.set_item("aetherium_daily_v1", &data);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(home) = std::env::var_os("HOME") {
            let path = std::path::PathBuf::from(home).join(".aetherium_daily_v1");
            let _ = std::fs::write(path, data);
        }
    }
}

fn load_daily_stats() -> DailyStats {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item("aetherium_daily_v1").ok().flatten());
        raw.map(|r| DailyStats::from_storage_string(&r)).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let raw = std::env::var_os("HOME")
            .map(|h| std::path::PathBuf::from(h).join(".aetherium_daily_v1"))
            .and_then(|p| std::fs::read_to_string(p).ok());
        raw.map(|r| DailyStats::from_storage_string(&r)).unwrap_or_default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_validate_realms() -> Result<(), String> {
    for id in RealmId::ALL {
        let mut r = realms::create_realm(id);
        let mut st = GameState::with_seed(42);
        st.realm_id = id;
        r.update_labels(&st);
        let cells = realm::validate_realm_reachability(r.as_ref())?;
        let (spawn, _) = r.spawn_pose();
        let proj = Mat4::perspective_rh(62.0_f32.to_radians(), 16.0 / 9.0, 0.06, 340.0);
        let view = Mat4::look_at_rh(spawn, Vec3::new(0.0, 5.0, 0.0), Vec3::Y);
        let (_fu, draws) = r.build_frame(&st, 1.0, proj * view, spawn, None);
        println!(
            "REALM_VALID_OK: {} ({}) | reachable_cells={} | interactables={} | draws={}",
            id.title(),
            id.id_str(),
            cells,
            r.interactables().len(),
            draws.len(),
        );
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_smoke_test() -> Result<(), String> {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: Renderer::preferred_backends(),
            ..Default::default()
        });
        let adapter = Renderer::request_adapter_for(&instance, None).await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .map_err(|e| format!("request_device failed: {e}"))?;

        let (w, h) = (256u32, 256u32);
        let fmt = wgpu::TextureFormat::Rgba8UnormSrgb;
        let mut renderer = Renderer::new(device, queue, &adapter, fmt, w, h).await;

        let color_tex = renderer.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("smoke-color"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());

        for id in RealmId::ALL {
            let mut realm = realms::create_realm(id);
            let mut state = GameState::default();
            state.realm_id = id;
            realm.update_labels(&state);

            let terrain = geometry::make_terrain_mesh_with(140.0, 110, |x, z| {
                realm.terrain_height(x, z, false)
            });
            let ocean = geometry::make_ocean_mesh_with(380.0, 110, |x, z| {
                realm.terrain_height(x, z, false)
            });
            renderer.replace_mesh(MeshId::Terrain, &terrain);
            renderer.replace_mesh(MeshId::Ocean, &ocean);

            let cam_pos = Vec3::new(18.0, 14.0, 38.0);
            let proj = Mat4::perspective_rh(62.0_f32.to_radians(), 1.0, 0.15, 340.0);
            let view = Mat4::look_at_rh(cam_pos, Vec3::new(0.0, 5.5, 0.0), Vec3::Y);
            let (frame_u, draws) = realm.build_frame(&state, 1.25, proj * view, cam_pos, None);

            let mut encoder = renderer.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("smoke-enc") });
            renderer.encode_scene(&mut encoder, &color_view, &frame_u, &draws);

            let bytes_per_row = w * 4;
            let read_buf = renderer.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("smoke-read"),
                size: (bytes_per_row * h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &color_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &read_buf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(bytes_per_row),
                        rows_per_image: Some(h),
                    },
                },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            renderer.queue.submit(Some(encoder.finish()));

            let slice = read_buf.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |res| {
                let _ = tx.send(res);
            });
            renderer.device.poll(wgpu::Maintain::Wait);
            rx.recv().map_err(|e| format!("recv error: {e}"))?.map_err(|e| format!("map error: {e}"))?;

            let data = slice.get_mapped_range();
            let mut nonzero = 0usize;
            let first = [data[0], data[1], data[2]];
            let mut varied = false;
            for px in data.chunks_exact(4) {
                if px[0] > 0 || px[1] > 0 || px[2] > 0 {
                    nonzero += 1;
                }
                if px[0] != first[0] || px[1] != first[1] || px[2] != first[2] {
                    varied = true;
                }
            }
            drop(data);
            read_buf.unmap();

            if nonzero < (w * h / 2) as usize || !varied {
                return Err(format!("{} rendered frame unexpectedly blank (nonzero={nonzero}, varied={varied})", id.title()));
            }

            println!(
                "METAL_SMOKE_OK: {} | {} ({}) | {} draws | {}x{} px | nonzero={}/{} varied={}",
                id.title(),
                renderer.adapter_name,
                renderer.backend_name,
                draws.len(),
                w,
                h,
                nonzero,
                w * h,
                varied
            );
        }
        Ok(())
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_bench() -> Result<(), String> {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: Renderer::preferred_backends(),
            ..Default::default()
        });
        let adapter = Renderer::request_adapter_for(&instance, None).await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .map_err(|e| format!("request_device failed: {e}"))?;

        let fmt = wgpu::TextureFormat::Rgba8UnormSrgb;
        let mut renderer = Renderer::new(device, queue, &adapter, fmt, 1920, 1080).await;

        for id in RealmId::ALL {
            let mut realm = realms::create_realm(id);
            let mut state = GameState::default();
            state.realm_id = id;
            realm.update_labels(&state);

            let terrain = geometry::make_terrain_mesh_with(140.0, 110, |x, z| {
                realm.terrain_height(x, z, false)
            });
            let ocean = geometry::make_ocean_mesh_with(380.0, 110, |x, z| {
                realm.terrain_height(x, z, false)
            });
            renderer.replace_mesh(MeshId::Terrain, &terrain);
            renderer.replace_mesh(MeshId::Ocean, &ocean);

            let cam_pos = Vec3::new(12.0, 6.2, 11.0);
            let target = Vec3::new(-28.0, 8.5, 4.0);

            for &(w, h) in &[(1920u32, 1080u32), (2560u32, 1520u32)] {
                renderer.ensure_depth_size(w, h);
                let color_tex = renderer.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("bench-color"),
                    size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: fmt,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                });
                let color_view = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
                let aspect = w as f32 / h as f32;
                let proj = Mat4::perspective_rh(62.0_f32.to_radians(), aspect, 0.15, 340.0);
                let view = Mat4::look_at_rh(cam_pos, target, Vec3::Y);
                let vp = proj * view;

                for i in 0..5 {
                    let (frame_u, draws) = realm.build_frame(&state, 2.0 + i as f32 * 0.016, vp, cam_pos, None);
                    renderer.render_scene(&color_view, &frame_u, &draws);
                    renderer.device.poll(wgpu::Maintain::Wait);
                }

                let t0 = Instant::now();
                let frames = 30usize;
                for i in 0..frames {
                    let (frame_u, draws) = realm.build_frame(&state, 3.0 + i as f32 * 0.016, vp, cam_pos, None);
                    renderer.render_scene(&color_view, &frame_u, &draws);
                    renderer.device.poll(wgpu::Maintain::Wait);
                }
                let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let avg_ms = elapsed_ms / frames as f64;
                let fps = 1000.0 / avg_ms;
                let (total, sh, op, tr, st) = renderer.last_frame_stats;
                println!(
                    "METAL_BENCH_OK: {} | {} | {}x{} | {:.2} ms/frame ({:.1} FPS) | draws total={} shadow={} opaque={} trans={} steam={}",
                    id.title(), renderer.adapter_name, w, h, avg_ms, fps, total, sh, op, tr, st
                );
            }
        }
        Ok(())
    })
}
