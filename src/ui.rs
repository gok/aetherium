use egui::{Align2, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Stroke, Vec2};

use crate::scene::Interactable;
use crate::state::{
    ActiveModal, Daguerreotype, GameState, JournalTab, RideState, CHRONO_QUARTERS, JOURNAL_PAGES,
    LIGHTHOUSE_TINTS, RELIC_META, YULE_PATTERNS,
};
use crate::world::get_region_name;

const BRASS_LIGHT: Color32 = Color32::from_rgb(240, 207, 133);
const BRASS_MID: Color32 = Color32::from_rgb(198, 150, 68);
const MAHOGANY: Color32 = Color32::from_rgba_premultiplied(26, 16, 10, 232);
const PARCHMENT: Color32 = Color32::from_rgb(233, 217, 180);
const INK: Color32 = Color32::from_rgb(43, 29, 16);
const AMBER: Color32 = Color32::from_rgb(255, 184, 77);
const EMERALD: Color32 = Color32::from_rgb(59, 224, 164);
const SAPPHIRE: Color32 = Color32::from_rgb(92, 179, 255);
const VIOLET: Color32 = Color32::from_rgb(194, 124, 255);

#[derive(Default)]
pub struct UiActions {
    pub continue_clicked: bool,
    pub start_clicked: bool,
    pub restart_clicked: bool,
    pub toggle_mute: bool,
    pub toggle_lantern: bool,
    pub settings_changed: bool,
    pub modal_closed_by_click: bool,
    pub interact_clicked: bool,
}

fn gpu_label(state: &GameState) -> String {
    if state.adapter_name.trim().is_empty() {
        state.backend_name.clone()
    } else {
        format!("{} ({})", state.backend_name, state.adapter_name)
    }
}

fn paint_diamond_star(ui: &mut egui::Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let c = rect.center();
    let r = size * 0.48;
    let ir = size * 0.16;
    let pts = vec![
        c + Vec2::new(0.0, -r),
        c + Vec2::new(ir, -ir),
        c + Vec2::new(r, 0.0),
        c + Vec2::new(ir, ir),
        c + Vec2::new(0.0, r),
        c + Vec2::new(-ir, ir),
        c + Vec2::new(-r, 0.0),
        c + Vec2::new(-ir, -ir),
    ];
    ui.painter().add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn legend_row(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.5, color);
        ui.label(RichText::new(text).color(PARCHMENT));
    });
}

pub fn draw_ui(
    ctx: &egui::Context,
    state: &mut GameState,
    player_pos: glam::Vec3,
    player_yaw: f32,
    hovered: Option<&Interactable>,
    mouse_locked: bool,
    touch_mode: bool,
    touch_move: (f32, f32),
) -> UiActions {
    let mut actions = UiActions::default();

    let mut style = (*ctx.style()).clone();
    style.visuals.window_fill = MAHOGANY;
    style.visuals.window_stroke = Stroke::new(2.0_f32, BRASS_MID);
    style.visuals.override_text_color = Some(PARCHMENT);
    ctx.set_style(style);

    if !state.started {
        draw_title_overlay(ctx, state, &mut actions);
        return actions;
    }

    // Brass Monocle optical zoom bezel overlay
    if state.zoom_blend > 0.04 && matches!(state.modal, ActiveModal::None) {
        let zb = state.zoom_blend.clamp(0.0, 1.0);
        let screen = ctx.screen_rect();
        let c = screen.center();
        let r = screen.width().min(screen.height()) * (0.48 - 0.05 * zb);
        let zp = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, "zoom_bezel".into()));
        zp.circle_stroke(c, r + 240.0, Stroke::new(480.0_f32, Color32::from_rgba_unmultiplied(8, 6, 4, (zb * 165.0) as u8)));
        zp.circle_stroke(c, r, Stroke::new(3.5_f32, Color32::from_rgba_unmultiplied(212, 172, 92, (zb * 210.0) as u8)));
        zp.circle_stroke(c, r - 6.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(240, 207, 133, (zb * 130.0) as u8)));
        for tick in 0..8 {
            let a = (tick as f32 / 8.0) * std::f32::consts::TAU;
            let dir = Vec2::new(a.cos(), a.sin());
            zp.line_segment(
                [c + dir * (r - 18.0), c + dir * (r - 8.0)],
                Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(240, 207, 133, (zb * 140.0) as u8)),
            );
        }
    }

    // Golden-white Daguerreotype shutter flash overlay
    if state.shutter_flash > 0.01 {
        let fp = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "shutter_flash".into()));
        let a = (state.shutter_flash.clamp(0.0, 1.0) * 235.0) as u8;
        fp.rect_filled(
            ctx.screen_rect(),
            0.0,
            Color32::from_rgba_unmultiplied(255, 246, 222, a),
        );
    }

    if state.photo_mode && matches!(state.modal, ActiveModal::None) {
        if let Some((msg, _)) = &state.toast {
            egui::Area::new("photo_toast".into())
                .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -52.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(Color32::from_rgba_premultiplied(24, 15, 9, 205))
                        .stroke(Stroke::new(1.2_f32, BRASS_MID))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(14, 6))
                        .show(ui, |ui| {
                            ui.label(RichText::new(msg).color(BRASS_LIGHT).size(12.0));
                        });
                });
        }
        egui::Area::new("photo_hint".into())
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -16.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(18, 11, 7, 165))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(198, 150, 68, 110)))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(14, 5))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Press Space (or A) to Snap Daguerreotype · P / Esc to exit")
                                .color(PARCHMENT)
                                .size(11.0),
                        );
                    });
            });
        return actions;
    }

    draw_hud(ctx, state, player_pos, player_yaw, hovered, mouse_locked, touch_mode, touch_move, &mut actions);

    // Scenic Ride status pill
    if matches!(state.modal, ActiveModal::None) && !matches!(state.ride, RideState::Walking) {
        let msg = match state.ride {
            RideState::Cableway { .. } => "Aboard Aerial Cableway — Look around · Press Esc / B to Disembark",
            RideState::SkiffCruise { .. } => "Aboard Steam Skiff Cruise — Look around · Press Esc / B to Return",
            RideState::Walking => "",
        };
        egui::Area::new("ride_status_pill".into())
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, if ctx.screen_rect().width() < 960.0 { 102.0 } else { 52.0 }))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(24, 15, 9, 224))
                    .stroke(Stroke::new(1.4_f32, BRASS_LIGHT))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(16, 6))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).color(BRASS_LIGHT).size(12.0));
                    });
            });
    }

    if !matches!(state.modal, ActiveModal::None) {
        let dim = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, "modal_backdrop".into()));
        dim.rect_filled(
            ctx.screen_rect(),
            0.0,
            Color32::from_rgba_unmultiplied(10, 6, 4, 128),
        );
    }

    match state.modal {
        ActiveModal::None => {}
        ActiveModal::Journal { tab } => draw_journal_modal(ctx, state, tab, player_pos, player_yaw, &mut actions),
        ActiveModal::Spyglass => draw_spyglass_modal(ctx, state, &mut actions),
        ActiveModal::Telegraph => draw_telegraph_modal(ctx, state, &mut actions),
        ActiveModal::Help => draw_help_modal(ctx, state, touch_mode, &mut actions),
        ActiveModal::Settings => draw_settings_modal(ctx, state, &mut actions),
        ActiveModal::Victory => draw_victory_modal(ctx, state, &mut actions),
    }

    actions
}

