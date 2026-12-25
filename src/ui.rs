use egui::{Align2, Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Stroke, Vec2};

use crate::scene::Interactable;
use crate::state::{ActiveModal, GameState, JournalTab, CHRONO_QUARTERS, COMPASS_POETIC, JOURNAL_PAGES};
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
    pub start_clicked: bool,
    pub restart_clicked: bool,
    pub toggle_mute: bool,
    pub modal_closed_by_click: bool,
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

    draw_hud(ctx, state, player_pos, hovered, mouse_locked, &mut actions);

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
        ActiveModal::Help => draw_help_modal(ctx, state, &mut actions),
        ActiveModal::Victory => draw_victory_modal(ctx, state, &mut actions),
    }

    actions
}

fn draw_title_overlay(ctx: &egui::Context, state: &GameState, actions: &mut UiActions) {
    egui::Area::new("title_overlay".into())
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_premultiplied(20, 12, 8, 228))
                .stroke(Stroke::new(2.0_f32, BRASS_MID))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(44, 34))
                .show(ui, |ui| {
                    ui.set_max_width(540.0);
                    ui.vertical_centered(|ui| {
                        paint_diamond_star(ui, 30.0, AMBER);
                        ui.add_space(4.0);
                        ui.label(RichText::new("A MECHANICAL EXPLORATION").size(12.0).color(BRASS_MID).strong());
                        ui.add_space(6.0);
                        ui.label(RichText::new("AETHERIUM").size(46.0).color(BRASS_LIGHT).strong());
                        ui.label(RichText::new("The Clockwork Isle").size(18.0).italics().color(PARCHMENT));
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new("Three years since Master Artificer Aldous Vance vanished into the twilight, leaving the Clockwork Isle frozen at dusk. Wake the four sleeping conduits — Steam, Harmonic, Celestial, and Chrono — lower the North Chasm bridge, unseal the Chrono-Vault, and follow his trail into the Aetherium Linking Engine.")
                                .size(14.0)
                                .color(Color32::from_rgb(220, 204, 170)),
                        );
                        ui.add_space(22.0);
                        let btn = egui::Button::new(RichText::new("BEGIN EXPEDITION").size(16.0).strong().color(INK))
                            .fill(BRASS_LIGHT)
                            .stroke(Stroke::new(2.0_f32, AMBER))
                            .min_size(Vec2::new(230.0, 44.0))
                            .corner_radius(CornerRadius::same(4));
                        if ui.add(btn).clicked() {
                            actions.start_clicked = true;
                        }
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new(format!("Rust · wgpu · WGSL  |  Backend: {}", gpu_label(state)))
                                .size(11.0)
                                .color(BRASS_MID),
                        );
                    });
                });
        });
}

