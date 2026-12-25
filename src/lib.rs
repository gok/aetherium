pub mod audio;
pub mod geometry;
#[cfg(target_os = "macos")]
pub mod metalfx;
pub mod player;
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
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use audio::AudioEngine;
use player::PlayerController;
use renderer::Renderer;
use scene::WorldScene;
use state::{
    ActiveModal, GameState, InteractAction, JournalTab, PendingMelody, COMPASS_LABELS,
    ORGAN_NOTES,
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
    scene: WorldScene,
    player: PlayerController,
    audio: AudioEngine,
    last_frame: Instant,
    init_started: bool,
    prev_modal_open: bool,
    return_to_mouse_look: bool,
    ignore_motion_timer: f32,
    suppress_click_interact_timer: f32,
    suppress_next_egui_release: bool,
}

#[cfg(target_arch = "wasm32")]
fn is_wasm_pointer_locked() -> bool {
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
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if doc.pointer_lock_element().is_some() {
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
        let mut state = GameState::default();
        let mut scene = WorldScene::new();
        scene.update_labels(&state);
        state.dirty_gauges = true;
        Self {
            proxy,
            gpu: None,
            state,
            scene,
            player: PlayerController::new(),
            audio: AudioEngine::new(),
            last_frame: Instant::now(),
            init_started: false,
            prev_modal_open: false,
            return_to_mouse_look: false,
            ignore_motion_timer: 0.0,
            suppress_click_interact_timer: 0.0,
            suppress_next_egui_release: false,
        }
    }

    fn set_mouse_look(&mut self, locked: bool) {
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
                    self.audio.play_page();
                    self.state.modal = ActiveModal::Journal { tab: JournalTab::Page(idx) };
                    if is_new {
                        let pg = &state::JOURNAL_PAGES[idx];
                        self.state.show_toast(format!("Collected Journal Page {}: {}", pg.numeral, pg.title), 4.2);
                    }
                }
            }
            InteractAction::ToggleValve(idx) => {
                self.state.foundry_valves[idx] = !self.state.foundry_valves[idx];
                let open = self.state.foundry_valves[idx];
                self.audio.play_valve(open);
                self.state.dirty_gauges = true;
                if self.state.is_foundry_equilibrium() && !self.state.foundry_solved {
                    self.state.foundry_solved = true;
                    self.state.dirty_beacons = true;
                    self.audio.play_surge();
                    self.state.show_toast(
                        format!(
                            "A warm breath shudders through the copper veins — the Amber Steam Conduit awakens in {}-bar harmony.",
                            self.state.foundry_target
                        ),
                        5.6,
                    );
                    self.check_all_conduits();
                } else if !self.state.foundry_solved {
                    let p = self.state.foundry_pressures();
                    if p[0] > 7 || p[1] > 7 || p[2] > 7 {
                        self.state.show_toast(
                            format!(
                                "The chambers shriek under excess steam (A:{}, B:{}, G:{}) — seek Vance's Forge Covenant across the isle.",
                                p[0], p[1], p[2]
                            ),
                            4.2,
                        );
                    }
                }
            }
            InteractAction::ResetValves => {
                self.state.foundry_valves = [false; 4];
                self.state.dirty_gauges = true;
                self.audio.play_steam();
                self.state.show_toast("Steam hisses into the rafters as all four iron wheels seal shut.", 3.5);
            }
            InteractAction::CycleOrganPipe(idx) => {
                let next = (self.state.organ_stops[idx] + 1) % ORGAN_NOTES.len();
                self.state.organ_stops[idx] = next;
                self.state.organ_pulse[idx] = 1.0;
                self.state.dirty_pipes[idx] = true;
                self.audio.play_organ(ORGAN_NOTES[next].1, 0.55);
            }
            InteractAction::PlayPhonograph => {
                self.state.pending_melody = Some(PendingMelody {
                    timer: 0.0,
                    next_step: 0,
                    is_target_clue: true,
                    notes: self.state.organ_target,
                    step_interval: 0.62,
                    test_on_finish: false,
                });
                self.state.melody_strip = Some((3.4, -1));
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
                        self.audio.play_surge();
                        self.state.show_toast("Starlight pours through the brass dome — the Sapphire Conduit locks into the Orrery!", 5.6);
                        self.check_all_conduits();
                    }
                } else {
                    let s = self.state.astrolabe_steps;
                    self.state.show_toast(
                        format!(
                            "The lenses drift out of phase (Solar:{}, Lunar:{}, Aether:{}) — consult the Lookout Spyglass.",
                            COMPASS_LABELS[s[0]], COMPASS_LABELS[s[1]], COMPASS_LABELS[s[2]]
                        ),
                        4.8,
                    );
                }
            }
            InteractAction::OpenSpyglass => {
                self.audio.play_ratchet();
                self.state.modal = ActiveModal::Spyglass;
            }
            InteractAction::InspectTelegraph => {
                self.audio.play_ratchet();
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
                        self.audio.play_surge();
                        self.state.show_toast("The brass escapement rings like a harbor bell — the Violet Chrono Conduit awakens!", 5.8);
                        self.check_all_conduits();
                    }
                } else {
                    self.state.show_toast("The escapement catches out of phase — pair the Arrival Pier Semaphore watch with Observatory Page V's tide.", 5.0);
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
                        self.audio.play_surge();
                        self.state.show_toast("The four Chrono-Vault seals shatter in unison — the Aetherium Linking Engine stands unsealed!", 6.2);
                    }
                }
            }
            InteractAction::PullMasterIgnition => match self.state.try_lower_bridge() {
                Ok(()) => {
                    self.audio.play_lever();
                    self.audio.play_bridge();
                    self.state.show_toast("Great iron chains groan across the chasm — the North Sanctum Drawbridge descends into the mist!", 5.8);
                }
                Err(msg) => {
                    self.audio.play_error();
                    self.state.show_toast(msg, 4.5);
                }
            },
            InteractAction::ActivateLinkingEngine => {
                if !self.state.vault_unlocked {
                    self.audio.play_error();
                    self.state.show_toast("The Aether containment cage holds fast — set the four Vault Resonators to match the glowing Roman numerals on the awakened Orrery beacons in Central Plaza.", 6.0);
                } else if !self.state.awakened {
                    self.state.awakened = true;
                    self.state.awakened_timer = 0.0;
                    self.audio.play_finale();
                    self.state.show_toast("The Chrono-Vault blazes with dawn — the Aetherium Linking Engine opens the threshold!", 4.8);
                }
            }
        }
        self.scene.update_labels(&self.state);
        self.sync_modal_transition(false);
    }

    fn check_all_conduits(&mut self) {
        if self.state.conduits_lit_count() == 4 {
            self.state.show_toast("All four conduits blaze toward the Orrery! Note each beacon's glowing seal, then pull the Master Ignition lever.", 6.4);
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
                        self.state.melody_strip = Some((1.4, s as i32));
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
                    self.audio.play_surge();
                    self.state.show_toast("Emerald light floods the glass dome — Clara's cadence rings across the bay!", 5.6);
                    self.check_all_conduits();
                }
            } else {
                let played = self.state.organ_stops.map(|i| ORGAN_NOTES[i].0).join(" - ");
                self.state.show_toast(
                    format!(
                        "The pipes answer [{}] — listen to the Brass Phonograph in Central Plaza or Vance's third leaf in the Foundry.",
                        played
                    ),
                    4.8,
                );
            }
        }

        if self.ignore_motion_timer > 0.0 {
            self.ignore_motion_timer = (self.ignore_motion_timer - dt).max(0.0);
        }
        if self.suppress_click_interact_timer > 0.0 {
            self.suppress_click_interact_timer = (self.suppress_click_interact_timer - dt).max(0.0);
        }
        self.sync_wasm_pointer_lock();
        let can_control = self.state.started && matches!(self.state.modal, ActiveModal::None);
        if self.player.mouse_locked && !can_control {
            self.set_mouse_look(false);
        }
        if self.player.update_movement(dt, self.state.bridge_lowered, &self.scene.obstacles, &self.scene.walls, can_control) {
            self.audio.play_footstep();
        }
        self.scene.step_animations(dt, &mut self.state);

        // Build camera + projection
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        // Sync canvas backing size immediately on WASM (winit can leave it at 1x1 before first resize)
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(win) = web_sys::window() {
                if let Some(doc) = win.document() {
                    if let Some(el) = doc.get_element_by_id("aetherium-canvas") {
                        use wasm_bindgen::JsCast;
                        if let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() {
                            let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
                            let cw = (canvas.client_width() as f64).max(win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0));
                            let ch = (canvas.client_height() as f64).max(win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(760.0));
                            let pw = (cw * dpr).max(1.0) as u32;
                            let ph = (ch * dpr).max(1.0) as u32;
                            if gpu.config.width != pw || gpu.config.height != ph {
                                canvas.set_width(pw);
                                canvas.set_height(ph);
                                gpu.resize(PhysicalSize::new(pw, ph));
                            }
                        }
                    }
                }
            }
        }
        let aspect = (gpu.config.width as f32 / gpu.config.height.max(1) as f32).max(0.1);
        let proj = Mat4::perspective_rh(62.0_f32.to_radians(), aspect, 0.15, 340.0);

        let (cam_pos, view) = if !self.state.started {
            let orbit = t * 0.09 + 0.55;
            let cp = Vec3::new(orbit.sin() * 44.0, 17.0 + (t * 0.2).sin() * 1.4, orbit.cos() * 44.0 - 2.0);
            (cp, Mat4::look_at_rh(cp, Vec3::new(0.0, 6.2, -2.0), Vec3::Y))
        } else {
            (self.player.eye_pos(), self.player.view_matrix())
        };
        let view_proj = proj * view;

        let scale_f = gpu.window.scale_factor() as f32;
        self.player.update_hover(
            &self.scene.interactables,
            view_proj,
            gpu.config.width as f32 / scale_f.max(0.1),
            gpu.config.height as f32 / scale_f.max(0.1),
            can_control,
        );
        let hovered_action = self.player.hovered_idx.map(|i| self.scene.interactables[i].action);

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
        let (frame_u, draws) = self.scene.build_frame(&self.state, t, view_proj, cam_pos, hovered_action);

        // Run egui frame
        let raw_input = gpu.egui_state.take_egui_input(&gpu.window);
        let hovered_ref = self.player.hovered_idx.map(|i| &self.scene.interactables[i]);
        let mut ui_actions = ui::UiActions::default();
        let full_output = gpu.egui_ctx.run(raw_input, |ctx| {
            ui_actions = ui::draw_ui(ctx, &mut self.state, self.player.pos, self.player.yaw, hovered_ref, self.player.mouse_locked);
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
        let start_clicked = ui_actions.start_clicked;
        let restart_clicked = ui_actions.restart_clicked;
        if start_clicked {
            self.audio.unlock();
            self.state.started = true;
            self.state.elapsed_sec = 0.0;
            self.state.show_toast("Dusk lingers over the Arrival Pier. Read Aldous Vance's weathered leaf on the lectern ahead.", 5.6);
            apply_mouse_look(&gpu.window, &mut self.player, &mut self.ignore_motion_timer, true);
        }
        if restart_clicked {
            self.state.reset();
            self.player.reset();
            self.scene.update_labels(&self.state);
            apply_mouse_look(&gpu.window, &mut self.player, &mut self.ignore_motion_timer, true);
        }
        if ui_actions.toggle_mute {
            self.state.muted = !self.state.muted;
            self.audio.muted = self.state.muted;
        }
        sync_modal_transition_inner(
            Some(&gpu.window),
            &self.state,
            &mut self.player,
            &mut self.prev_modal_open,
            &mut self.return_to_mouse_look,
            &mut self.ignore_motion_timer,
            &mut self.suppress_click_interact_timer,
            modal_closed_by_click,
        );

        let tris = gpu.egui_ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
        let screen_desc = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [gpu.config.width, gpu.config.height],
            pixels_per_point: full_output.pixels_per_point,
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

        // 1. 3D Scene Pass (Metal / MetalFX / WebGPU)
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
            let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
            let iw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
            let ih = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(760.0);
            let pw = (iw * dpr).max(1.0) as u32;
            let ph = (ih * dpr).max(1.0) as u32;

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
                    self.state.metalfx_label = gpu.renderer.metalfx_status_label();
                    self.gpu = Some(gpu);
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
                                    let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
                                    let iw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
                                    let ih = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(760.0);
                                    let pw = (iw * dpr).max(1.0) as u32;
                                    let ph = (ih * dpr).max(1.0) as u32;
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
                    const SENS: f32 = 0.0024;
                    self.player.yaw -= (dx as f32) * SENS;
                    self.player.pitch = (self.player.pitch - (dy as f32) * SENS).clamp(-1.25, 1.25);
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
                self.set_mouse_look(false);
            }
            WindowEvent::Resized(sz) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(sz);
                    self.state.metalfx_label = gpu.renderer.metalfx_status_label();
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
                                    if let Some(idx) = self.player.hovered_idx {
                                        let act = self.scene.interactables[idx].action;
                                        self.handle_action(act);
                                    }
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
                                    self.audio.muted = self.state.muted;
                                }
                                #[cfg(target_os = "macos")]
                                KeyCode::KeyF if !ke.repeat => {
                                    if let Some(gpu) = &mut self.gpu {
                                        let next = !gpu.renderer.metalfx_enabled;
                                        gpu.renderer.set_metalfx_enabled(next);
                                        let lbl = gpu.renderer.metalfx_status_label();
                                        self.state.metalfx_label = lbl.clone();
                                        self.state.show_toast(format!("Upscaling: {lbl}"), 3.2);
                                    }
                                }
                                KeyCode::Escape if !ke.repeat => {
                                    if !matches!(self.state.modal, ActiveModal::None) {
                                        self.state.modal = ActiveModal::None;
                                        self.sync_modal_transition(false);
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
                            self.player.yaw -= dx * 0.0045;
                            self.player.pitch = (self.player.pitch - dy * 0.0045).clamp(-1.2, 1.2);
                        }
                        self.player.last_mouse = Some((lx, ly));
                    }
                }
            }
            WindowEvent::MouseInput { state: btn_state, button: MouseButton::Left, .. } => {
                if is_suppressed_release {
                    return;
                }
                if self.player.mouse_locked {
                    if btn_state == ElementState::Pressed {
                        self.audio.unlock();
                        if let Some(idx) = self.player.hovered_idx {
                            let act = self.scene.interactables[idx].action;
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
                            let act = self.scene.interactables[idx].action;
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

        let scene = WorldScene::new();
        let state = GameState::default();
        let cam_pos = Vec3::new(18.0, 14.0, 38.0);
        let proj = Mat4::perspective_rh(62.0_f32.to_radians(), 1.0, 0.15, 340.0);
        let view = Mat4::look_at_rh(cam_pos, Vec3::new(0.0, 5.5, 0.0), Vec3::Y);
        let (frame_u, draws) = scene.build_frame(&state, 1.25, proj * view, cam_pos, None);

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
            return Err(format!("Rendered frame unexpectedly blank (nonzero={nonzero}, varied={varied})"));
        }

        println!(
            "METAL_SMOKE_OK: {} ({}) | {} draws | {}x{} px | nonzero={}/{} varied={}",
            renderer.adapter_name,
            renderer.backend_name,
            draws.len(),
            w,
            h,
            nonzero,
            w * h,
            varied
        );

        #[cfg(target_os = "macos")]
        {
            let (mw, mh) = (1280u32, 720u32);
            renderer.set_metalfx_enabled(true);
            renderer.ensure_depth_size(mw, mh);
            let mfx_tex = renderer.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("smoke-metalfx-color"),
                size: wgpu::Extent3d { width: mw, height: mh, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: fmt,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let mfx_view = mfx_tex.create_view(&wgpu::TextureViewDescriptor::default());
            let mproj = Mat4::perspective_rh(62.0_f32.to_radians(), mw as f32 / mh as f32, 0.15, 340.0);
            let (mfu, mdraws) = scene.build_frame(&state, 1.25, mproj * view, cam_pos, None);
            renderer.render_scene(&mfx_view, &mfu, &mdraws);
            let bpr = mw * 4;
            let mbuf = renderer.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("smoke-metalfx-read"),
                size: (bpr * mh) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = renderer.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("smoke-mfx-copy") });
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &mfx_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &mbuf,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(bpr),
                        rows_per_image: Some(mh),
                    },
                },
                wgpu::Extent3d { width: mw, height: mh, depth_or_array_layers: 1 },
            );
            renderer.queue.submit(Some(enc.finish()));
            let mslice = mbuf.slice(..);
            let (mtx, mrx) = std::sync::mpsc::channel();
            mslice.map_async(wgpu::MapMode::Read, move |res| {
                let _ = mtx.send(res);
            });
            renderer.device.poll(wgpu::Maintain::Wait);
            mrx.recv().map_err(|e| format!("recv error: {e}"))?.map_err(|e| format!("map error: {e}"))?;
            let mdata = mslice.get_mapped_range();
            let mut mnz = 0usize;
            let mfirst = [mdata[0], mdata[1], mdata[2]];
            let mut mvaried = false;
            let mut min_rgb = [255u8; 3];
            let mut sum_rgb = [0u64; 3];
            for px in mdata.chunks_exact(4) {
                if px[0] > 0 || px[1] > 0 || px[2] > 0 { mnz += 1; }
                if px[0] != mfirst[0] || px[1] != mfirst[1] || px[2] != mfirst[2] { mvaried = true; }
                for c in 0..3 {
                    min_rgb[c] = min_rgb[c].min(px[c]);
                    sum_rgb[c] += px[c] as u64;
                }
            }
            let total_px = (mw * mh) as usize;
            let avg_rgb = [
                sum_rgb[0] as f64 / total_px as f64,
                sum_rgb[1] as f64 / total_px as f64,
                sum_rgb[2] as f64 / total_px as f64,
            ];
            drop(mdata);
            mbuf.unmap();
            let usages = renderer.metalfx_required_usages();
            let pct = mnz as f64 * 100.0 / total_px as f64;
            println!(
                "METALFX_SMOKE_OK: {} | nonzero={}/{} ({:.2}%) varied={} | min_rgb={:?} avg_rgb=({:.1},{:.1},{:.1}) | required_usages={:?}",
                renderer.metalfx_status_label(),
                mnz,
                total_px,
                pct,
                mvaried,
                min_rgb,
                avg_rgb[0],
                avg_rgb[1],
                avg_rgb[2],
                usages
            );
            if pct <= 95.0 || !mvaried {
                return Err(format!("MetalFX frame anomaly (nonzero={mnz}/{total_px} = {pct:.2}%, varied={mvaried})"));
            }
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
        let scene = WorldScene::new();
        let state = GameState::default();
        // Demanding gameplay view: across Central Clockwork Plaza toward Foundry smokestacks, steam grates & ocean
        let cam_pos = Vec3::new(12.0, 6.2, 11.0);
        let target = Vec3::new(-28.0, 8.5, 4.0);

        for &(w, h) in &[(1920u32, 1080u32), (2560u32, 1520u32)] {
            for &mfx in &[false, true] {
                renderer.set_metalfx_enabled(mfx);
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

                // Warmup
                for i in 0..5 {
                    let (frame_u, draws) = scene.build_frame(&state, 2.0 + i as f32 * 0.016, vp, cam_pos, None);
                    renderer.render_scene(&color_view, &frame_u, &draws);
                    renderer.device.poll(wgpu::Maintain::Wait);
                }

                // Timed batch of 30 frames
                let t0 = Instant::now();
                let frames = 30usize;
                for i in 0..frames {
                    let (frame_u, draws) = scene.build_frame(&state, 3.0 + i as f32 * 0.016, vp, cam_pos, None);
                    renderer.render_scene(&color_view, &frame_u, &draws);
                    renderer.device.poll(wgpu::Maintain::Wait);
                }
                let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let avg_ms = elapsed_ms / frames as f64;
                let fps = 1000.0 / avg_ms;
                let (total, sh, op, tr, st) = renderer.last_frame_stats;
                println!(
                    "METAL_BENCH_OK: {} | {}x{} [{}] | {:.2} ms/frame ({:.1} FPS) | draws total={} shadow={} opaque={} trans={} steam={}",
                    renderer.adapter_name, w, h, renderer.metalfx_status_label(), avg_ms, fps, total, sh, op, tr, st
                );
            }
        }
        Ok(())
    })
}