fn draw_title_overlay(ctx: &egui::Context, state: &GameState, actions: &mut UiActions) {
    let screen = ctx.screen_rect();
    let (sw, sh) = (screen.width(), screen.height());
    let compact = sw < 640.0 || sh < 520.0;
    let margin_x = if compact { 20 } else { 44 };
    let margin_y = if compact { 18 } else { 34 };
    let max_w = (sw - margin_x as f32 * 2.0 - 24.0).clamp(210.0, 520.0);

    egui::Area::new("title_overlay".into())
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_premultiplied(20, 12, 8, 228))
                .stroke(Stroke::new(2.0_f32, BRASS_MID))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(margin_x, margin_y))
                .show(ui, |ui| {
                    ui.set_max_width(max_w);
                    egui::ScrollArea::vertical()
                        .max_height((sh - margin_y as f32 * 2.0 - 24.0).max(180.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                paint_diamond_star(ui, if compact { 24.0 } else { 30.0 }, AMBER);
                                ui.add_space(if compact { 2.0 } else { 4.0 });
                                ui.label(RichText::new("A MECHANICAL EXPLORATION").size(if compact { 10.5 } else { 12.0 }).color(BRASS_MID).strong());
                                ui.add_space(if compact { 3.0 } else { 6.0 });
                                ui.label(RichText::new("AETHERIUM").size(if compact { 32.0 } else { 46.0 }).color(BRASS_LIGHT).strong());
                                ui.label(RichText::new("The Clockwork Isle").size(if compact { 15.0 } else { 18.0 }).italics().color(PARCHMENT));
                                ui.add_space(4.0);
                                ui.label(RichText::new("A Steampunk Winter's Tale · Yule Edition").size(if compact { 11.5 } else { 12.5 }).color(Color32::from_rgb(174, 214, 240)));
                                ui.add_space(if compact { 10.0 } else { 16.0 });
                                ui.label(
                                    RichText::new("Three winters ago, Master Artificer Aldous Vance vanished into the twilight, leaving the Clockwork Isle suspended at the edge of dusk. Walk its silent piers, study its forgotten instruments, and uncover what still sleeps beneath the copper spires.")
                                        .size(if compact { 12.5 } else { 14.0 })
                                        .color(Color32::from_rgb(220, 204, 170)),
                                );
                                ui.add_space(if compact { 14.0 } else { 22.0 });
                                if state.has_saved_game {
                                    let cont_btn = egui::Button::new(RichText::new("CONTINUE EXPEDITION").size(if compact { 14.5 } else { 16.0 }).strong().color(INK))
                                        .fill(BRASS_LIGHT)
                                        .stroke(Stroke::new(2.0_f32, AMBER))
                                        .min_size(Vec2::new((max_w - 16.0).min(260.0), 44.0))
                                        .corner_radius(CornerRadius::same(4));
                                    if ui.add(cont_btn).clicked() {
                                        actions.continue_clicked = true;
                                    }
                                    ui.add_space(8.0);
                                    let new_btn = egui::Button::new(RichText::new("NEW EXPEDITION (FRESH SEED)").size(if compact { 11.5 } else { 12.5 }).color(BRASS_LIGHT))
                                        .fill(Color32::from_rgba_premultiplied(36, 22, 14, 220))
                                        .stroke(Stroke::new(1.2_f32, BRASS_MID))
                                        .min_size(Vec2::new((max_w - 16.0).min(260.0), 34.0))
                                        .corner_radius(CornerRadius::same(4));
                                    if ui.add(new_btn).clicked() {
                                        actions.start_clicked = true;
                                    }
                                } else {
                                    let btn = egui::Button::new(RichText::new("BEGIN EXPEDITION").size(if compact { 14.5 } else { 16.0 }).strong().color(INK))
                                        .fill(BRASS_LIGHT)
                                        .stroke(Stroke::new(2.0_f32, AMBER))
                                        .min_size(Vec2::new((max_w - 16.0).min(230.0), 44.0))
                                        .corner_radius(CornerRadius::same(4));
                                    if ui.add(btn).clicked() {
                                        actions.start_clicked = true;
                                    }
                                }
                                ui.add_space(if compact { 10.0 } else { 16.0 });
                                ui.label(
                                    RichText::new(format!("Rust · wgpu · WGSL  |  Backend: {}", gpu_label(state)))
                                        .size(if compact { 10.0 } else { 11.0 })
                                        .color(BRASS_MID),
                                );
                            });
                        });
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn draw_hud(
    ctx: &egui::Context,
    state: &mut GameState,
    player_pos: glam::Vec3,
    player_yaw: f32,
    hovered: Option<&Interactable>,
    mouse_locked: bool,
    touch_mode: bool,
    touch_move: (f32, f32),
    actions: &mut UiActions,
) {
    let screen = ctx.screen_rect();
    let (sw, sh) = (screen.width(), screen.height());
    let compact = sw < 640.0 || sh < 520.0;

    // Top-left: Location banner & Conduit Gems
    egui::Area::new("hud_tl".into())
        .anchor(Align2::LEFT_TOP, Vec2::new(if compact { 10.0 } else { 18.0 }, if compact { 10.0 } else { 16.0 }))
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_premultiplied(24, 15, 9, 215))
                .stroke(Stroke::new(1.5_f32, BRASS_MID))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::symmetric(if compact { 8 } else { 14 }, if compact { 5 } else { 7 }))
                .show(ui, |ui| {
                    if compact {
                        ui.set_max_width((sw * 0.54).max(130.0));
                    }
                    ui.horizontal(|ui| {
                        paint_diamond_star(ui, if compact { 10.0 } else { 13.0 }, AMBER);
                        ui.label(
                            RichText::new(get_region_name(player_pos.x, player_pos.z).to_uppercase())
                                .size(if compact { 11.0 } else { 14.0 })
                                .strong()
                                .color(BRASS_LIGHT),
                        );
                    });
                });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                if compact {
                    conduit_pill_compact(ui, "S", AMBER, state.foundry_solved);
                    conduit_pill_compact(ui, "H", EMERALD, state.conservatory_solved);
                    conduit_pill_compact(ui, "C", SAPPHIRE, state.observatory_solved);
                    conduit_pill_compact(ui, "T", VIOLET, state.chrono_solved);
                } else {
                    conduit_pill(ui, "STEAM", AMBER, state.foundry_solved);
                    conduit_pill(ui, "HARMONIC", EMERALD, state.conservatory_solved);
                    conduit_pill(ui, "CELESTIAL", SAPPHIRE, state.observatory_solved);
                    conduit_pill(ui, "CHRONO", VIOLET, state.chrono_solved);
                }
            });
        });

    // Top-right: Buttons
    egui::Area::new("hud_tr".into())
        .anchor(Align2::RIGHT_TOP, Vec2::new(if compact { -10.0 } else { -18.0 }, if compact { 10.0 } else { 16.0 }))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let pages = state.pages_found_count();
                let jlabel = if compact {
                    format!("J {pages}/5")
                } else if pages > 0 {
                    format!("Journal [J] ({pages}/5)")
                } else {
                    "Journal [J]".to_string()
                };
                if hud_button_sized(ui, &jlabel, compact) {
                    if matches!(state.modal, ActiveModal::Journal { .. }) {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    } else {
                        state.modal = ActiveModal::Journal { tab: JournalTab::Map };
                    }
                }
                if hud_button_sized(ui, if compact { "Opt" } else { "Settings [O]" }, compact) {
                    if matches!(state.modal, ActiveModal::Settings) {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    } else {
                        state.modal = ActiveModal::Settings;
                    }
                }
                if hud_button_sized(ui, if compact { "?" } else { "Help [H]" }, compact) {
                    if matches!(state.modal, ActiveModal::Help) {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    } else {
                        state.modal = ActiveModal::Help;
                    }
                }
                let llabel = if compact {
                    "☀"
                } else if state.lantern_on {
                    "Lantern On [F]"
                } else {
                    "Lantern [F]"
                };
                if hud_button_lit(ui, llabel, compact, state.lantern_on) {
                    actions.toggle_lantern = true;
                }
                let mlabel = if compact {
                    if state.muted { "X" } else { "♪" }
                } else if state.muted {
                    "Muted [M]"
                } else {
                    "Audio [M]"
                };
                if hud_button_sized(ui, mlabel, compact) {
                    actions.toggle_mute = true;
                }
            });
        });

    // Diegetic Brass Compass Ribbon (top center on desktop, below top HUD on narrow/mobile)
    if matches!(state.modal, ActiveModal::None) && state.melody_strip.is_none() {
        let wide = sw >= 960.0;
        let cw = if wide { 210.0 } else { 156.0 };
        let ch = if wide { 26.0 } else { 22.0 };
        let cy = if wide { 15.0 } else { 68.0 };
        egui::Area::new("brass_compass".into())
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, cy))
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(cw, ch), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, 12.0, Color32::from_rgba_premultiplied(22, 14, 8, 200));
                p.rect_stroke(rect, 12.0, Stroke::new(1.2_f32, BRASS_MID), egui::StrokeKind::Inside);

                let heading = (-player_yaw).rem_euclid(std::f32::consts::TAU);
                let half_fov = std::f32::consts::FRAC_PI_2;
                let inner_w = cw - 20.0;
                let cx = rect.center().x;

                for k in 0..16 {
                    let ang = (k as f32 / 16.0) * std::f32::consts::TAU;
                    let mut diff = ang - heading;
                    while diff > std::f32::consts::PI { diff -= std::f32::consts::TAU; }
                    while diff < -std::f32::consts::PI { diff += std::f32::consts::TAU; }
                    if diff.abs() > half_fov {
                        continue;
                    }
                    let u = diff / half_fov;
                    let px = cx + u * (inner_w * 0.5);
                    let edge_fade = (1.0 - (u.abs() - 0.72).max(0.0) / 0.28).clamp(0.0, 1.0);
                    let alpha = (edge_fade * 235.0) as u8;
                    if k % 2 == 0 {
                        let lbl = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][k / 2];
                        let col = if k == 0 {
                            Color32::from_rgba_unmultiplied(AMBER.r(), AMBER.g(), AMBER.b(), alpha)
                        } else {
                            Color32::from_rgba_unmultiplied(PARCHMENT.r(), PARCHMENT.g(), PARCHMENT.b(), alpha)
                        };
                        p.text(
                            Pos2::new(px, rect.center().y + 1.5),
                            Align2::CENTER_CENTER,
                            lbl,
                            egui::FontId::proportional(if k == 0 { 11.5 } else { 9.5 }),
                            col,
                        );
                    } else {
                        p.line_segment(
                            [Pos2::new(px, rect.bottom() - 5.0), Pos2::new(px, rect.bottom() - 1.5)],
                            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(198, 150, 68, (edge_fade * 145.0) as u8)),
                        );
                    }
                }
                // Center golden brass lubber triangle
                let tip = Pos2::new(cx, rect.top() + 5.5);
                p.add(egui::Shape::convex_polygon(
                    vec![tip, tip + Vec2::new(-3.8, -4.5), tip + Vec2::new(3.8, -4.5)],
                    BRASS_LIGHT,
                    Stroke::NONE,
                ));
            });
    }

    // Center brass reticle & unlocked-cursor cue
    if matches!(state.modal, ActiveModal::None) {
        let center = ctx.screen_rect().center();
        let active = hovered.is_some();
        let col = if active {
            Color32::from_rgb(255, 224, 128)
        } else if mouse_locked || touch_mode {
            Color32::from_rgba_unmultiplied(240, 207, 133, 185)
        } else {
            Color32::from_rgba_unmultiplied(240, 207, 133, 90)
        };
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, "reticle".into()));
        let r = if active { 11.0 } else { 9.0 };
        painter.circle_stroke(center, r, Stroke::new(1.4_f32, col));
        painter.circle_filled(center, 2.2, col);
        painter.line_segment([center + Vec2::new(-r - 5.0, 0.0), center + Vec2::new(-r + 3.0, 0.0)], Stroke::new(1.3_f32, col));
        painter.line_segment([center + Vec2::new(r - 3.0, 0.0), center + Vec2::new(r + 5.0, 0.0)], Stroke::new(1.3_f32, col));
        painter.line_segment([center + Vec2::new(0.0, -r - 5.0), center + Vec2::new(0.0, -r + 3.0)], Stroke::new(1.3_f32, col));
        painter.line_segment([center + Vec2::new(0.0, r - 3.0), center + Vec2::new(0.0, r + 5.0)], Stroke::new(1.3_f32, col));

        if !touch_mode && !mouse_locked && state.melody_strip.is_none() {
            egui::Area::new("cursor_free_pill".into())
                .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -52.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(Color32::from_rgba_premultiplied(24, 15, 9, 212))
                        .stroke(Stroke::new(1.2_f32, BRASS_MID))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(14, 5))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Cursor Free — Click Scene to Resume Mouse Look")
                                    .size(12.0)
                                    .color(BRASS_LIGHT),
                            );
                        });
                });
        }

        if let Some(h) = hovered {
            egui::Area::new("hover_tip".into())
                .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, 44.0))
                .show(ctx, |ui| {
                    let cue = if touch_mode {
                        format!("Tap — {}", h.hint)
                    } else if state.gamepad_connected {
                        format!("A / Click / E — {}", h.hint)
                    } else {
                        format!("Click or E — {}", h.hint)
                    };
                    let resp = Frame::new()
                        .fill(Color32::from_rgba_premultiplied(18, 11, 6, 228))
                        .stroke(Stroke::new(1.2_f32, BRASS_MID))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(14, 7))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(&h.label).color(BRASS_LIGHT).strong().size(13.5));
                                ui.label(RichText::new(cue).color(PARCHMENT).size(11.5));
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() {
                        actions.interact_clicked = true;
                    }
                });
        }

        // Steampunk brass virtual thumbstick on touch devices
        if touch_mode {
            let stick_c = Pos2::new(78.0, sh - 88.0);
            let outer_r = 52.0_f32;
            painter.circle_filled(stick_c, outer_r, Color32::from_rgba_unmultiplied(18, 11, 6, 110));
            painter.circle_stroke(stick_c, outer_r, Stroke::new(1.8_f32, Color32::from_rgba_unmultiplied(216, 176, 92, 165)));
            for dir in [
                Vec2::new(0.0, -1.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, 1.0),
                Vec2::new(-1.0, 0.0),
            ] {
                painter.line_segment(
                    [stick_c + dir * (outer_r - 8.0), stick_c + dir * (outer_r - 2.0)],
                    Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(240, 207, 133, 140)),
                );
            }
            let knob_off = Vec2::new(touch_move.0 * 38.0, -touch_move.1 * 38.0);
            let knob_c = stick_c + knob_off;
            painter.circle_filled(knob_c, 22.0, Color32::from_rgba_unmultiplied(198, 150, 68, 155));
            painter.circle_stroke(knob_c, 22.0, Stroke::new(1.6_f32, BRASS_LIGHT));
            painter.circle_filled(knob_c, 5.0, BRASS_LIGHT);
        }
    }

    // Phonograph visual wax-cylinder contour strip (no raw note-name spoilers!)
    if let Some((_, active_idx)) = state.melody_strip {
        egui::Area::new("melody_strip".into())
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, if compact { 88.0 } else { 72.0 }))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(MAHOGANY)
                    .stroke(Stroke::new(1.5_f32, BRASS_MID))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("WAX CYLINDER").color(BRASS_LIGHT).size(12.0));
                            let bar_heights = [10.0_f32, 15.0, 20.0, 26.0, 33.0];
                            for (idx, numeral) in ["I", "II", "III", "IV"].iter().enumerate() {
                                let lit = active_idx == idx as i32;
                                let bh = bar_heights[state.organ_target[idx].min(4)];
                                ui.vertical(|ui| {
                                    ui.set_width(24.0);
                                    let (slot, _) = ui.allocate_exact_size(Vec2::new(22.0, 35.0), egui::Sense::hover());
                                    let bar = Rect::from_min_max(
                                        Pos2::new(slot.center().x - 6.0, slot.bottom() - bh),
                                        Pos2::new(slot.center().x + 6.0, slot.bottom()),
                                    );
                                    ui.painter().rect_filled(
                                        bar,
                                        CornerRadius::same(3),
                                        if lit { EMERALD } else { BRASS_MID },
                                    );
                                    if lit {
                                        ui.painter().rect_stroke(
                                            bar,
                                            CornerRadius::same(3),
                                            Stroke::new(1.2_f32, Color32::WHITE),
                                            egui::StrokeKind::Outside,
                                        );
                                    }
                                    ui.label(RichText::new(*numeral).strong().size(10.0).color(if lit { EMERALD } else { PARCHMENT }));
                                });
                            }
                        });
                    });
            });
    }

    // Toast notification (comfortably above bottom controls hint strip / thumbstick)
    if let Some((msg, _)) = &state.toast {
        let max_toast_w = (sw - 28.0).clamp(200.0, 560.0);
        let toast_y = if touch_mode && sh < 500.0 {
            -16.0
        } else if touch_mode {
            -156.0
        } else {
            -56.0
        };
        egui::Area::new("toast_bar".into())
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, toast_y))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(32, 20, 12, 238))
                    .stroke(Stroke::new(1.5_f32, BRASS_LIGHT))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::symmetric(if compact { 12 } else { 18 }, if compact { 7 } else { 9 }))
                    .show(ui, |ui| {
                        ui.set_max_width(max_toast_w);
                        ui.label(RichText::new(msg).color(Color32::from_rgb(255, 242, 206)).size(if compact { 12.0 } else { 13.5 }));
                    });
            });
    }

    // Bottom hint strip
    if touch_mode {
        if matches!(state.modal, ActiveModal::None) {
            egui::Area::new("bottom_hint_touch".into())
                .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-12.0, -14.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(Color32::from_rgba_premultiplied(18, 11, 7, 165))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(198, 150, 68, 95)))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(12, 5))
                        .show(ui, |ui| {
                            ui.label(RichText::new("Drag to Look · Tap Objects").size(10.5).color(PARCHMENT));
                        });
                });
        }
    } else {
        egui::Area::new("bottom_hint".into())
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -12.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(18, 11, 7, 175))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(198, 150, 68, 95)))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::symmetric(16, 5))
                    .show(ui, |ui| {
                        let hint = if mouse_locked {
                            "WASD Move · Click/E Interact · G Snowball · F Lantern · Z/RMB Zoom · P Photo · O Set · Esc · J/H/M"
                        } else {
                            "Click Look · WASD Move · E Interact · G Snowball · F Lantern · Z Zoom · P Photo · O Set · J/H/M"
                        };
                        ui.add(
                            egui::Label::new(RichText::new(hint).size(11.5).color(PARCHMENT))
                                .wrap_mode(egui::TextWrapMode::Extend),
                        );
                    });
            });
    }
}