fn draw_hud(
    ctx: &egui::Context,
    state: &mut GameState,
    player_pos: glam::Vec3,
    hovered: Option<&Interactable>,
    mouse_locked: bool,
    actions: &mut UiActions,
) {
    // Top-left: Location banner & Conduit Gems
    egui::Area::new("hud_tl".into())
        .anchor(Align2::LEFT_TOP, Vec2::new(18.0, 16.0))
        .show(ctx, |ui| {
            Frame::new()
                .fill(Color32::from_rgba_premultiplied(24, 15, 9, 215))
                .stroke(Stroke::new(1.5_f32, BRASS_MID))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::symmetric(14, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        paint_diamond_star(ui, 13.0, AMBER);
                        ui.label(RichText::new(get_region_name(player_pos.x, player_pos.z).to_uppercase()).size(14.0).strong().color(BRASS_LIGHT));
                    });
                });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                conduit_pill(ui, "STEAM", AMBER, state.foundry_solved);
                conduit_pill(ui, "HARMONIC", EMERALD, state.conservatory_solved);
                conduit_pill(ui, "CELESTIAL", SAPPHIRE, state.observatory_solved);
                conduit_pill(ui, "CHRONO", VIOLET, state.chrono_solved);
            });
        });

    // Top-right: Buttons
    egui::Area::new("hud_tr".into())
        .anchor(Align2::RIGHT_TOP, Vec2::new(-18.0, 16.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let pages = state.pages_found_count();
                let jlabel = if pages > 0 { format!("Journal [J] ({pages}/5)") } else { "Journal [J]".to_string() };
                if hud_button(ui, &jlabel) {
                    if matches!(state.modal, ActiveModal::Journal { .. }) {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    } else {
                        state.modal = ActiveModal::Journal { tab: JournalTab::Map };
                    }
                }
                if hud_button(ui, "Help [H]") {
                    if matches!(state.modal, ActiveModal::Help) {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    } else {
                        state.modal = ActiveModal::Help;
                    }
                }
                let mlabel = if state.muted { "Muted [M]" } else { "Audio [M]" };
                if hud_button(ui, mlabel) {
                    actions.toggle_mute = true;
                }
            });
        });

    // Center brass reticle & unlocked-cursor cue
    if matches!(state.modal, ActiveModal::None) {
        let center = ctx.screen_rect().center();
        let active = hovered.is_some();
        let col = if active {
            Color32::from_rgb(255, 224, 128)
        } else if mouse_locked {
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

        if !mouse_locked && state.melody_strip.is_none() {
            egui::Area::new("cursor_free_pill".into())
                .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 18.0))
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
                .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, 42.0))
                .show(ctx, |ui| {
                    Frame::new()
                        .fill(Color32::from_rgba_premultiplied(18, 11, 6, 228))
                        .stroke(Stroke::new(1.2_f32, BRASS_MID))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(14, 7))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(&h.label).color(BRASS_LIGHT).strong().size(13.5));
                                ui.label(RichText::new(format!("Click or E — {}", h.hint)).color(PARCHMENT).size(11.5));
                            });
                        });
                });
        }
    }

    // Phonograph visual wax-cylinder contour strip (no raw note-name spoilers!)
    if let Some((_, active_idx)) = state.melody_strip {
        egui::Area::new("melody_strip".into())
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 72.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(MAHOGANY)
                    .stroke(Stroke::new(1.5_f32, BRASS_MID))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(Margin::symmetric(16, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("CLARA'S CADENCE:").color(BRASS_LIGHT).size(12.0));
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

    // Toast notification (comfortably above bottom controls hint strip)
    if let Some((msg, _)) = &state.toast {
        egui::Area::new("toast_bar".into())
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -56.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgba_premultiplied(32, 20, 12, 238))
                    .stroke(Stroke::new(1.5_f32, BRASS_LIGHT))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::symmetric(18, 9))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).color(Color32::from_rgb(255, 242, 206)).size(13.5));
                    });
            });
    }

    // Bottom hint strip (pure ASCII arrows — guaranteed crisp in egui default font)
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
                        "WASD Move  ·  Mouse Look  ·  Click / E Interact  ·  Esc Free Cursor  ·  Shift Run  ·  J/H/M"
                    } else {
                        "Click Scene to Look  ·  WASD Move  ·  Click / E Interact  ·  Shift Run  ·  J Journal  ·  H Help  ·  M Audio"
                    };
                    ui.add(
                        egui::Label::new(RichText::new(hint).size(11.5).color(PARCHMENT))
                            .wrap_mode(egui::TextWrapMode::Extend),
                    );
                });
        });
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

fn hud_button(ui: &mut egui::Ui, label: &str) -> bool {
    let btn = egui::Button::new(RichText::new(label).size(12.5).color(PARCHMENT))
        .fill(Color32::from_rgba_premultiplied(26, 16, 10, 222))
        .stroke(Stroke::new(1.2_f32, BRASS_MID))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(72.0, 28.0));
    ui.add(btn).clicked()
}