fn conduit_pill_compact(ui: &mut egui::Ui, label: &str, color: Color32, lit: bool) {
    Frame::new()
        .fill(Color32::from_rgba_premultiplied(20, 12, 8, 210))
        .stroke(Stroke::new(1.0_f32, if lit { BRASS_LIGHT } else { BRASS_MID }))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(6, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), egui::Sense::hover());
                let fill = if lit { color } else { Color32::from_rgb(56, 44, 34) };
                ui.painter().circle_filled(rect.center(), 3.5, fill);
                ui.label(RichText::new(label).size(9.5).strong().color(if lit { Color32::WHITE } else { PARCHMENT }));
            });
        });
}

fn hud_button_sized(ui: &mut egui::Ui, label: &str, compact: bool) -> bool {
    hud_button_lit(ui, label, compact, false)
}

fn hud_button_lit(ui: &mut egui::Ui, label: &str, compact: bool, lit: bool) -> bool {
    let text_col = if lit { AMBER } else { PARCHMENT };
    let border_col = if lit { AMBER } else { BRASS_MID };
    let fill_col = if lit {
        Color32::from_rgba_premultiplied(52, 34, 14, 232)
    } else {
        Color32::from_rgba_premultiplied(26, 16, 10, 222)
    };
    let btn = egui::Button::new(RichText::new(label).size(if compact { 11.5 } else { 12.5 }).color(text_col))
        .fill(fill_col)
        .stroke(Stroke::new(if lit { 1.6_f32 } else { 1.2_f32 }, border_col))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(if compact { 32.0 } else { 72.0 }, if compact { 32.0 } else { 28.0 }));
    ui.add(btn).clicked()
}