fn draw_journal_modal(
    ctx: &egui::Context,
    state: &mut GameState,
    tab: JournalTab,
    player_pos: glam::Vec3,
    player_yaw: f32,
    actions: &mut UiActions,
) {
    egui::Window::new("Artificer's Field Journal")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(740.0, 500.0))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(tab == JournalTab::Map, "Island Map").clicked() {
                    state.modal = ActiveModal::Journal { tab: JournalTab::Map };
                }
                for i in 0..5 {
                    let lbl = if state.collected_pages[i] {
                        format!("Page {}", JOURNAL_PAGES[i].numeral)
                    } else {
                        format!("Page {} (locked)", JOURNAL_PAGES[i].numeral)
                    };
                    if ui.selectable_label(tab == JournalTab::Page(i), lbl).clicked() {
                        state.modal = ActiveModal::Journal { tab: JournalTab::Page(i) };
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close [Esc]").clicked() {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    }
                });
            });
            ui.separator();

            match tab {
                JournalTab::Map => {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(360.0, 360.0), egui::Sense::hover());
                        draw_island_map_painter(ui.painter(), rect, state, player_pos, player_yaw);
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("ISLE SURVEY").size(16.0).strong().color(BRASS_LIGHT));
                            ui.add_space(8.0);
                            legend_row(ui, AMBER, "West: Boiler Foundry");
                            legend_row(ui, EMERALD, "East: Resonance Conservatory");
                            legend_row(ui, SAPPHIRE, "NW: Celestial Observatory");
                            legend_row(ui, PARCHMENT, "NE: Artificer's Lookout");
                            legend_row(ui, BRASS_LIGHT, "North: Chrono-Vault Sanctum");
                            ui.add_space(16.0);
                            ui.label(format!("Conduits Restored: {} / 4", state.conduits_lit_count()));
                            ui.label(format!("Drawbridge: {}", if state.bridge_lowered { "Lowered & Passable" } else { "Raised" }));
                            ui.label(format!("Vault Seals: {}", if state.vault_unlocked { "Unsealed" } else { "Sealed" }));
                            ui.label(format!("Journal Pages: {} / 5", state.pages_found_count()));
                            ui.add_space(10.0);
                            ui.label(RichText::new(format!("Almanac Seed: #{}", state.seed_code())).size(12.0).color(BRASS_MID));
                        });
                    });
                }
                JournalTab::Page(i) => {
                    let page = &JOURNAL_PAGES[i];
                    Frame::new()
                        .fill(PARCHMENT)
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(22))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(676.0, 390.0));
                            if !state.collected_pages[i] {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(120.0);
                                    ui.label(RichText::new(format!("Page {} — Undiscovered", page.numeral)).size(20.0).color(INK).strong());
                                    ui.add_space(10.0);
                                    ui.label(RichText::new(format!("Explore {} to recover this leaf.", page.location)).italics().color(Color32::from_rgb(92, 66, 35)));
                                });
                            } else {
                                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                                    ui.label(RichText::new(format!("Page {}: {}", page.numeral, page.title)).size(22.0).color(INK).strong());
                                    ui.label(RichText::new(page.location).italics().size(13.0).color(Color32::from_rgb(104, 74, 40)));
                                    ui.add_space(14.0);
                                    for p in state.journal_page_prose(i) {
                                        ui.label(RichText::new(p).size(14.5).color(INK));
                                        ui.add_space(10.0);
                                    }
                                });
                            }
                        });
                }
            }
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
        (0.0, -42.0, 25.0, BRASS_LIGHT, state.bridge_lowered, "Sanctum"),
    ] {
        let p = to_pt(cx, cz);
        painter.circle_filled(p, r, grass);
        painter.circle_stroke(p, r, Stroke::new(1.5_f32, BRASS_MID));
        painter.circle_filled(p, 6.5, if lit { dot_col } else { Color32::from_rgb(56, 44, 34) });
        painter.text(p + Vec2::new(0.0, r * 0.52), Align2::CENTER_CENTER, lbl, egui::FontId::proportional(10.5), PARCHMENT);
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
    egui::Window::new("Brass Celestial Spyglass")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(430.0, 470.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(360.0, 320.0), egui::Sense::hover());
                let painter = ui.painter();
                let c = rect.center();
                let bezel_r = 148.0;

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
                    painter.circle_filled(c + Vec2::new(dx, dy), sr, Color32::from_rgba_unmultiplied(236, 242, 255, alpha));
                }

                // Crosshair reticles & 3 concentric engraved astrolabe rings
                let reticle_col = Color32::from_rgba_unmultiplied(240, 207, 133, 62);
                painter.line_segment([c + Vec2::new(-bezel_r + 10.0, 0.0), c + Vec2::new(bezel_r - 10.0, 0.0)], Stroke::new(0.8_f32, reticle_col));
                painter.line_segment([c + Vec2::new(0.0, -bezel_r + 10.0), c + Vec2::new(0.0, bezel_r - 10.0)], Stroke::new(0.8_f32, reticle_col));
                let ring_col = Color32::from_rgba_unmultiplied(212, 172, 92, 128);
                painter.circle_stroke(c, 112.0, Stroke::new(1.1_f32, ring_col));
                painter.circle_stroke(c, 78.0, Stroke::new(1.1_f32, ring_col));
                painter.circle_stroke(c, 46.0, Stroke::new(1.1_f32, ring_col));

                // Plot the three wandering bodies dynamically at this run's Conjunction bearings
                let draw_orb = |pos: Pos2, col: Color32| {
                    painter.circle_filled(pos, 14.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 65));
                    painter.circle_filled(pos, 8.0, col);
                    painter.circle_filled(pos + Vec2::new(-2.0, -2.0), 2.8, Color32::from_rgba_unmultiplied(255, 252, 244, 220));
                };
                let ring_radii = [112.0_f32, 78.0, 46.0];
                let ring_cols = [Color32::from_rgb(255, 112, 92), SAPPHIRE, EMERALD];
                for i in 0..3 {
                    let ang = (state.astrolabe_targets[i] as f32) * std::f32::consts::FRAC_PI_4;
                    draw_orb(c + Vec2::new(ang.sin() * ring_radii[i], -ang.cos() * ring_radii[i]), ring_cols[i]);
                }

                // Engraved compass cardinal marks inside the brass rim
                let cfont = egui::FontId::proportional(13.0);
                painter.text(c + Vec2::new(0.0, -bezel_r + 16.0), Align2::CENTER_CENTER, "N", cfont.clone(), BRASS_LIGHT);
                painter.text(c + Vec2::new(bezel_r - 16.0, 0.0), Align2::CENTER_CENTER, "E", cfont.clone(), BRASS_LIGHT);
                painter.text(c + Vec2::new(0.0, bezel_r - 16.0), Align2::CENTER_CENTER, "S", cfont.clone(), BRASS_LIGHT);
                painter.text(c + Vec2::new(-bezel_r + 16.0, 0.0), Align2::CENTER_CENTER, "W", cfont, BRASS_LIGHT);

                painter.circle_stroke(c, bezel_r, Stroke::new(11.0_f32, BRASS_MID));
                painter.circle_stroke(c, bezel_r - 6.0, Stroke::new(1.5_f32, BRASS_LIGHT));

                ui.add_space(6.0);
                ui.label(RichText::new("The Conjunction Etched in Glass").italics().size(13.0).color(BRASS_LIGHT));
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Ruby Outer — {}", COMPASS_POETIC[state.astrolabe_targets[0]].0)).size(12.0).color(Color32::from_rgb(255, 146, 124)));
                ui.label(RichText::new(format!("Sapphire Middle — {}", COMPASS_POETIC[state.astrolabe_targets[1]].0)).size(12.0).color(SAPPHIRE));
                ui.label(RichText::new(format!("Emerald Inner — {}", COMPASS_POETIC[state.astrolabe_targets[2]].0)).size(12.0).color(EMERALD));
                ui.add_space(10.0);
                if ui.button("Step Back from Spyglass").clicked() {
                    state.modal = ActiveModal::None;
                    actions.modal_closed_by_click = true;
                }
            });
        });
}