fn conduit_pill(ui: &mut egui::Ui, label: &str, color: Color32, lit: bool) {
    Frame::new()
        .fill(Color32::from_rgba_premultiplied(20, 12, 8, 210))
        .stroke(Stroke::new(1.2_f32, if lit { BRASS_LIGHT } else { BRASS_MID }))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(9.0), egui::Sense::hover());
                let fill = if lit { color } else { Color32::from_rgb(56, 44, 34) };
                ui.painter().circle_filled(rect.center(), 4.5, fill);
                if lit {
                    ui.painter().circle_stroke(rect.center(), 6.0, Stroke::new(1.0_f32, color));
                }
                ui.label(RichText::new(label).size(11.0).strong().color(if lit { Color32::WHITE } else { PARCHMENT }));
            });
        });
}

fn draw_journal_modal(
    ctx: &egui::Context,
    state: &mut GameState,
    tab: JournalTab,
    player_pos: glam::Vec3,
    player_yaw: f32,
    actions: &mut UiActions,
) {
    let screen = ctx.screen_rect();
    let (sw, sh) = (screen.width(), screen.height());
    let modal_w = (sw - 36.0).clamp(240.0, 740.0);
    let modal_h = (sh - 76.0).clamp(200.0, 500.0);
    let compact = modal_w < 600.0;

    egui::Window::new("Artificer's Field Journal")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(modal_w, modal_h))
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.selectable_label(tab == JournalTab::Map, "Map").clicked() {
                    state.modal = ActiveModal::Journal { tab: JournalTab::Map };
                }
                for i in 0..5 {
                    let lbl = if compact {
                        if state.collected_pages[i] {
                            JOURNAL_PAGES[i].numeral.to_string()
                        } else {
                            format!("{}·", JOURNAL_PAGES[i].numeral)
                        }
                    } else if state.collected_pages[i] {
                        format!("Page {}", JOURNAL_PAGES[i].numeral)
                    } else {
                        format!("Page {} (locked)", JOURNAL_PAGES[i].numeral)
                    };
                    if ui.selectable_label(tab == JournalTab::Page(i), lbl).clicked() {
                        state.modal = ActiveModal::Journal { tab: JournalTab::Page(i) };
                    }
                }
                if state.collected_pages[5]
                    && ui.selectable_label(tab == JournalTab::Page(5), RichText::new("★ VI").color(AMBER)).clicked()
                {
                    state.modal = ActiveModal::Journal { tab: JournalTab::Page(5) };
                }
                if state.collected_pages[6]
                    && ui.selectable_label(tab == JournalTab::Page(6), RichText::new("★ VII").color(SAPPHIRE)).clicked()
                {
                    state.modal = ActiveModal::Journal { tab: JournalTab::Page(6) };
                }
                if state.collected_pages[7]
                    && ui.selectable_label(tab == JournalTab::Page(7), RichText::new("★ VIII").color(EMERALD)).clicked()
                {
                    state.modal = ActiveModal::Journal { tab: JournalTab::Page(7) };
                }
                let gal_lbl = if state.gallery.is_empty() {
                    "Gallery".to_string()
                } else {
                    format!("Gallery ({})", state.gallery.len())
                };
                if ui.selectable_label(tab == JournalTab::Gallery, gal_lbl).clicked() {
                    state.modal = ActiveModal::Journal { tab: JournalTab::Gallery };
                }
                let close_btn = egui::Button::new(if compact { "Close" } else { "Close [Esc]" })
                    .min_size(Vec2::new(72.0, 32.0));
                if ui.add(close_btn).clicked() {
                    state.modal = ActiveModal::None;
                    actions.modal_closed_by_click = true;
                }
            });
            ui.separator();

            match tab {
                JournalTab::Map => {
                    let draw_survey = |ui: &mut egui::Ui| {
                        ui.label(RichText::new("ISLE SURVEY").size(16.0).strong().color(BRASS_LIGHT));
                        ui.add_space(6.0);
                        legend_row(ui, AMBER, "West: Boiler Foundry");
                        legend_row(ui, EMERALD, "East: Resonance Conservatory");
                        legend_row(ui, SAPPHIRE, "NW: Celestial Observatory");
                        legend_row(ui, PARCHMENT, "NE: Artificer's Lookout");
                        legend_row(ui, BRASS_LIGHT, "North: Chrono-Vault Sanctum");
                        ui.add_space(12.0);
                        ui.label(format!("Conduits Restored: {} / 4", state.conduits_lit_count()));
                        ui.label(format!("Drawbridge: {}", if state.bridge_lowered { "Lowered & Passable" } else { "Raised" }));
                        if state.bridge_lowered {
                            ui.label(format!("Vault Seals: {}", if state.vault_unlocked { "Unsealed" } else { "Sealed" }));
                        }
                        ui.label(format!("Journal Leaves: {} / 5", state.pages_found_count()));
                        ui.label(RichText::new(format!("Clockwork Relics: {} / 5", state.relics_found_count())).color(if state.relics_found_count() == 5 { AMBER } else { PARCHMENT }));
                        ui.label(format!("Wax Cylinders: {} / 4", state.cylinders_found_count()));
                        ui.label(format!("Weather: {}", state.weather.name()));
                        ui.label(format!("Lighthouse Lens: {}", LIGHTHOUSE_TINTS[state.lighthouse_tint.min(3)].0));
                        if state.yule_solved {
                            ui.add_space(6.0);
                            ui.label(RichText::new("★ Solstice Keepsake Discovered").size(12.5).color(AMBER).strong());
                            ui.label(RichText::new(format!("★ Light Show: {}", YULE_PATTERNS[state.yule_pattern.min(4)].0)).size(12.0).color(BRASS_LIGHT));
                        }
                        ui.add_space(8.0);
                        ui.label(RichText::new(format!("Almanac Seed: #{}", state.seed_code())).size(12.0).color(BRASS_MID));
                        ui.add_space(8.0);
                        if ui.button(RichText::new("New Expedition (Fresh Seed)").size(11.5).color(BRASS_LIGHT)).clicked() {
                            actions.restart_clicked = true;
                        }
                    };
                    if compact {
                        egui::ScrollArea::vertical().max_height((modal_h - 76.0).max(160.0)).show(ui, |ui| {
                            let map_sz = (modal_w - 36.0).clamp(180.0, 250.0);
                            ui.vertical_centered(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(map_sz), egui::Sense::hover());
                                draw_island_map_painter(ui.painter(), rect, state, player_pos, player_yaw);
                            });
                            ui.add_space(10.0);
                            ui.vertical(draw_survey);
                        });
                    } else {
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(360.0, 360.0), egui::Sense::hover());
                            draw_island_map_painter(ui.painter(), rect, state, player_pos, player_yaw);
                            ui.add_space(16.0);
                            ui.vertical(draw_survey);
                        });
                    }
                }
                JournalTab::Page(i) => {
                    let page = &JOURNAL_PAGES[i];
                    let body_h = (modal_h - 108.0).max(140.0);
                    Frame::new()
                        .fill(PARCHMENT)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(if compact { 14 } else { 22 }))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new((modal_w - 48.0).max(180.0), body_h));
                            if !state.collected_pages[i] {
                                ui.vertical_centered(|ui| {
                                    ui.add_space((body_h * 0.30).max(16.0));
                                    ui.label(RichText::new(format!("Page {} — Undiscovered", page.numeral)).size(if compact { 17.0 } else { 20.0 }).color(INK).strong());
                                    ui.add_space(10.0);
                                    ui.label(RichText::new("This leaf remains lost somewhere upon the isle.").italics().color(Color32::from_rgb(92, 66, 35)));
                                });
                            } else {
                                egui::ScrollArea::vertical().max_height(body_h - 12.0).show(ui, |ui| {
                                    ui.label(RichText::new(format!("Page {}: {}", page.numeral, page.title)).size(if compact { 18.0 } else { 22.0 }).color(INK).strong());
                                    ui.label(RichText::new(page.location).italics().size(13.0).color(Color32::from_rgb(104, 74, 40)));
                                    ui.add_space(12.0);
                                    for p in state.journal_page_prose(i) {
                                        ui.label(RichText::new(p).size(if compact { 13.5 } else { 14.5 }).color(INK));
                                        ui.add_space(10.0);
                                    }
                                });
                            }
                        });
                }
                JournalTab::Gallery => {
                    let body_h = (modal_h - 108.0).max(160.0);
                    egui::ScrollArea::vertical().max_height(body_h).show(ui, |ui| {
                        ui.label(
                            RichText::new("BRASS DAGUERREOTYPE GALLERY")
                                .size(15.5)
                                .strong()
                                .color(BRASS_LIGHT),
                        );
                        ui.label(
                            RichText::new("Press P for Scenic Photo Mode, then Space (or A) to expose a commemorative brass plate.")
                                .size(12.0)
                                .italics()
                                .color(PARCHMENT),
                        );
                        ui.add_space(10.0);
                        if state.gallery.is_empty() {
                            Frame::new()
                                .fill(Color32::from_rgba_premultiplied(36, 24, 16, 185))
                                .stroke(Stroke::new(1.2_f32, BRASS_MID))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::same(18))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("No plates exposed yet. Wander the isle, step into Photo Mode [P], and capture a twilight vista.")
                                            .italics()
                                            .color(Color32::from_rgb(206, 190, 158)),
                                    );
                                });
                        } else {
                            let card_w = if compact { (modal_w - 48.0).max(180.0) } else { 210.0 };
                            ui.horizontal_wrapped(|ui| {
                                for plate in state.gallery.iter().rev() {
                                    draw_daguerreotype_card(ui, plate, card_w);
                                }
                            });
                        }
                    });
                }
            }
        });
}

fn draw_daguerreotype_card(ui: &mut egui::Ui, plate: &Daguerreotype, card_w: f32) {
    Frame::new()
        .fill(Color32::from_rgb(228, 210, 172))
        .stroke(Stroke::new(2.0_f32, BRASS_MID))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(card_w);
            let vig_h = 84.0_f32;
            let (rect, _) = ui.allocate_exact_size(Vec2::new(card_w - 4.0, vig_h), egui::Sense::hover());
            let p = ui.painter();

            // Sepia/twilight vignette palette driven by weather
            let (sky_top, sky_bot, aur_col) = match plate.weather {
                "Winter Blizzard" => (
                    Color32::from_rgb(44, 56, 72),
                    Color32::from_rgb(138, 152, 168),
                    Color32::from_rgba_unmultiplied(210, 232, 248, 85),
                ),
                "Aurora Surge" => (
                    Color32::from_rgb(14, 30, 48),
                    Color32::from_rgb(38, 84, 96),
                    Color32::from_rgba_unmultiplied(78, 242, 186, 130),
                ),
                "Golden Sunrise Mist" => (
                    Color32::from_rgb(66, 54, 62),
                    Color32::from_rgb(220, 168, 108),
                    Color32::from_rgba_unmultiplied(255, 224, 150, 95),
                ),
                _ => (
                    Color32::from_rgb(24, 28, 44),
                    Color32::from_rgb(112, 88, 68),
                    Color32::from_rgba_unmultiplied(92, 216, 172, 95),
                ),
            };
            p.rect_filled(rect, 2.0, sky_top);
            let bot_rect = Rect::from_min_max(
                Pos2::new(rect.left(), rect.center().y),
                rect.right_bottom(),
            );
            p.rect_filled(bot_rect, 2.0, sky_bot);

            // Aurora ribbon arc
            let shift = ((plate.seed % 17) as f32 - 8.0) * 2.0;
            let mut rib = Vec::with_capacity(9);
            for i in 0..9 {
                let u = i as f32 / 8.0;
                let x = rect.left() + u * rect.width();
                let y = rect.top() + 18.0 + (u * 4.5 + shift * 0.1).sin() * 8.0;
                rib.push(Pos2::new(x, y));
            }
            for w in rib.windows(2) {
                p.line_segment([w[0], w[1]], Stroke::new(5.5_f32, aur_col));
            }

            // Mountain silhouettes + Clockwork spire silhouette
            let h1 = 22.0 + (plate.seed % 15) as f32;
            let h2 = 16.0 + ((plate.seed >> 5) % 18) as f32;
            let mtn = vec![
                rect.left_bottom(),
                Pos2::new(rect.left(), rect.bottom() - h1 * 0.7),
                Pos2::new(rect.left() + rect.width() * 0.28, rect.bottom() - h1 - 14.0),
                Pos2::new(rect.left() + rect.width() * 0.56, rect.bottom() - h2 * 0.9),
                Pos2::new(rect.left() + rect.width() * 0.78, rect.bottom() - h2 - 10.0),
                Pos2::new(rect.right(), rect.bottom() - 18.0),
                rect.right_bottom(),
            ];
            p.add(egui::Shape::convex_polygon(mtn, Color32::from_rgb(36, 26, 20), Stroke::NONE));

            let sp_x = rect.left() + rect.width() * (0.42 + ((plate.seed % 10) as f32 - 5.0) * 0.03);
            p.rect_filled(
                Rect::from_min_max(Pos2::new(sp_x - 3.5, rect.bottom() - 48.0), Pos2::new(sp_x + 3.5, rect.bottom())),
                0.0,
                Color32::from_rgb(26, 18, 12),
            );
            p.circle_stroke(Pos2::new(sp_x, rect.bottom() - 52.0), 6.0, Stroke::new(1.3_f32, BRASS_LIGHT));

            // Light snow speckles
            for s in 0..10u32 {
                let hx = plate.seed.wrapping_mul(2654435761).wrapping_add(s * 97);
                let sx = rect.left() + ((hx % 97) as f32 / 97.0) * rect.width();
                let sy = rect.top() + (((hx >> 8) % 83) as f32 / 83.0) * rect.height();
                p.circle_filled(Pos2::new(sx, sy), 1.1, Color32::from_rgba_unmultiplied(255, 250, 238, 190));
            }
            p.rect_stroke(rect, 2.0, Stroke::new(1.2_f32, INK), egui::StrokeKind::Inside);

            ui.add_space(4.0);
            ui.label(RichText::new(&plate.title).size(11.5).strong().color(INK));
            ui.label(
                RichText::new(format!("{} · {} · {}", plate.weather, plate.heading_label, plate.time_str))
                    .size(10.0)
                    .color(Color32::from_rgb(92, 66, 35)),
            );
            ui.label(
                RichText::new(format!("Conduits: {}/4", plate.conduits))
                    .size(9.5)
                    .italics()
                    .color(Color32::from_rgb(104, 74, 40)),
            );
        });
}