fn draw_telegraph_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    egui::Window::new("Harbor Semaphore Telegraph")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(460.0, 390.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(360.0, 200.0), egui::Sense::hover());
                let painter = ui.painter();
                let c = rect.center();
                painter.rect_filled(rect, 8.0, Color32::from_rgb(16, 24, 38));
                painter.rect_stroke(rect, 8.0, Stroke::new(2.0_f32, BRASS_MID), egui::StrokeKind::Inside);

                // Brass semaphore mast with hour & quarter signal arms
                let mast_top = Pos2::new(c.x, c.y - 68.0);
                let mast_bot = Pos2::new(c.x, c.y + 84.0);
                painter.line_segment([mast_top, mast_bot], Stroke::new(8.0_f32, Color32::from_rgb(76, 62, 48)));
                let h_ang = (state.chrono_target_hour as f32 / 12.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let q_ang = (state.chrono_target_quarter as f32 / 4.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let h_end = Pos2::new(mast_top.x + h_ang.cos() * 64.0, mast_top.y + 28.0 + h_ang.sin() * 64.0);
                let q_end = Pos2::new(mast_top.x + q_ang.cos() * 48.0, mast_top.y + 28.0 + q_ang.sin() * 48.0);
                let piv = Pos2::new(mast_top.x, mast_top.y + 28.0);
                painter.line_segment([piv, h_end], Stroke::new(6.0_f32, Color32::from_rgb(206, 56, 48)));
                painter.line_segment([piv, q_end], Stroke::new(5.0_f32, VIOLET));
                painter.circle_filled(piv, 8.0, BRASS_LIGHT);
                painter.circle_filled(h_end, 6.0, BRASS_LIGHT);
                painter.circle_filled(q_end, 5.5, Color32::from_rgb(230, 198, 255));

                ui.add_space(10.0);
                let q_str = CHRONO_QUARTERS[state.chrono_target_quarter.min(3)];
                Frame::new()
                    .fill(PARCHMENT)
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("HARBOR SIGNAL TAPE — WATCH {}:{}", state.chrono_target_hour, q_str))
                                .color(INK)
                                .strong()
                                .size(15.0),
                        );
                    });
                ui.add_space(8.0);
                ui.label(RichText::new("Set Hour & Quarter on the Grand Chronometer in Central Plaza.").size(12.5).color(BRASS_LIGHT));
                ui.label(RichText::new("Moon tide phase is recorded inside the Celestial Observatory (Page V).").italics().size(11.5).color(PARCHMENT));
                ui.add_space(12.0);
                if ui.button("Step Back from Telegraph").clicked() {
                    state.modal = ActiveModal::None;
                    actions.modal_closed_by_click = true;
                }
            });
        });
}