fn draw_island_map_painter(
    painter: &egui::Painter,
    rect: Rect,
    state: &GameState,
    player_pos: glam::Vec3,
    player_yaw: f32,
) {
    painter.rect_filled(rect, 6.0, Color32::from_rgb(20, 36, 52));
    painter.rect_stroke(rect, 6.0, Stroke::new(2.0_f32, BRASS_MID), egui::StrokeKind::Inside);

    let to_pt = |x: f32, z: f32| -> Pos2 {
        let nx = (x + 48.0) / 96.0;
        let nz = (z + 56.0) / 100.0;
        Pos2::new(rect.left() + nx * rect.width(), rect.top() + nz * rect.height())
    };

    let stone = Color32::from_rgb(122, 114, 98);
    painter.line_segment([to_pt(-32.0, 4.0), to_pt(32.0, 4.0)], Stroke::new(14.0_f32, stone));
    painter.line_segment([to_pt(0.0, 36.0), to_pt(0.0, 0.0)], Stroke::new(14.0_f32, stone));
    painter.line_segment([to_pt(0.0, 0.0), to_pt(-22.0, -22.0)], Stroke::new(12.0_f32, stone));
    painter.line_segment([to_pt(0.0, 0.0), to_pt(20.0, -20.0)], Stroke::new(11.0_f32, stone));
    painter.line_segment([to_pt(2.5, 27.5), to_pt(14.2, 27.5)], Stroke::new(8.0_f32, stone));
    painter.line_segment([to_pt(15.4, 29.8), to_pt(20.8, 35.8)], Stroke::new(5.0_f32, Color32::from_rgb(84, 118, 118)));
    painter.line_segment(
        [to_pt(0.0, -13.0), to_pt(0.0, -34.0)],
        Stroke::new(10.0_f32, if state.bridge_lowered { BRASS_MID } else { Color32::from_rgba_unmultiplied(80, 90, 100, 90) }),
    );

    painter.line_segment([to_pt(-32.0, 4.0), to_pt(0.0, 0.0)], Stroke::new(if state.foundry_solved { 4.0_f32 } else { 2.0_f32 }, if state.foundry_solved { AMBER } else { Color32::from_rgb(88, 60, 38) }));
    painter.line_segment([to_pt(32.0, 4.0), to_pt(0.0, 0.0)], Stroke::new(if state.conservatory_solved { 4.0_f32 } else { 2.0_f32 }, if state.conservatory_solved { EMERALD } else { Color32::from_rgb(42, 82, 68) }));
    painter.line_segment([to_pt(-22.0, -22.0), to_pt(0.0, 0.0)], Stroke::new(if state.observatory_solved { 4.0_f32 } else { 2.0_f32 }, if state.observatory_solved { SAPPHIRE } else { Color32::from_rgb(46, 68, 98) }));

    let grass = Color32::from_rgb(86, 98, 66);
    for (cx, cz, r, dot_col, lit, lbl) in [
        (0.0, 0.0, 34.0, BRASS_LIGHT, true, "Plaza"),
        (-32.0, 4.0, 26.0, AMBER, state.foundry_solved, "Foundry"),
        (32.0, 4.0, 26.0, EMERALD, state.conservatory_solved, "Organ"),
        (-22.0, -22.0, 24.0, SAPPHIRE, state.observatory_solved, "Observatory"),
        (20.0, -20.0, 20.0, PARCHMENT, false, "Lookout"),
        (14.2, 27.5, 16.0, AMBER, true, "Lighthouse"),
        (20.8, 35.8, 12.0, EMERALD, true, "Grotto"),
        (0.0, -42.0, 25.0, BRASS_LIGHT, state.bridge_lowered, "Sanctum"),
    ] {
        let p = to_pt(cx, cz);
        painter.circle_filled(p, r, grass);
        painter.circle_stroke(p, r, Stroke::new(1.5_f32, BRASS_MID));
        painter.circle_filled(p, 6.5, if lit { dot_col } else { Color32::from_rgb(56, 44, 34) });
        painter.text(p + Vec2::new(0.0, r * 0.52), Align2::CENTER_CENTER, lbl, egui::FontId::proportional(10.5), PARCHMENT);
    }

    // Recovered Clockwork Relics marked as golden stars
    for (ri, &(_, _, [rx, rz])) in RELIC_META.iter().enumerate() {
        if state.collected_relics[ri] {
            let rp = to_pt(rx, rz);
            painter.circle_filled(rp, 4.5, AMBER);
            painter.circle_stroke(rp, 5.5, Stroke::new(1.0_f32, Color32::WHITE));
        }
    }

    // Live player marker
    let pp = to_pt(player_pos.x, player_pos.z);
    let dir = Vec2::new(-player_yaw.sin(), -player_yaw.cos());
    let perp = Vec2::new(-dir.y, dir.x);
    let tip = pp + dir * 10.0;
    let bl = pp - dir * 6.0 + perp * 5.0;
    let br = pp - dir * 6.0 - perp * 5.0;
    painter.add(egui::Shape::convex_polygon(vec![tip, bl, br], Color32::from_rgb(255, 75, 85), Stroke::new(1.0_f32, Color32::WHITE)));

    // Compass rose arrow (no missing Unicode glyph)
    let nc = rect.right_top() + Vec2::new(-18.0, 22.0);
    painter.add(egui::Shape::convex_polygon(
        vec![nc + Vec2::new(0.0, -10.0), nc + Vec2::new(-5.0, -1.0), nc + Vec2::new(5.0, -1.0)],
        BRASS_LIGHT,
        Stroke::NONE,
    ));
    painter.text(nc + Vec2::new(0.0, 8.0), Align2::CENTER_CENTER, "N", egui::FontId::proportional(11.0), BRASS_LIGHT);
}