fn draw_help_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    egui::Window::new("Expedition Guide")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(600.0, 410.0))
        .show(ctx, |ui| {
            ui.label(RichText::new("NAVIGATION & INTERACTION").strong().color(BRASS_LIGHT));
            ui.label("WASD / Up-Down Move · Shift Brisk Walk · Mouse Look (Click to Lock, Esc to Free)");
            if state.metalfx_label.is_empty() {
                ui.label("Click / E Interact · J Journal & Live Map · M Mute · H Help · Esc Close");
            } else {
                ui.label("Click / E Interact · J Journal · M Mute · F MetalFX · H Help · Esc Close");
            }
            ui.add_space(12.0);
            ui.label(RichText::new("EXPEDITION THREADS").strong().color(BRASS_LIGHT));
            ui.label(format!("{} Boiler Foundry (West) — balance Alpha, Beta & Gamma (clue: Page II in the Conservatory)", if state.foundry_solved { "[x]" } else { "[ ]" }));
            ui.label(format!("{} Resonance Conservatory (East) — sound Clara's cadence (clues: Phonograph in Plaza / Page III in Foundry)", if state.conservatory_solved { "[x]" } else { "[ ]" }));
            ui.label(format!("{} Celestial Observatory (NW) — align the three rings (clues: Spyglass & Page IV in the Lookout)", if state.observatory_solved { "[x]" } else { "[ ]" }));
            ui.label(format!("{} Grand Chronometer (Central Plaza) — lock watch & tide (clues: Pier Semaphore & Observatory Page V)", if state.chrono_solved { "[x]" } else { "[ ]" }));
            ui.label(format!("{} Pull the Master Ignition Lever between the twin Tesla coils in Central Plaza", if state.bridge_lowered { "[x]" } else { "[ ]" }));
            ui.label(format!("{} Unseal the 4 Chrono-Vault Resonators (order etched on the awakened Orrery beacons)", if state.vault_unlocked { "[x]" } else { "[ ]" }));
            ui.label(format!("{} Awaken the Aetherium Linking Engine inside the North Sanctum", if state.awakened { "[x]" } else { "[ ]" }));
            ui.add_space(12.0);
            ui.label(RichText::new(format!("Active GPU Backend: {}", gpu_label(state))).size(11.5).color(BRASS_MID));
            if !state.metalfx_label.is_empty() {
                ui.label(RichText::new(format!("Upscaling: {} (press F to toggle)", state.metalfx_label)).size(11.5).color(BRASS_MID));
            }
            ui.add_space(14.0);
            if ui.button("Close [Esc]").clicked() {
                state.modal = ActiveModal::None;
                actions.modal_closed_by_click = true;
            }
        });
}

fn draw_victory_modal(ctx: &egui::Context, state: &mut GameState, actions: &mut UiActions) {
    egui::Window::new("Aetherium Awakened")
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .fixed_size(Vec2::new(520.0, 350.0))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(14.0);
                paint_diamond_star(ui, 36.0, AMBER);
                ui.add_space(6.0);
                ui.label(RichText::new("AETHERIUM AWAKENED").size(28.0).strong().color(BRASS_LIGHT));
                ui.add_space(12.0);
                ui.label("Golden dawn breaks across copper spires and restless seas as the Linking Engine roars to life.");
                ui.add_space(8.0);
                ui.label(RichText::new("\"Welcome at last, latecomer. A new Age awaits.\" — Aldous Vance").italics().color(BRASS_LIGHT));
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(50.0);
                    ui.label(RichText::new(format!("TIME: {}", state.format_time())).strong().color(BRASS_LIGHT));
                    ui.add_space(26.0);
                    ui.label(RichText::new("CONDUITS: 4 / 4").strong().color(EMERALD));
                    ui.add_space(26.0);
                    ui.label(RichText::new(format!("PAGES: {} / 5", state.pages_found_count())).strong().color(AMBER));
                });
                ui.add_space(6.0);
                ui.label(RichText::new(format!("ALMANAC #{}", state.seed_code())).size(12.0).color(BRASS_MID));
                ui.add_space(26.0);
                ui.horizontal(|ui| {
                    ui.add_space(90.0);
                    if ui.button("Continue Exploring").clicked() {
                        state.modal = ActiveModal::None;
                        actions.modal_closed_by_click = true;
                    }
                    ui.add_space(18.0);
                    let replay = egui::Button::new(RichText::new("Play Again").strong().color(INK)).fill(BRASS_LIGHT);
                    if ui.add(replay).clicked() {
                        actions.restart_clicked = true;
                    }
                });
            });
        });
}