fn draw_spyglass_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    let screen = ctx.screen_rect();
    let modal_w = (screen.width() - 36.0).clamp(240.0, 430.0);
    let modal_h = (screen.height() - 76.0).clamp(220.0, 460.0);
    let lens_sz = (modal_w - 48.0).min(modal_h - 135.0).clamp(140.0, 320.0);
    let scale = lens_sz / 320.0;

    egui::Window::new("Brass Celestial Spyglass")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(modal_w, modal_h))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(lens_sz, lens_sz), egui::Sense::hover());
                let painter = ui.painter();
                let c = rect.center();
                let bezel_r = 148.0 * scale;

                // Deep twilight starfield lens & engraved brass bezel
                painter.circle_filled(c, bezel_r, Color32::from_rgb(10, 18, 36));
                for &(dx, dy, sr, alpha) in &[
                    (-78.0_f32, -62.0_f32, 1.8_f32, 210u8),
                    (64.0, -88.0, 1.4, 180),
                    (-104.0, 18.0, 1.2, 155),
                    (86.0, 52.0, 1.7, 200),
                    (-22.0, -110.0, 1.1, 145),
                    (32.0, 96.0, 1.5, 190),
                    (-54.0, 74.0, 1.3, 170),
                    (110.0, -24.0, 1.2, 160),
                    (-12.0, 26.0, 1.0, 130),
                    (46.0, -28.0, 1.6, 195),
                    (-68.0, -16.0, 1.1, 140),
                    (14.0, -48.0, 1.2, 150),
                ] {
                    painter.circle_filled(c + Vec2::new(dx, dy) * scale, (sr * scale).max(1.0), Color32::from_rgba_unmultiplied(236, 242, 255, alpha));
                }

                // Crosshair reticles & 3 concentric engraved astrolabe rings
                let reticle_col = Color32::from_rgba_unmultiplied(240, 207, 133, 62);
                painter.line_segment([c + Vec2::new(-bezel_r + 10.0 * scale, 0.0), c + Vec2::new(bezel_r - 10.0 * scale, 0.0)], Stroke::new(0.8_f32, reticle_col));
                painter.line_segment([c + Vec2::new(0.0, -bezel_r + 10.0 * scale), c + Vec2::new(0.0, bezel_r - 10.0 * scale)], Stroke::new(0.8_f32, reticle_col));
                let ring_col = Color32::from_rgba_unmultiplied(212, 172, 92, 128);
                painter.circle_stroke(c, 112.0 * scale, Stroke::new(1.1_f32, ring_col));
                painter.circle_stroke(c, 78.0 * scale, Stroke::new(1.1_f32, ring_col));
                painter.circle_stroke(c, 46.0 * scale, Stroke::new(1.1_f32, ring_col));

                // Plot the three wandering bodies dynamically at this run's Conjunction bearings
                let draw_orb = |pos: Pos2, col: Color32| {
                    painter.circle_filled(pos, 14.0 * scale, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 65));
                    painter.circle_filled(pos, 8.0 * scale, col);
                    painter.circle_filled(pos + Vec2::new(-2.0, -2.0) * scale, 2.8 * scale, Color32::from_rgba_unmultiplied(255, 252, 244, 220));
                };
                let ring_radii = [112.0_f32 * scale, 78.0 * scale, 46.0 * scale];
                let ring_cols = [Color32::from_rgb(255, 112, 92), SAPPHIRE, EMERALD];
                for i in 0..3 {
                    let ang = (state.astrolabe_targets[i] as f32) * std::f32::consts::FRAC_PI_4;
                    draw_orb(c + Vec2::new(ang.sin() * ring_radii[i], -ang.cos() * ring_radii[i]), ring_cols[i]);
                }

                // Engraved compass cardinal marks inside the brass rim
                let cfont = egui::FontId::proportional((13.0 * scale).max(10.0));
                painter.text(c + Vec2::new(0.0, -bezel_r + 16.0 * scale), Align2::CENTER_CENTER, "N", cfont.clone(), BRASS_LIGHT);
                painter.text(c + Vec2::new(bezel_r - 16.0 * scale, 0.0), Align2::CENTER_CENTER, "E", cfont.clone(), BRASS_LIGHT);
                painter.text(c + Vec2::new(0.0, bezel_r - 16.0 * scale), Align2::CENTER_CENTER, "S", cfont.clone(), BRASS_LIGHT);
                painter.text(c + Vec2::new(-bezel_r + 16.0 * scale, 0.0), Align2::CENTER_CENTER, "W", cfont, BRASS_LIGHT);

                painter.circle_stroke(c, bezel_r, Stroke::new((11.0 * scale).max(5.0), BRASS_MID));
                painter.circle_stroke(c, bezel_r - 6.0 * scale, Stroke::new(1.5_f32, BRASS_LIGHT));

                ui.add_space(6.0);
                ui.label(RichText::new("Three wanderers held fixed against the dusk.").italics().size(12.5).color(BRASS_LIGHT));
                ui.add_space(8.0);
                if ui.add(egui::Button::new("Step Back from Spyglass").min_size(Vec2::new(72.0, 32.0))).clicked() {
                    state.modal = ActiveModal::None;
                    actions.modal_closed_by_click = true;
                }
            });
        });
}

fn draw_telegraph_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    let screen = ctx.screen_rect();
    let modal_w = (screen.width() - 36.0).clamp(240.0, 460.0);
    let modal_h = (screen.height() - 76.0).clamp(210.0, 380.0);
    let canvas_w = (modal_w - 32.0).min(360.0);
    let canvas_h = (modal_h - 165.0).clamp(110.0, 200.0);
    let scale = (canvas_h / 200.0).min(canvas_w / 360.0);

    egui::Window::new("Harbor Semaphore Telegraph")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(modal_w, modal_h))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(canvas_w, canvas_h), egui::Sense::hover());
                let painter = ui.painter();
                let c = rect.center();
                painter.rect_filled(rect, 8.0, Color32::from_rgb(16, 24, 38));
                painter.rect_stroke(rect, 8.0, Stroke::new(2.0_f32, BRASS_MID), egui::StrokeKind::Inside);

                // Brass semaphore mast with hour & quarter signal arms
                let mast_top = Pos2::new(c.x, c.y - 68.0 * scale);
                let mast_bot = Pos2::new(c.x, c.y + 84.0 * scale);
                painter.line_segment([mast_top, mast_bot], Stroke::new(8.0 * scale, Color32::from_rgb(76, 62, 48)));
                let h_ang = (state.chrono_target_hour as f32 / 12.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let q_ang = (state.chrono_target_quarter as f32 / 4.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let piv = Pos2::new(mast_top.x, mast_top.y + 28.0 * scale);
                let h_end = Pos2::new(piv.x + h_ang.cos() * 64.0 * scale, piv.y + h_ang.sin() * 64.0 * scale);
                let q_end = Pos2::new(piv.x + q_ang.cos() * 48.0 * scale, piv.y + q_ang.sin() * 48.0 * scale);
                painter.line_segment([piv, h_end], Stroke::new(6.0 * scale, Color32::from_rgb(206, 56, 48)));
                painter.line_segment([piv, q_end], Stroke::new(5.0 * scale, VIOLET));
                painter.circle_filled(piv, 8.0 * scale, BRASS_LIGHT);
                painter.circle_filled(h_end, 6.0 * scale, BRASS_LIGHT);
                painter.circle_filled(q_end, 5.5 * scale, Color32::from_rgb(230, 198, 255));

                ui.add_space(10.0);
                let q_str = CHRONO_QUARTERS[state.chrono_target_quarter.min(3)];
                Frame::new()
                    .fill(PARCHMENT)
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("HARBOR SIGNAL TAPE — WATCH {}:{}", state.chrono_target_hour, q_str))
                                .color(INK)
                                .strong()
                                .size((15.0 * (modal_w / 460.0).clamp(0.75, 1.0)).max(11.5)),
                        );
                    });
                ui.add_space(8.0);
                ui.label(RichText::new("The brass arms click steadily in the salt wind.").italics().size(12.0).color(BRASS_LIGHT));
                ui.add_space(10.0);
                if ui.add(egui::Button::new("Step Back from Telegraph").min_size(Vec2::new(72.0, 32.0))).clicked() {
                    state.modal = ActiveModal::None;
                    actions.modal_closed_by_click = true;
                }
            });
        });
}

fn draw_help_modal(ctx: &egui::Context, state: &mut GameState, touch_mode: bool, actions: &mut UiActions) {
    let screen = ctx.screen_rect();
    let modal_w = (screen.width() - 36.0).clamp(240.0, 600.0);
    let modal_h = (screen.height() - 76.0).clamp(180.0, 380.0);

    egui::Window::new("Expedition Guide")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(modal_w, modal_h))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height((modal_h - 60.0).max(140.0)).show(ui, |ui| {
                ui.label(RichText::new("NAVIGATION & INTERACTION").strong().color(BRASS_LIGHT));
                if touch_mode {
                    ui.label("Left Thumbstick Move · Drag to Look · Tap Objects to Interact");
                    ui.label("Tap ☀ Lantern · J Journal & Live Map · ? Help · ♪ Audio");
                } else {
                    ui.label("WASD / Up-Down Move · Shift Brisk Walk · Mouse Look (Click to Lock, Esc to Free)");
                    ui.label("Click / E Interact · G Toss Snowball · 1–5 Free-Play Pipe Organ (Conservatory)");
                    ui.label("F Storm Lantern · Z / Right-Click Zoom · P Photo Mode (Space to Snap) · O Settings");
                    ui.label("J Journal & Gallery · M Mute · H Help · Esc Close / Disembark");
                }
                ui.add_space(10.0);
                let gp_status = if state.gamepad_connected { "CONNECTED" } else { "READY" };
                ui.label(RichText::new(format!("GAMEPAD / CONTROLLER ({gp_status})")).strong().color(BRASS_LIGHT));
                ui.label("Left Stick Move · Right Stick Look · RT/LB/L3 Run · LT Optical Zoom");
                ui.label("A Interact (or Snap Photo) · B Back / Disembark · X Lantern · RB Snowball · Y / Start Journal");
                ui.label("LB/RB/D-Pad Tabs · D-Up Photo · D-Down Mute");
                ui.add_space(12.0);
                ui.label(RichText::new("FIELD NOTES").strong().color(BRASS_LIGHT));
                ui.label("Aetherium keeps no simple switches. Listen closely to its chimes, watch its lights, and examine every instrument and scattered leaf you uncover.");
                ui.add_space(12.0);
                ui.label(RichText::new(format!("Active GPU Backend: {}", gpu_label(state))).size(11.5).color(BRASS_MID));
                ui.add_space(14.0);
                if ui.add(egui::Button::new("Close").min_size(Vec2::new(72.0, 32.0))).clicked() {
                    state.modal = ActiveModal::None;
                    actions.modal_closed_by_click = true;
                }
            });
        });
}

fn draw_settings_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    let screen = ctx.screen_rect();
    let modal_w = (screen.width() - 36.0).clamp(240.0, 460.0);
    let modal_h = (screen.height() - 76.0).clamp(220.0, 340.0);

    egui::Window::new("Instrument Settings")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(modal_w, modal_h))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height((modal_h - 60.0).max(160.0)).show(ui, |ui| {
                ui.label(RichText::new("CAMERA & LOOK").strong().color(BRASS_LIGHT));
                ui.add_space(4.0);
                if ui
                    .add(egui::Slider::new(&mut state.settings.look_sens, 0.35..=2.5).text("Look Sensitivity"))
                    .changed()
                {
                    actions.settings_changed = true;
                }
                if ui
                    .checkbox(&mut state.settings.invert_y, "Invert Y-Axis Look")
                    .changed()
                {
                    actions.settings_changed = true;
                }
                ui.add_space(12.0);
                ui.label(RichText::new("ACOUSTIC LEVELS").strong().color(BRASS_LIGHT));
                ui.add_space(4.0);
                if ui
                    .add(egui::Slider::new(&mut state.settings.master_vol, 0.0..=1.0).text("Master Volume"))
                    .changed()
                {
                    actions.settings_changed = true;
                }
                if ui
                    .add(egui::Slider::new(&mut state.settings.music_vol, 0.0..=1.0).text("Music & Carols"))
                    .changed()
                {
                    actions.settings_changed = true;
                }
                if ui
                    .add(egui::Slider::new(&mut state.settings.ambient_vol, 0.0..=1.0).text("Ambient Wind & Clockwork"))
                    .changed()
                {
                    actions.settings_changed = true;
                }
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui.button("Reset Defaults").clicked() {
                        state.settings = crate::state::UserSettings::default();
                        actions.settings_changed = true;
                    }
                    ui.add_space(12.0);
                    if ui.add(egui::Button::new("Close [Esc]").min_size(Vec2::new(72.0, 32.0))).clicked() {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    }
                });
            });
        });
}

fn draw_victory_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    let screen = ctx.screen_rect();
    let modal_w = (screen.width() - 36.0).clamp(240.0, 520.0);
    let modal_h = (screen.height() - 44.0).clamp(200.0, 360.0);

    egui::Window::new("Aetherium Awakened")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .fixed_size(Vec2::new(modal_w, modal_h))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height((modal_h - 24.0).max(160.0)).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(10.0);
                    paint_diamond_star(ui, 32.0, AMBER);
                    ui.add_space(6.0);
                    ui.label(RichText::new("AETHERIUM AWAKENED").size(if modal_w < 380.0 { 22.0 } else { 28.0 }).strong().color(BRASS_LIGHT));
                    ui.add_space(10.0);
                    ui.label("Golden dawn breaks across copper spires and restless seas as the Linking Engine roars to life.");
                    ui.add_space(8.0);
                    ui.label(RichText::new("\"Welcome at last, latecomer. A new Age awaits.\" — Aldous Vance").italics().color(BRASS_LIGHT));
                    ui.add_space(14.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("TIME: {}", state.format_time())).strong().color(BRASS_LIGHT));
                        ui.add_space(12.0);
                        ui.label(RichText::new("CONDUITS: 4 / 4").strong().color(EMERALD));
                        ui.add_space(12.0);
                        ui.label(RichText::new(format!("PAGES: {} / 5", state.pages_found_count())).strong().color(AMBER));
                        ui.add_space(12.0);
                        ui.label(RichText::new(format!("RELICS: {} / 5", state.relics_found_count())).strong().color(BRASS_LIGHT));
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("ALMANAC #{}", state.seed_code())).size(12.0).color(BRASS_MID));
                    if state.relics_found_count() == 5 {
                        ui.add_space(4.0);
                        ui.label(RichText::new("★ Master Artificer — All Relics Recovered").size(12.5).color(AMBER).strong());
                    }
                    if state.yule_solved {
                        ui.add_space(4.0);
                        ui.label(RichText::new("★ Solstice Keepsake Discovered").size(12.5).color(AMBER).strong());
                    }
                    ui.add_space(18.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Continue Exploring").clicked() {
                            state.modal = ActiveModal::None;
                            actions.modal_closed_by_click = true;
                        }
                        ui.add_space(12.0);
                        let replay = egui::Button::new(RichText::new("Play Again").strong().color(INK)).fill(BRASS_LIGHT);
                        if ui.add(replay).clicked() {
                            actions.restart_clicked = true;
                        }
                    });
                });
            });
        });
}
