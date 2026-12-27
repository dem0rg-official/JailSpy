use crate::engine::{JailSpyEngine, UiSnapshot};
use crate::i18n::{self, Lang};
use crate::models::{Robbery, ToastKind, APP_VERSION};
use crate::platform;
use crate::theme::{
    ease_expressive_spring, ease_in_out_cubic, ease_out_cubic, lerp_color, lerp_f32,
    spring_for_bool, Palette, StyleMode, ThemeId,
};
use chrono::{Local, TimeZone};
use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Id, Key, Layout, Margin, Mesh, Order, Pos2, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextEdit, Vec2, Visuals,
};
use std::collections::HashMap;
use std::time::{Duration, Instant};

fn font_display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

fn font_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

fn font_sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

fn font_mono_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("mono_medium".into()))
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "unbounded_bold".into(),
        FontData::from_static(include_bytes!("../assets/fonts/Unbounded-ExtraBold.ttf")).into(),
    );
    fonts.font_data.insert(
        "plex_sans".into(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexSans-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "plex_sans_medium".into(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexSans-Medium.ttf")).into(),
    );
    fonts.font_data.insert(
        "plex_mono".into(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "plex_mono_medium".into(),
        FontData::from_static(include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf")).into(),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "plex_sans".into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "plex_mono".into());
    fonts.families.insert(
        FontFamily::Name("display".into()),
        vec!["unbounded_bold".into(), "plex_sans_medium".into()],
    );
    fonts.families.insert(
        FontFamily::Name("medium".into()),
        vec!["plex_sans_medium".into(), "plex_sans".into()],
    );
    fonts.families.insert(
        FontFamily::Name("mono_medium".into()),
        vec!["plex_mono_medium".into(), "plex_mono".into()],
    );

    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, pal: Palette) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = pal.bg_canvas;
    visuals.window_fill = pal.bg_card;
    visuals.extreme_bg_color = pal.bg_canvas;
    visuals.faint_bg_color = pal.bg_card;
    visuals.code_bg_color = pal.bg_elevated;
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.accent);
    visuals.window_stroke = Stroke::new(1.0_f32, pal.border_strong);
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = pal.bg_card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = pal.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = pal.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

    visuals.widgets.hovered.bg_fill = pal.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = pal.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.border_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = pal.bg_selected;
    visuals.widgets.active.weak_bg_fill = pal.bg_selected;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, pal.accent_border);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(10);
    visuals.widgets.active.expansion = 0.0;

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.interaction.selectable_labels = false;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    ctx.set_style(style);
}

struct ActiveToast {
    kind: ToastKind,
    message: String,
    created_at: Instant,
    expires_at: Instant,
}

pub struct JailSpyApp {
    engine: JailSpyEngine,

    // Smooth theme crossfade state
    theme_from: Palette,
    theme_to_id: ThemeId,
    theme_current: Palette,
    theme_anim_start: Option<Instant>,

    // Smooth bidirectional transitions for M3 Expressive & Frosted Glass
    m3_from: f32,
    m3_target: bool,
    m3_current: f32,
    m3_anim_start: Option<Instant>,
    frosted_from: f32,
    frosted_target: bool,
    frosted_current: f32,
    frosted_anim_start: Option<Instant>,

    // Navigation & filter state
    search: String,
    selected_tab: String,
    tab_switched_at: Instant,
    selected_idx: usize,
    force_setup: bool,

    pity_delay_buf: String,
    max_players_buf: String,

    // Setup modal
    setup_lang: Lang,
    setup_token: String,
    setup_error: String,
    setup_opened_at: Option<Instant>,

    // Settings modal
    settings_open: bool,
    settings_lang: Lang,
    settings_theme: ThemeId,
    settings_m3: bool,
    settings_frosted: bool,
    settings_delay_buf: String,
    settings_token: String,
    settings_error: String,

    // Micro-animation state
    app_started_at: Instant,
    refresh_spin_angle: f32,
    seen_toast_id: u64,
    active_toast: Option<ActiveToast>,
    focus_search_next: bool,
}

impl JailSpyApp {
    pub fn new(cc: &eframe::CreationContext<'_>, engine: JailSpyEngine, force_setup: bool) -> Self {
        setup_fonts(&cc.egui_ctx);
        let snap = engine.snapshot();
        let pal = snap.theme.palette();
        apply_theme(&cc.egui_ctx, pal);
        engine.attach_egui_ctx(cc.egui_ctx.clone());
        let now = Instant::now();
        let init_m3 = snap.m3_expressive;
        let init_frosted = snap.m3_expressive && snap.frosted_glass;
        Self {
            engine,
            theme_from: pal,
            theme_to_id: snap.theme,
            theme_current: pal,
            theme_anim_start: None,
            m3_from: if init_m3 { 1.0 } else { 0.0 },
            m3_target: init_m3,
            m3_current: if init_m3 { 1.0 } else { 0.0 },
            m3_anim_start: None,
            frosted_from: if init_frosted { 1.0 } else { 0.0 },
            frosted_target: init_frosted,
            frosted_current: if init_frosted { 1.0 } else { 0.0 },
            frosted_anim_start: None,
            search: String::new(),
            selected_tab: String::new(),
            tab_switched_at: now,
            selected_idx: 0,
            force_setup,
            pity_delay_buf: format!("{}", snap.pity_delay as u32),
            max_players_buf: format!("{}", snap.filters.max_players),
            setup_lang: snap.lang,
            setup_token: String::new(),
            setup_error: String::new(),
            setup_opened_at: None,
            settings_open: false,
            settings_lang: snap.lang,
            settings_theme: snap.theme,
            settings_m3: snap.m3_expressive,
            settings_frosted: snap.frosted_glass,
            settings_delay_buf: format!("{}", snap.pity_delay as u32),
            settings_token: String::new(),
            settings_error: String::new(),
            app_started_at: now,
            refresh_spin_angle: 0.0,
            seen_toast_id: 0,
            active_toast: None,
            focus_search_next: false,
        }
    }

    fn update_theme_transition(
        &mut self,
        ctx: &egui::Context,
        target: ThemeId,
        visible_window: bool,
    ) -> Palette {
        if target != self.theme_to_id {
            self.theme_from = self.theme_current;
            self.theme_to_id = target;
            self.theme_anim_start = Some(Instant::now());
        }
        if let Some(start) = self.theme_anim_start {
            let raw = (start.elapsed().as_secs_f32() / 0.24).clamp(0.0, 1.0);
            let t = ease_out_cubic(raw);
            self.theme_current = Palette::lerp(self.theme_from, target.palette(), t);
            apply_theme(ctx, self.theme_current);
            if raw < 1.0 && visible_window {
                ctx.request_repaint();
            } else {
                self.theme_current = target.palette();
                self.theme_anim_start = None;
                apply_theme(ctx, self.theme_current);
            }
        }
        self.theme_current
    }

    fn update_style_mode_transition(
        &mut self,
        ctx: &egui::Context,
        target_m3: bool,
        target_frosted: bool,
        visible_window: bool,
    ) -> StyleMode {
        let mut animating = false;

        if target_m3 != self.m3_target {
            self.m3_from = self.m3_current;
            self.m3_target = target_m3;
            self.m3_anim_start = Some(Instant::now());
        }
        if let Some(start) = self.m3_anim_start {
            let raw = (start.elapsed().as_secs_f32() / 0.26).clamp(0.0, 1.0);
            let t = ease_out_cubic(raw);
            let dst = if self.m3_target { 1.0 } else { 0.0 };
            self.m3_current = lerp_f32(self.m3_from, dst, t);
            if raw < 1.0 && visible_window {
                animating = true;
            } else {
                self.m3_current = dst;
                self.m3_anim_start = None;
            }
        }

        if target_frosted != self.frosted_target {
            self.frosted_from = self.frosted_current;
            self.frosted_target = target_frosted;
            self.frosted_anim_start = Some(Instant::now());
        }
        if let Some(start) = self.frosted_anim_start {
            let raw = (start.elapsed().as_secs_f32() / 0.28).clamp(0.0, 1.0);
            let t = ease_out_cubic(raw);
            let dst = if self.frosted_target { 1.0 } else { 0.0 };
            self.frosted_current = lerp_f32(self.frosted_from, dst, t);
            if raw < 1.0 && visible_window {
                animating = true;
            } else {
                self.frosted_current = dst;
                self.frosted_anim_start = None;
            }
        }

        if animating {
            ctx.request_repaint();
        }

        StyleMode {
            m3: self.m3_current,
            frosted: self.frosted_current,
        }
    }

    fn open_settings(&mut self, snap: &UiSnapshot) {
        self.settings_lang = snap.lang;
        self.settings_theme = snap.theme;
        self.settings_m3 = snap.m3_expressive;
        self.settings_frosted = snap.frosted_glass;
        self.settings_delay_buf = format!("{}", snap.pity_delay as u32);
        self.settings_token.clear();
        self.settings_error.clear();
        self.settings_open = true;
    }

    fn switch_tab(&mut self, tab: String) {
        if self.selected_tab != tab {
            self.selected_tab = tab;
            self.selected_idx = 0;
            self.tab_switched_at = Instant::now();
        }
    }

    fn filtered_rows<'a>(&self, snap: &'a UiSnapshot) -> Vec<&'a Robbery> {
        let needle = self.search.trim().to_lowercase();
        snap.rows
            .iter()
            .filter(|row| {
                if !self.selected_tab.is_empty() && row.marker != self.selected_tab {
                    return false;
                }
                if !needle.is_empty()
                    && !row.name.to_lowercase().contains(&needle)
                    && !row.job_id.to_lowercase().contains(&needle)
                {
                    return false;
                }
                if snap.filters.skip_full && row.server_full {
                    return false;
                }
                if snap.filters.only_open && row.status_code != 1 {
                    return false;
                }
                if snap.filters.player_count
                    && row
                        .total_players
                        .map(|p| p > snap.filters.max_players)
                        .unwrap_or(true)
                {
                    return false;
                }
                true
            })
            .collect()
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, snap: &UiSnapshot, visible: &[&Robbery]) {
        let setup_open = snap.setup_required || self.force_setup;
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.settings_open {
                self.settings_open = false;
                return;
            }
            ctx.memory_mut(|m| m.surrender_focus(Id::new("search_box")));
            return;
        }
        if setup_open || self.settings_open || ctx.wants_keyboard_input() {
            return;
        }

        let (down, up, enter, slash, key_a, key_c, key_f, key_o, key_p, key_r, key_s, key_j, key_k) =
            ctx.input(|i| {
                let no_mod = !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.command;
                let mut text_cmd = None;
                if no_mod {
                    for ev in &i.events {
                        if let egui::Event::Text(t) = ev {
                            if let Some(ch) = t.chars().next() {
                                text_cmd = Some(normalize_ru_key(ch));
                            }
                        }
                    }
                }
                (
                    i.key_pressed(Key::ArrowDown),
                    i.key_pressed(Key::ArrowUp),
                    i.key_pressed(Key::Enter),
                    text_cmd == Some('/'),
                    (no_mod && i.key_pressed(Key::A)) || text_cmd == Some('a'),
                    (no_mod && i.key_pressed(Key::C)) || text_cmd == Some('c'),
                    (no_mod && i.key_pressed(Key::F)) || text_cmd == Some('f'),
                    (no_mod && i.key_pressed(Key::O)) || text_cmd == Some('o'),
                    (no_mod && i.key_pressed(Key::P)) || text_cmd == Some('p'),
                    (no_mod && i.key_pressed(Key::R)) || text_cmd == Some('r'),
                    (no_mod && i.key_pressed(Key::S)) || text_cmd == Some('s'),
                    (no_mod && i.key_pressed(Key::J)) || text_cmd == Some('j'),
                    (no_mod && i.key_pressed(Key::K)) || text_cmd == Some('k'),
                )
            });

        if (down || key_j) && !visible.is_empty() {
            self.selected_idx = (self.selected_idx + 1).min(visible.len() - 1);
        } else if up || key_k {
            self.selected_idx = self.selected_idx.saturating_sub(1);
        } else if enter {
            if let Some(row) = visible.get(self.selected_idx) {
                self.engine.manual_join_async((*row).clone());
            }
        } else if slash {
            self.focus_search_next = true;
        } else if key_c {
            self.search.clear();
            self.switch_tab(String::new());
        } else if key_a {
            if snap.auto.enabled {
                self.engine.stop_auto();
            } else if let Some(row) = visible.get(self.selected_idx) {
                self.engine.start_auto(row.marker.clone());
            }
        } else if key_f {
            self.engine.update_filters(|f| f.skip_full = !f.skip_full);
        } else if key_o {
            self.engine.update_filters(|f| f.only_open = !f.only_open);
        } else if key_p {
            self.engine.set_pity(Some(!snap.pity_enabled), None);
        } else if key_r {
            self.engine.trigger_refresh();
        } else if key_s {
            self.open_settings(snap);
        }
    }

    fn render_header(
        &mut self,
        ctx: &egui::Context,
        snap: &UiSnapshot,
        pal: Palette,
        mode: StyleMode,
        window_focused: bool,
    ) {
        let s = i18n::strings(snap.lang);
        if snap.refreshing && window_focused {
            let dt = ctx.input(|i| i.stable_dt).min(0.05);
            self.refresh_spin_angle = (self.refresh_spin_angle + dt * 6.0) % std::f32::consts::TAU;
            ctx.request_repaint();
        } else if self.refresh_spin_angle.abs() > 0.01 {
            let dt = ctx.input(|i| i.stable_dt).min(0.05);
            self.refresh_spin_angle += dt * 7.5;
            if self.refresh_spin_angle >= std::f32::consts::TAU {
                self.refresh_spin_angle = 0.0;
            } else if window_focused {
                ctx.request_repaint();
            }
        }

        let pulse_phase = if snap.connected && window_focused {
            ctx.request_repaint_after(Duration::from_millis(33));
            (self.app_started_at.elapsed().as_secs_f32() % 2.8) / 2.8
        } else {
            0.0
        };

        let header_fill = if mode.frosted > 0.005 {
            Color32::TRANSPARENT
        } else {
            pal.bg_canvas
        };

        egui::TopBottomPanel::top("app_header")
            .frame(Frame::NONE.fill(header_fill).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 22,
                bottom: 10,
            }))
            .show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 36.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new("JAILSPY")
                                .font(font_display(28.0))
                                .color(pal.text_primary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(APP_VERSION)
                                .font(font_mono(12.0))
                                .color(pal.text_muted),
                        );

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;

                            let gear_target = self.settings_open
                                || ctx.memory(|m| {
                                    m.data
                                        .get_temp::<bool>(Id::new("hdr_settings_h"))
                                        .unwrap_or(false)
                                });
                            let gear_hov = ctx.animate_bool_with_time(
                                Id::new("hdr_gear_rot"),
                                gear_target,
                                0.20,
                            );
                            let gear_resp = header_icon_btn(
                                ui,
                                "hdr_settings",
                                s.kb_settings,
                                pal,
                                mode,
                                |p, r, col| {
                                    paint_gear_icon(
                                        p,
                                        r.center(),
                                        col,
                                        spring_for_bool(gear_hov, gear_target, mode.m3 * 0.45)
                                            * 0.65,
                                    );
                                },
                            );
                            ctx.memory_mut(|m| {
                                m.data
                                    .insert_temp(Id::new("hdr_settings_h"), gear_resp.hovered());
                            });
                            if gear_resp.clicked() {
                                self.open_settings(snap);
                            }

                            let spin = self.refresh_spin_angle;
                            let is_ref = snap.refreshing;
                            if header_icon_btn(
                                ui,
                                "hdr_refresh",
                                s.kb_refresh,
                                pal,
                                mode,
                                |p, r, col| {
                                    paint_refresh_icon(
                                        p,
                                        r.center(),
                                        if is_ref { pal.accent } else { col },
                                        spin,
                                    );
                                },
                            )
                            .clicked()
                            {
                                self.engine.trigger_refresh();
                            }

                            if header_theme_btn(ui, snap.theme, pal, mode).clicked() {
                                let idx = ThemeId::ALL
                                    .iter()
                                    .position(|t| *t == snap.theme)
                                    .unwrap_or(0);
                                let next = ThemeId::ALL[(idx + 1) % ThemeId::ALL.len()];
                                self.engine.set_theme(next);
                            }

                            if let Some(new_lang) =
                                lang_segment(ui, "hdr_lang", snap.lang, false, pal, mode)
                            {
                                self.engine.set_language(new_lang);
                            }

                            let (dot_col, status_lbl) = if snap.connected {
                                (pal.positive, s.live)
                            } else if snap.last_error.is_some() {
                                (pal.danger, s.connecting)
                            } else {
                                (pal.warning, s.connecting)
                            };
                            status_pill_34(
                                ui,
                                dot_col,
                                status_lbl,
                                snap.rows.len(),
                                snap.connected && window_focused,
                                pulse_phase,
                                pal,
                                mode,
                            );
                        });
                    },
                );

                ui.add_space(16.0);

                // Row 2: Robbery server tabs (underlined in Standard, floating tonal pill in M3 Expressive!)
                let mut counts: HashMap<&str, usize> = HashMap::new();
                for r in &snap.rows {
                    *counts.entry(r.marker.as_str()).or_insert(0) += 1;
                }
                let mut markers: Vec<(&str, usize)> = counts.into_iter().collect();
                markers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

                // Keep constant padding on the tab rail so toggling Frosted Glass never shifts layout
                let tab_rail_fill = if mode.frosted > 0.01 {
                    mode.surface_fill(pal, Color32::TRANSPARENT, 0.56)
                } else {
                    Color32::TRANSPARENT
                };
                let tab_rail_stroke = if mode.frosted > 0.01 {
                    Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
                } else {
                    Stroke::NONE
                };

                Frame::NONE
                    .fill(tab_rail_fill)
                    .stroke(tab_rail_stroke)
                    .corner_radius(CornerRadius::same(lerp_f32(12.0, 22.0, mode.m3).round() as u8))
                    .inner_margin(Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        ScrollArea::horizontal()
                            .id_salt("robbery_tabs")
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                            )
                            .show(ui, |ui| {
                                let mut active_rect: Option<(Rect, Color32)> = None;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    let (all_rect, all_resp) = server_tab(
                                        ui,
                                        s.all_robberies,
                                        snap.rows.len(),
                                        self.selected_tab.is_empty(),
                                        false,
                                        pal,
                                        mode,
                                    );
                                    if self.selected_tab.is_empty() {
                                        active_rect = Some((all_rect, pal.accent));
                                    }
                                    if all_resp.clicked() {
                                        self.switch_tab(String::new());
                                    }

                                    for (marker, cnt) in &markers {
                                        let active = self.selected_tab == *marker;
                                        let auto_locked =
                                            snap.auto.enabled && snap.auto.marker == *marker;
                                        let (rect, resp) = server_tab(
                                            ui,
                                            marker,
                                            *cnt,
                                            active,
                                            auto_locked,
                                            pal,
                                            mode,
                                        );
                                        if active {
                                            active_rect = Some((
                                                rect,
                                                if auto_locked {
                                                    pal.warning
                                                } else {
                                                    pal.accent
                                                },
                                            ));
                                        }
                                        if resp.clicked() {
                                            self.switch_tab((*marker).to_string());
                                        }
                                    }
                                });

                                // Sliding bottom accent underline (fades out cleanly as M3 tonal pills take over!)
                                if let Some((target, col)) = active_rect {
                                    let line_alpha = ((1.0 - mode.m3 * 0.85).clamp(0.0, 1.0) * 255.0) as u8;
                                    if line_alpha > 4 {
                                        let target_x = target.left() + 12.0;
                                        let target_w = (target.width() - 24.0).max(12.0);
                                        let anim_x = ctx.animate_value_with_time(
                                            Id::new("tab_underline_x"),
                                            target_x,
                                            0.18,
                                        );
                                        let anim_w = ctx.animate_value_with_time(
                                            Id::new("tab_underline_w"),
                                            target_w,
                                            0.18,
                                        );
                                        let bar = Rect::from_min_size(
                                            Pos2::new(anim_x, target.bottom() - 2.0),
                                            Vec2::new(anim_w, 2.0),
                                        );
                                        ui.painter().rect_filled(
                                            bar,
                                            1.0,
                                            Color32::from_rgba_unmultiplied(
                                                col.r(),
                                                col.g(),
                                                col.b(),
                                                line_alpha,
                                            ),
                                        );
                                    }
                                }
                            });
                    });
            });
    }

    fn render_body(
        &mut self,
        ctx: &egui::Context,
        snap: &UiSnapshot,
        visible: &[&Robbery],
        pal: Palette,
        mode: StyleMode,
        window_focused: bool,
    ) {
        let s = i18n::strings(snap.lang);
        let selected_row = visible.get(self.selected_idx).copied();
        let body_fill = if mode.frosted > 0.005 {
            Color32::TRANSPARENT
        } else {
            pal.bg_canvas
        };

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(body_fill).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 10,
                bottom: 24,
            }))
            .show(ctx, |ui| {
                if let Some(err) = &snap.last_error {
                    Frame::NONE
                        .fill(pal.danger_soft)
                        .stroke(Stroke::new(1.0_f32, pal.danger_border))
                        .corner_radius(CornerRadius::same(lerp_f32(12.0, 20.0, mode.m3) as u8))
                        .inner_margin(Margin::symmetric(16, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(err)
                                        .font(font_sans(13.0))
                                        .color(pal.danger_text),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if secondary_button(
                                        ui,
                                        "fix_tok",
                                        s.update_token,
                                        30.0,
                                        pal,
                                        mode,
                                    )
                                    .clicked()
                                    {
                                        self.open_settings(snap);
                                    }
                                });
                            });
                        });
                    ui.add_space(12.0);
                }

                let total_w = ui.available_width();
                let total_h = ui.available_height();
                let right_w = 316.0_f32.min((total_w * 0.36).max(270.0));
                let gap = 20.0_f32;
                let left_w = (total_w - right_w - gap).max(360.0);

                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;

                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, total_h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.render_servers_card(
                                ctx,
                                ui,
                                snap,
                                visible,
                                left_w,
                                total_h,
                                pal,
                                mode,
                                window_focused,
                            );
                        },
                    );

                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, total_h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.render_action_panel(
                                ctx,
                                ui,
                                snap,
                                selected_row,
                                right_w,
                                pal,
                                mode,
                            );
                        },
                    );
                });
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_servers_card(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        snap: &UiSnapshot,
        visible: &[&Robbery],
        width: f32,
        height: f32,
        pal: Palette,
        mode: StyleMode,
        window_focused: bool,
    ) {
        let s = i18n::strings(snap.lang);

        let tab_raw = (self.tab_switched_at.elapsed().as_secs_f32() / 0.18).clamp(0.0, 1.0);
        if tab_raw < 1.0 && window_focused {
            ctx.request_repaint();
        }
        let tab_ease = ease_expressive_spring(tab_raw, mode.m3 * 0.4);
        let tab_y_nudge = ((1.0 - tab_ease) * 6.0).max(0.0);

        let card_r = mode.card_radius();
        let card_fill = mode.surface_fill(pal, pal.bg_card, 0.72);
        let card_stroke = if mode.frosted > 0.01 {
            Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
        } else {
            Stroke::NONE
        };

        Frame::NONE
            .fill(card_fill)
            .stroke(card_stroke)
            .corner_radius(CornerRadius::same(card_r.round() as u8))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(width - 32.0, height - 32.0));
                ui.set_max_size(Vec2::new(width - 32.0, height - 32.0));

                // Uniform 34px filter toolbar
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let search_bg = if mode.frosted > 0.01 {
                            Color32::from_rgba_unmultiplied(
                                pal.bg_canvas.r(),
                                pal.bg_canvas.g(),
                                pal.bg_canvas.b(),
                                lerp_f32(255.0, 175.0, mode.frosted) as u8,
                            )
                        } else {
                            pal.bg_canvas
                        };
                        Frame::NONE
                            .fill(search_bg)
                            .stroke(if mode.frosted > 0.01 {
                                Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
                            } else {
                                Stroke::NONE
                            })
                            .corner_radius(CornerRadius::same(mode.control_radius() as u8))
                            .inner_margin(Margin::symmetric(12, 0))
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(204.0, 34.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        let (sr, _) = ui.allocate_exact_size(
                                            Vec2::splat(14.0),
                                            Sense::hover(),
                                        );
                                        paint_search_icon(
                                            ui.painter(),
                                            sr.center(),
                                            pal.text_muted,
                                        );
                                        let edit = ui.add(
                                            TextEdit::singleline(&mut self.search)
                                                .id(Id::new("search_box"))
                                                .desired_width(156.0)
                                                .frame(false)
                                                .hint_text(
                                                    RichText::new(s.search_placeholder)
                                                        .color(pal.text_muted),
                                                )
                                                .font(font_sans(13.0)),
                                        );
                                        if self.focus_search_next {
                                            edit.request_focus();
                                            self.focus_search_next = false;
                                        }
                                        if edit.changed() {
                                            self.selected_idx = 0;
                                        }
                                        if !self.search.is_empty() {
                                            let clear_r = ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new("×")
                                                            .font(font_sans(14.0))
                                                            .color(pal.text_muted),
                                                    )
                                                    .fill(Color32::TRANSPARENT)
                                                    .stroke(Stroke::NONE),
                                                )
                                                .on_hover_cursor(CursorIcon::PointingHand);
                                            if clear_r.clicked() {
                                                self.search.clear();
                                                self.selected_idx = 0;
                                            }
                                        }
                                    },
                                );
                            });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;

                            let max_on = snap.filters.player_count;
                            let max_t = ctx.animate_bool_with_time(
                                Id::new("pill_max_anim"),
                                max_on,
                                0.14,
                            );
                            let active_bg =
                                lerp_color(pal.accent_soft, pal.primary_container, mode.m3);
                            let active_fg =
                                lerp_color(pal.accent, pal.on_primary_container, mode.m3);
                            let max_bg = lerp_color(pal.bg_elevated, active_bg, max_t);
                            let max_fg = lerp_color(pal.text_secondary, active_fg, max_t);

                            Frame::NONE
                                .fill(max_bg)
                                .corner_radius(CornerRadius::same(mode.control_radius() as u8))
                                .inner_margin(Margin::symmetric(12, 0))
                                .show(ui, |ui| {
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(82.0, 34.0),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let lbl_resp = ui
                                                .add(
                                                    egui::Label::new(
                                                        RichText::new(format!(
                                                            "{} ≤",
                                                            s.max_players_short
                                                        ))
                                                        .font(font_medium(12.5))
                                                        .color(max_fg),
                                                    )
                                                    .sense(Sense::click()),
                                                )
                                                .on_hover_cursor(CursorIcon::PointingHand);
                                            if lbl_resp.clicked() {
                                                self.engine.update_filters(|f| {
                                                    f.player_count = !f.player_count
                                                });
                                            }
                                            let edit = ui.add(
                                                TextEdit::singleline(&mut self.max_players_buf)
                                                    .desired_width(28.0)
                                                    .frame(false)
                                                    .horizontal_align(Align::Center)
                                                    .font(font_mono_medium(12.5)),
                                            );
                                            if edit.lost_focus() {
                                                if let Ok(v) =
                                                    self.max_players_buf.trim().parse::<u32>()
                                                {
                                                    let clamped = v.clamp(1, 100);
                                                    self.max_players_buf = clamped.to_string();
                                                    self.engine.update_filters(|f| {
                                                        f.player_count = true;
                                                        f.max_players = clamped;
                                                    });
                                                } else {
                                                    self.max_players_buf =
                                                        snap.filters.max_players.to_string();
                                                }
                                            }
                                        },
                                    );
                                });

                            if filter_pill_34(
                                ui,
                                "pill_open",
                                s.only_open,
                                snap.filters.only_open,
                                pal,
                                mode,
                            )
                            .clicked()
                            {
                                self.engine.update_filters(|f| f.only_open = !f.only_open);
                            }

                            if filter_pill_34(
                                ui,
                                "pill_full",
                                s.skip_full,
                                snap.filters.skip_full,
                                pal,
                                mode,
                            )
                            .clicked()
                            {
                                self.engine.update_filters(|f| f.skip_full = !f.skip_full);
                            }
                        });
                    },
                );

                ui.add_space(12.0 + tab_y_nudge);

                if visible.is_empty() {
                    let has_filters = !self.search.is_empty()
                        || !self.selected_tab.is_empty()
                        || snap.filters.skip_full
                        || snap.filters.only_open
                        || snap.filters.player_count;
                    ui.add_space(72.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(if has_filters {
                                s.empty_filtered
                            } else {
                                s.empty_no_feed
                            })
                            .font(font_medium(15.0))
                            .color(pal.text_primary),
                        );
                        if !snap.connected {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(s.empty_waiting)
                                    .font(font_sans(13.0))
                                    .color(pal.text_muted),
                            );
                        }
                        if has_filters {
                            ui.add_space(12.0);
                            if secondary_button(ui, "reset_f", s.clear_filters, 34.0, pal, mode)
                                .clicked()
                            {
                                self.search.clear();
                                self.switch_tab(String::new());
                                self.engine.update_filters(|f| {
                                    f.skip_full = false;
                                    f.only_open = false;
                                    f.player_count = false;
                                });
                            }
                        }
                    });
                    return;
                }

                // Virtualized server list with exact show_rows height math (zero bottom void)
                let list_w = ui.available_width();
                let row_h = 46.0;
                let mut double_clicked_row: Option<Robbery> = None;
                let mut copied_job: Option<String> = None;
                let showing_single_robbery = !self.selected_tab.is_empty();

                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ScrollArea::vertical()
                        .id_salt("servers_list")
                        .auto_shrink([false, false])
                        .show_rows(ui, row_h, visible.len(), |ui, row_range| {
                            for idx in row_range {
                                let row = visible[idx];
                                let is_selected = idx == self.selected_idx;
                                let is_auto_current = snap.auto.enabled
                                    && snap.auto.running
                                    && snap.auto.current_job == row.job_id;

                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(list_w - 6.0, row_h),
                                    Sense::click(),
                                );
                                let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
                                let hovered = ui.rect_contains_pointer(rect);

                                let hover_t = ctx.animate_bool_with_time(
                                    Id::new(("row_hov", idx)),
                                    hovered && !is_selected,
                                    0.13,
                                );
                                let sel_t = ctx.animate_bool_with_time(
                                    Id::new(("row_sel", idx)),
                                    is_selected || is_auto_current,
                                    0.16,
                                );
                                let press_shrink = if resp.is_pointer_button_down_on() {
                                    lerp_f32(0.8, 1.4, mode.m3)
                                } else {
                                    0.0
                                };

                                // Keep content rows crisp and transparent over the card surface
                                let idle_row_bg = Color32::TRANSPARENT;
                                let sel_target = lerp_color(
                                    pal.bg_selected,
                                    lerp_color(pal.bg_selected, pal.primary_container, 0.35),
                                    mode.m3,
                                );
                                let base = lerp_color(idle_row_bg, pal.bg_elevated, hover_t);
                                let fill = lerp_color(base, sel_target, sel_t);
                                let draw_rect = rect.shrink(press_shrink);
                                let row_r = mode.row_radius(is_selected || is_auto_current);
                                let p = ui.painter();
                                if fill.a() > 0 {
                                    p.rect_filled(draw_rect, row_r, fill);
                                }

                                if sel_t > 0.02 {
                                    let bar_col = if is_auto_current {
                                        pal.warning
                                    } else {
                                        pal.accent
                                    };
                                    let max_h = draw_rect.height() - 18.0;
                                    let h = max_h
                                        * spring_for_bool(
                                            sel_t,
                                            is_selected || is_auto_current,
                                            mode.m3 * 0.35,
                                        )
                                        .clamp(0.0, 1.0);
                                    let bar = Rect::from_center_size(
                                        Pos2::new(draw_rect.left() + 6.5, draw_rect.center().y),
                                        Vec2::new(3.0, h),
                                    );
                                    p.rect_filled(bar, 1.5, bar_col);
                                }

                                let cy = draw_rect.center().y;
                                let x_nudge = (hover_t.max(sel_t)) * lerp_f32(3.0, 5.0, mode.m3);

                                let title_text = if showing_single_robbery {
                                    format!("#{}", idx + 1)
                                } else {
                                    truncate_chars(&row.name, 20)
                                };
                                p.text(
                                    Pos2::new(draw_rect.left() + 18.0 + x_nudge, cy),
                                    egui::Align2::LEFT_CENTER,
                                    title_text,
                                    if showing_single_robbery {
                                        font_mono_medium(13.0)
                                    } else {
                                        font_medium(14.0)
                                    },
                                    if showing_single_robbery {
                                        pal.text_muted
                                    } else {
                                        pal.text_primary
                                    },
                                );

                                let status_x = if showing_single_robbery {
                                    draw_rect.left() + 64.0
                                } else {
                                    draw_rect.left() + (draw_rect.width() * 0.28).max(168.0)
                                };
                                let (s_col, s_lbl) = if row.status_code == 1 {
                                    (pal.positive, s.status_open)
                                } else if row.status_code == 2 {
                                    (pal.warning, s.status_active)
                                } else {
                                    (pal.text_muted, s.status_unknown)
                                };
                                p.circle_filled(Pos2::new(status_x, cy), 4.0, s_col);
                                p.text(
                                    Pos2::new(status_x + 12.0, cy),
                                    egui::Align2::LEFT_CENTER,
                                    s_lbl,
                                    font_medium(13.0),
                                    s_col,
                                );

                                let time_x = status_x + 114.0;
                                p.text(
                                    Pos2::new(time_x, cy),
                                    egui::Align2::LEFT_CENTER,
                                    &row.opening_time,
                                    font_mono(12.5),
                                    pal.text_secondary,
                                );

                                let id_x = time_x + 82.0;
                                if draw_rect.right() - id_x > 210.0 && !row.job_id.is_empty() {
                                    p.text(
                                        Pos2::new(id_x, cy),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(&row.job_id, 12),
                                        font_mono(12.0),
                                        pal.text_muted,
                                    );
                                    if hovered || is_selected {
                                        let copy_rect = Rect::from_center_size(
                                            Pos2::new(id_x + 98.0, cy),
                                            Vec2::splat(22.0),
                                        );
                                        let cresp = ui
                                            .interact(
                                                copy_rect,
                                                Id::new(("copy_srv", idx)),
                                                Sense::click(),
                                            )
                                            .on_hover_cursor(CursorIcon::PointingHand);
                                        if cresp.hovered() {
                                            p.rect_filled(copy_rect, 6.0, pal.bg_hover);
                                        }
                                        paint_copy_icon(
                                            p,
                                            copy_rect.center(),
                                            if cresp.hovered() {
                                                pal.text_primary
                                            } else {
                                                pal.text_muted
                                            },
                                            if fill.a() > 200 { fill } else { pal.bg_card },
                                        );
                                        if cresp.clicked() {
                                            copied_job = Some(row.job_id.clone());
                                        }
                                    }
                                }

                                let right_edge = draw_rect.right() - 16.0;
                                let total_str = row
                                    .total_players
                                    .map(|n| n.to_string())
                                    .unwrap_or_else(|| "—".to_string());
                                let split_str = match (row.criminals, row.cops) {
                                    (Some(c), Some(cp)) => format!("{c}c / {cp}p"),
                                    _ => String::new(),
                                };

                                let players_x = if row.server_full {
                                    let badge_rect = Rect::from_min_size(
                                        Pos2::new(right_edge - 48.0, cy - 10.0),
                                        Vec2::new(48.0, 20.0),
                                    );
                                    p.rect_filled(
                                        badge_rect,
                                        lerp_f32(6.0, 10.0, mode.m3),
                                        pal.danger_soft,
                                    );
                                    p.text(
                                        badge_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        s.full_badge,
                                        font_medium(11.0),
                                        pal.danger_text,
                                    );
                                    badge_rect.left() - 12.0
                                } else {
                                    right_edge
                                };

                                if !split_str.is_empty() {
                                    p.text(
                                        Pos2::new(players_x, cy),
                                        egui::Align2::RIGHT_CENTER,
                                        &split_str,
                                        font_mono(12.0),
                                        pal.text_muted,
                                    );
                                    p.text(
                                        Pos2::new(players_x - 66.0, cy),
                                        egui::Align2::RIGHT_CENTER,
                                        &total_str,
                                        font_mono_medium(13.5),
                                        pal.text_primary,
                                    );
                                } else {
                                    p.text(
                                        Pos2::new(players_x, cy),
                                        egui::Align2::RIGHT_CENTER,
                                        &total_str,
                                        font_mono_medium(13.5),
                                        pal.text_primary,
                                    );
                                }

                                if resp.double_clicked() {
                                    self.selected_idx = idx;
                                    double_clicked_row = Some(row.clone());
                                } else if resp.clicked() {
                                    self.selected_idx = idx;
                                }
                            }
                        });
                });

                if let Some(job) = copied_job {
                    ctx.copy_text(job);
                    self.engine
                        .push_toast(ToastKind::Success, s.copied_id.to_string());
                }
                if let Some(row) = double_clicked_row {
                    self.engine.manual_join_async(row);
                }
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_action_panel(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        snap: &UiSnapshot,
        selected_row: Option<&Robbery>,
        width: f32,
        pal: Palette,
        mode: StyleMode,
    ) {
        let s = i18n::strings(snap.lang);
        let card_r = mode.card_radius();
        let card_fill = mode.surface_fill(pal, pal.bg_card, 0.70);
        let card_stroke = if mode.frosted > 0.01 {
            Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
        } else {
            Stroke::NONE
        };

        let inner_w = width - 40.0;

        // ---- Card 1: Launch + Auto-Join ----
        Frame::NONE
            .fill(card_fill)
            .stroke(card_stroke)
            .corner_radius(CornerRadius::same(card_r.round() as u8))
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);

                let title = if snap.auto.enabled {
                    snap.auto.marker.as_str()
                } else if let Some(row) = selected_row {
                    row.name.as_str()
                } else if !self.selected_tab.is_empty() {
                    self.selected_tab.as_str()
                } else {
                    "—"
                };

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(title)
                            .font(font_medium(20.0))
                            .color(pal.text_primary),
                    );
                    if snap.auto.enabled {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            Frame::NONE
                                .fill(pal.warning_soft)
                                .corner_radius(CornerRadius::same(
                                    lerp_f32(6.0, 11.0, mode.m3) as u8,
                                ))
                                .inner_margin(Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(s.auto_on)
                                            .font(font_medium(11.5))
                                            .color(pal.warning),
                                    );
                                });
                        });
                    }
                });

                ui.add_space(6.0);

                if snap.auto.enabled {
                    let phase_text = if snap.auto.running {
                        s.phase_waiting_process
                    } else {
                        i18n::phase_label(snap.lang, &snap.auto.phase)
                    };
                    ui.label(
                        RichText::new(phase_text)
                            .font(font_sans(13.0))
                            .color(pal.text_secondary),
                    );
                } else if let Some(row) = selected_row {
                    let st = if row.status_code == 1 {
                        s.status_open
                    } else {
                        s.status_active
                    };
                    let pl = row
                        .total_players
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "—".to_string());
                    ui.label(
                        RichText::new(format!("{st} · {pl} · {}", row.opening_time))
                            .font(font_mono(12.5))
                            .color(pal.text_secondary),
                    );
                } else {
                    ui.label(
                        RichText::new(s.auto_idle_hint)
                            .font(font_sans(13.0))
                            .color(pal.text_muted),
                    );
                }

                if snap.auto.enabled && (snap.auto.running || snap.auto.remaining_secs > 0.0) {
                    ui.add_space(12.0);
                    let bar_h = lerp_f32(5.0, 7.0, mode.m3);
                    let (bar_slot, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 7.0),
                        Sense::hover(),
                    );
                    let bar_rect = Rect::from_center_size(
                        bar_slot.center(),
                        Vec2::new(bar_slot.width(), bar_h),
                    );
                    let (target_ratio, col) = if snap.auto.running {
                        (1.0_f32, pal.positive)
                    } else {
                        let p = ((snap.auto.total_wait_secs - snap.auto.remaining_secs)
                            / snap.auto.total_wait_secs.max(1.0))
                        .clamp(0.04, 1.0) as f32;
                        (p, pal.accent)
                    };
                    let smooth_ratio = ctx.animate_value_with_time(
                        Id::new("auto_progress_ratio"),
                        target_ratio,
                        0.25,
                    );
                    paint_progress_bar(ui.painter(), bar_rect, smooth_ratio, col, pal.bg_elevated);

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if snap.auto.launches > 0 {
                            ui.label(
                                RichText::new(format!("{} #{}", s.launch_num, snap.auto.launches))
                                    .font(font_mono(12.0))
                                    .color(pal.text_muted),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let right_txt = if snap.auto.running {
                                format!(
                                    "{} {}",
                                    s.elapsed_prefix,
                                    fmt_duration(snap.auto.elapsed_secs, s.sec_short)
                                )
                            } else {
                                format!(
                                    "{} {}{}",
                                    s.next_in,
                                    snap.auto.remaining_secs.ceil() as u64,
                                    s.sec_short
                                )
                            };
                            ui.label(
                                RichText::new(right_txt)
                                    .font(font_mono(12.0))
                                    .color(pal.text_secondary),
                            );
                        });
                    });
                }

                if snap.auto.enabled && !snap.auto.last_error.is_empty() {
                    ui.add_space(10.0);
                    Frame::NONE
                        .fill(pal.danger_soft)
                        .corner_radius(CornerRadius::same(lerp_f32(8.0, 14.0, mode.m3) as u8))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(&snap.auto.last_error)
                                    .font(font_sans(12.0))
                                    .color(pal.danger_text),
                            );
                        });
                }

                ui.add_space(18.0);

                // BIG PRIMARY LAUNCH BUTTON (morphs from stadium pill -> squircle on press in M3!)
                let can_join = selected_row.is_some();
                if big_action_button(
                    ui,
                    "cta_join",
                    s.launch_btn,
                    if can_join { pal.accent } else { pal.bg_elevated },
                    if can_join { pal.accent_hover } else { pal.bg_elevated },
                    if can_join { pal.accent_ink } else { pal.text_muted },
                    Color32::TRANSPARENT,
                    48.0,
                    can_join,
                    mode,
                )
                .clicked()
                    && can_join
                {
                    if let Some(row) = selected_row {
                        self.engine.manual_join_async(row.clone());
                    }
                }

                ui.add_space(8.0);

                // AUTO-JOIN BUTTON RIGHT BELOW LAUNCH (M3 Expressive tonal primaryContainer!)
                let auto_target = selected_row.map(|r| r.marker.clone()).or_else(|| {
                    if !self.selected_tab.is_empty() {
                        Some(self.selected_tab.clone())
                    } else {
                        None
                    }
                });
                let can_auto = snap.auto.enabled || auto_target.is_some();
                let (abg, ahov, afg, aborder, albl) = if snap.auto.enabled {
                    (
                        pal.danger_soft,
                        pal.danger_hover,
                        pal.danger_text,
                        pal.danger_border,
                        s.stop_auto,
                    )
                } else if can_auto {
                    let tonal_bg = lerp_color(pal.bg_elevated, pal.primary_container, mode.m3);
                    let tonal_hov = lerp_color(
                        pal.bg_hover,
                        lerp_color(pal.primary_container, pal.accent, 0.16),
                        mode.m3,
                    );
                    let tonal_fg = lerp_color(pal.text_primary, pal.on_primary_container, mode.m3);
                    let tonal_bd = lerp_color(pal.border_strong, Color32::TRANSPARENT, mode.m3);
                    (tonal_bg, tonal_hov, tonal_fg, tonal_bd, s.start_auto)
                } else {
                    (
                        pal.bg_elevated,
                        pal.bg_elevated,
                        pal.text_muted,
                        Color32::TRANSPARENT,
                        s.start_auto,
                    )
                };

                if big_action_button(
                    ui, "cta_auto", albl, abg, ahov, afg, aborder, 44.0, can_auto, mode,
                )
                .clicked()
                    && can_auto
                {
                    if snap.auto.enabled {
                        self.engine.stop_auto();
                    } else if let Some(marker) = auto_target {
                        self.engine.start_auto(marker);
                    }
                }
            });

        ui.add_space(16.0);

        // ---- Card 2: Pity + Session ----
        Frame::NONE
            .fill(card_fill)
            .stroke(card_stroke)
            .corner_radius(CornerRadius::same(card_r.round() as u8))
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_min_width(inner_w);
                ui.set_max_width(inner_w);

                ui.allocate_ui_with_layout(
                    Vec2::new(inner_w, 26.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(s.pity_title)
                                .font(font_medium(14.0))
                                .color(pal.text_primary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toggle_switch(ui, "pity_sw", snap.pity_enabled, pal, mode).clicked()
                            {
                                self.engine.set_pity(Some(!snap.pity_enabled), None);
                            }
                        });
                    },
                );

                ui.add_space(10.0);

                ui.allocate_ui_with_layout(
                    Vec2::new(inner_w, 30.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.label(
                            RichText::new(s.delay_label)
                                .font(font_sans(13.0))
                                .color(pal.text_secondary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(72.0, 30.0),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    Frame::NONE
                                        .fill(pal.bg_canvas)
                                        .corner_radius(CornerRadius::same(
                                            lerp_f32(8.0, 14.0, mode.m3).round() as u8,
                                        ))
                                        .inner_margin(Margin::symmetric(10, 0))
                                        .show(ui, |ui| {
                                            ui.allocate_ui_with_layout(
                                                Vec2::new(52.0, 30.0),
                                                Layout::left_to_right(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                    let edit = ui.add(
                                                        TextEdit::singleline(
                                                            &mut self.pity_delay_buf,
                                                        )
                                                        .desired_width(34.0)
                                                        .frame(false)
                                                        .horizontal_align(Align::RIGHT)
                                                        .font(font_mono_medium(13.0)),
                                                    );
                                                    ui.label(
                                                        RichText::new(s.sec_short)
                                                            .font(font_mono(12.0))
                                                            .color(pal.text_muted),
                                                    );
                                                    if edit.lost_focus() {
                                                        if let Ok(v) = self
                                                            .pity_delay_buf
                                                            .trim()
                                                            .parse::<u32>()
                                                        {
                                                            self.engine
                                                                .set_pity(None, Some(v as f64));
                                                        } else {
                                                            self.pity_delay_buf = format!(
                                                                "{}",
                                                                snap.pity_delay as u32
                                                            );
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                },
                            );
                        });
                    },
                );

                ui.add_space(16.0);
                paint_hsep(ui, pal.border);
                ui.add_space(12.0);

                info_row(ui, s.client_label, pal, |ui| {
                    // Inside info_row's right_to_left layout: place text first, dot second
                    // so visually [● Закрыт] aligns cleanly against the right edge.
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new(if snap.client_running {
                            s.client_running
                        } else {
                            s.client_closed
                        })
                        .font(font_medium(13.0))
                        .color(if snap.client_running {
                            pal.positive
                        } else {
                            pal.text_secondary
                        }),
                    );
                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(
                        dr.center(),
                        4.0,
                        if snap.client_running {
                            pal.positive
                        } else {
                            pal.text_muted
                        },
                    );
                });

                info_row(ui, s.launches_label, pal, |ui| {
                    ui.label(
                        RichText::new(snap.telemetry.launches.to_string())
                            .font(font_mono_medium(13.0))
                            .color(pal.text_primary),
                    );
                });

                let last_str = snap
                    .telemetry
                    .last_launch_unix
                    .and_then(|ts| Local.timestamp_opt(ts, 0).single())
                    .map(|dt| dt.format("%H:%M:%S").to_string())
                    .unwrap_or_else(|| s.never.to_string());
                info_row(ui, s.last_launch_label, pal, |ui| {
                    ui.label(
                        RichText::new(last_str)
                            .font(font_mono(13.0))
                            .color(pal.text_secondary),
                    );
                });

                ui.add_space(10.0);

                if big_action_button(
                    ui,
                    "diag_copy",
                    s.diag_button,
                    pal.bg_elevated,
                    pal.bg_hover,
                    pal.text_secondary,
                    Color32::TRANSPARENT,
                    34.0,
                    true,
                    mode,
                )
                .clicked()
                {
                    let report = platform::diagnose().join("\n");
                    ctx.copy_text(report);
                    self.engine
                        .push_toast(ToastKind::Success, s.diag_copied.to_string());
                }
            });
    }

    fn render_setup_modal(&mut self, ctx: &egui::Context, pal: Palette, mode: StyleMode) {
        let s = i18n::strings(self.setup_lang);
        let opened = *self.setup_opened_at.get_or_insert_with(Instant::now);
        let raw_t = (opened.elapsed().as_secs_f32() / 0.20).min(1.0);
        if raw_t < 1.0 {
            ctx.request_repaint();
        }
        let anim = ease_expressive_spring(raw_t, mode.m3 * 0.45);
        let _ = paint_modal_backdrop(ctx, "setup_backdrop", raw_t.min(1.0));

        let y_off = (1.0 - anim) * 14.0;
        let modal_r = mode.modal_radius();
        egui::Window::new("setup_modal")
            .order(Order::Foreground)
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::new(0.0, y_off))
            .min_width(480.0)
            .max_width(480.0)
            .frame(
                Frame::NONE
                    .fill(mode.surface_fill(pal, pal.bg_card, 0.84))
                    .stroke(Stroke::new(
                        1.0_f32,
                        mode.glass_stroke(pal, pal.border_strong),
                    ))
                    .corner_radius(CornerRadius::same(modal_r as u8))
                    .inner_margin(Margin::same(24)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("JAILSPY")
                                .font(font_display(20.0))
                                .color(pal.text_primary),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(s.setup_subtitle)
                                .font(font_sans(13.0))
                                .color(pal.text_secondary),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        if let Some(l) =
                            lang_segment(ui, "setup_lang", self.setup_lang, true, pal, mode)
                        {
                            self.setup_lang = l;
                        }
                    });
                });

                ui.add_space(16.0);

                Frame::NONE
                    .fill(pal.bg_canvas)
                    .corner_radius(CornerRadius::same(lerp_f32(12.0, 18.0, mode.m3) as u8))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for line in [s.howto_1, s.howto_2, s.howto_3] {
                            ui.label(
                                RichText::new(line)
                                    .font(font_sans(13.0))
                                    .color(pal.text_secondary),
                            );
                            ui.add_space(4.0);
                        }
                    });

                ui.add_space(16.0);
                ui.label(
                    RichText::new(s.token_label)
                        .font(font_medium(13.0))
                        .color(pal.text_primary),
                );
                ui.add_space(6.0);

                let resp = centered_password_input(
                    ui,
                    &mut self.setup_token,
                    "muffin_auth_token",
                    pal,
                    mode,
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(s.token_privacy)
                        .font(font_sans(12.0))
                        .color(pal.text_muted),
                );

                if !self.setup_error.is_empty() {
                    ui.add_space(10.0);
                    Frame::NONE
                        .fill(pal.danger_soft)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(&self.setup_error)
                                    .font(font_sans(12.0))
                                    .color(pal.danger_text),
                            );
                        });
                }

                ui.add_space(18.0);
                let submit_enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, "setup_ok", s.setup_save, 38.0, pal, mode).clicked()
                        || submit_enter
                    {
                        match self
                            .engine
                            .complete_setup(self.setup_lang, &self.setup_token)
                        {
                            Ok(()) => {
                                self.setup_token.clear();
                                self.setup_error.clear();
                                self.force_setup = false;
                                self.setup_opened_at = None;
                            }
                            Err(e) => self.setup_error = e,
                        }
                    }
                });
            });
    }

    fn render_settings_modal(&mut self, ctx: &egui::Context, pal: Palette, mode: StyleMode) {
        let open_t = ctx.animate_bool_with_time(
            Id::new("settings_modal_anim"),
            self.settings_open,
            0.22,
        );
        if open_t <= 0.01 {
            return;
        }
        let anim = spring_for_bool(open_t, self.settings_open, mode.m3 * 0.35);
        let s = i18n::strings(self.settings_lang);

        if paint_modal_backdrop(ctx, "settings_backdrop", open_t).clicked() {
            self.settings_open = false;
        }

        let y_off = (1.0 - anim) * 14.0;
        let modal_r = mode.modal_radius();
        let max_modal_h = (ctx.screen_rect().height() - 56.0).max(400.0);

        egui::Window::new("settings_modal")
            .order(Order::Foreground)
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::new(0.0, y_off))
            .min_width(516.0)
            .max_width(516.0)
            .max_height(max_modal_h)
            .frame(
                Frame::NONE
                    .fill(mode.surface_fill(pal, pal.bg_card, 0.86))
                    .stroke(Stroke::new(
                        1.0_f32,
                        mode.glass_stroke(pal, pal.border_strong),
                    ))
                    .corner_radius(CornerRadius::same(modal_r as u8))
                    .inner_margin(Margin::same(24)),
            )
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.settings_title)
                            .font(font_medium(18.0))
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close_r = ui
                            .add(
                                egui::Button::new(
                                    RichText::new("×")
                                        .font(font_sans(18.0))
                                        .color(pal.text_secondary),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
                        if close_r.clicked() {
                            self.settings_open = false;
                        }
                    });
                });

                ui.add_space(14.0);

                ScrollArea::vertical()
                    .id_salt("settings_scroll")
                    .max_height((max_modal_h - 120.0).max(260.0))
                    .show(ui, |ui| {
                        // ---- Theme swatches (2 x 3) ----
                        ui.label(
                            RichText::new(s.theme_label)
                                .font(font_medium(13.5))
                                .color(pal.text_primary),
                        );
                        ui.add_space(8.0);
                        let swatch_w = (ui.available_width() - 16.0) / 3.0;
                        for row_chunk in ThemeId::ALL.chunks(3) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                for &tid in row_chunk {
                                    let selected = self.settings_theme == tid;
                                    if theme_swatch_card(ui, tid, swatch_w, selected, pal, mode)
                                        .clicked()
                                    {
                                        self.settings_theme = tid;
                                        self.engine.set_theme(tid);
                                    }
                                }
                            });
                            ui.add_space(6.0);
                        }

                        ui.add_space(8.0);
                        paint_hsep(ui, pal.border);
                        ui.add_space(12.0);

                        // ---- Experimental UI section: Material 3 Expressive + Frosted Glass ----
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(s.experimental_label)
                                    .font(font_medium(13.5))
                                    .color(pal.text_primary),
                            );
                            ui.add_space(4.0);
                            Frame::NONE
                                .fill(pal.primary_container)
                                .corner_radius(CornerRadius::same(
                                    lerp_f32(5.0, 10.0, mode.m3) as u8,
                                ))
                                .inner_margin(Margin::symmetric(7, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Beta")
                                            .font(font_mono(10.5))
                                            .color(pal.on_primary_container),
                                    );
                                });
                        });

                        ui.add_space(8.0);

                        Frame::NONE
                            .fill(pal.bg_canvas)
                            .corner_radius(CornerRadius::same(
                                lerp_f32(12.0, 20.0, mode.m3) as u8,
                            ))
                            .inner_margin(Margin::same(14))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());

                                // Switch 1: Material 3 Expressive
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.set_max_width(ui.available_width() - 56.0);
                                        ui.label(
                                            RichText::new(s.m3_expressive_label)
                                                .font(font_medium(13.5))
                                                .color(pal.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(s.m3_expressive_desc)
                                                .font(font_sans(12.0))
                                                .color(pal.text_muted),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if toggle_switch(
                                            ui,
                                            "exp_m3_sw",
                                            self.settings_m3,
                                            pal,
                                            mode,
                                        )
                                        .clicked()
                                        {
                                            self.settings_m3 = !self.settings_m3;
                                            self.engine.set_ui_experiments(
                                                self.settings_m3,
                                                self.settings_frosted,
                                            );
                                        }
                                    });
                                });

                                // Switch 2: Frosted Glass — smooth clipped accordion slide under M3 Expressive
                                let reveal_raw = ctx.animate_bool_with_time(
                                    Id::new("frosted_sub_reveal"),
                                    self.settings_m3,
                                    0.24,
                                );
                                let reveal_t = ease_in_out_cubic(reveal_raw);
                                if reveal_t > 0.005 {
                                    let full_h = 74.0_f32;
                                    let cur_h = full_h * reveal_t;
                                    let avail_w = ui.available_width();
                                    let (sub_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(avail_w, cur_h),
                                        Sense::hover(),
                                    );
                                    let slide_y = (1.0 - reveal_t) * -10.0;
                                    let content_rect = Rect::from_min_size(
                                        Pos2::new(sub_rect.left(), sub_rect.top() + slide_y),
                                        Vec2::new(avail_w, full_h),
                                    );
                                    let fade = |c: Color32| {
                                        let a = (c.a() as f32 * reveal_t).round() as u8;
                                        let [r, g, b, _] = c.to_srgba_unmultiplied();
                                        Color32::from_rgba_unmultiplied(r, g, b, a)
                                    };
                                    let mut child_ui = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(content_rect)
                                            .layout(Layout::top_down(Align::Min)),
                                    );
                                    child_ui.set_clip_rect(sub_rect.intersect(ui.clip_rect()));
                                    child_ui.add_space(10.0);
                                    paint_hsep(&mut child_ui, fade(pal.border));
                                    child_ui.add_space(10.0);

                                    child_ui.horizontal(|ui| {
                                        let (bar_r, _) = ui.allocate_exact_size(
                                            Vec2::new(3.0, 32.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(bar_r, 1.5, fade(pal.accent));
                                        ui.add_space(6.0);

                                        ui.vertical(|ui| {
                                            ui.set_max_width(ui.available_width() - 62.0);
                                            ui.label(
                                                RichText::new(s.frosted_glass_label)
                                                    .font(font_medium(13.5))
                                                    .color(fade(pal.text_primary)),
                                            );
                                            ui.label(
                                                RichText::new(s.frosted_glass_desc)
                                                    .font(font_sans(12.0))
                                                    .color(fade(pal.text_muted)),
                                            );
                                        });
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if toggle_switch(
                                                ui,
                                                "exp_frost_sw",
                                                self.settings_frosted,
                                                pal,
                                                mode,
                                            )
                                            .clicked()
                                            {
                                                self.settings_frosted = !self.settings_frosted;
                                                self.engine.set_ui_experiments(
                                                    self.settings_m3,
                                                    self.settings_frosted,
                                                );
                                            }
                                        });
                                    });
                                }
                            });

                        ui.add_space(12.0);
                        paint_hsep(ui, pal.border);
                        ui.add_space(12.0);

                        // Language row
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(s.language_label)
                                        .font(font_medium(13.5))
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new(s.language_desc)
                                        .font(font_sans(12.0))
                                        .color(pal.text_muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(l) = lang_segment(
                                    ui,
                                    "set_lang",
                                    self.settings_lang,
                                    true,
                                    pal,
                                    mode,
                                ) {
                                    self.settings_lang = l;
                                }
                            });
                        });

                        ui.add_space(12.0);
                        paint_hsep(ui, pal.border);
                        ui.add_space(12.0);

                        // Pity delay row
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(s.pity_delay_label)
                                        .font(font_medium(13.5))
                                        .color(pal.text_primary),
                                );
                                ui.label(
                                    RichText::new(s.pity_delay_desc)
                                        .font(font_sans(12.0))
                                        .color(pal.text_muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                Frame::NONE
                                    .fill(pal.bg_canvas)
                                    .corner_radius(CornerRadius::same(
                                        lerp_f32(8.0, 14.0, mode.m3) as u8,
                                    ))
                                    .inner_margin(Margin::symmetric(10, 0))
                                    .show(ui, |ui| {
                                        ui.allocate_ui_with_layout(
                                            Vec2::new(68.0, 34.0),
                                            Layout::left_to_right(Align::Center),
                                            |ui| {
                                                ui.add(
                                                    TextEdit::singleline(
                                                        &mut self.settings_delay_buf,
                                                    )
                                                    .desired_width(48.0)
                                                    .frame(false)
                                                    .horizontal_align(Align::RIGHT)
                                                    .font(font_mono_medium(13.0)),
                                                );
                                                ui.label(
                                                    RichText::new(s.sec_short)
                                                        .font(font_mono(12.0))
                                                        .color(pal.text_muted),
                                                );
                                            },
                                        );
                                    });
                            });
                        });

                        ui.add_space(12.0);
                        paint_hsep(ui, pal.border);
                        ui.add_space(12.0);

                        ui.label(
                            RichText::new(s.replace_token_label)
                                .font(font_medium(13.5))
                                .color(pal.text_primary),
                        );
                        ui.add_space(6.0);
                        centered_password_input(
                            ui,
                            &mut self.settings_token,
                            s.replace_token_placeholder,
                            pal,
                            mode,
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(s.token_keep_hint)
                                .font(font_sans(12.0))
                                .color(pal.text_muted),
                        );

                        if !self.settings_error.is_empty() {
                            ui.add_space(10.0);
                            Frame::NONE
                                .fill(pal.danger_soft)
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(&self.settings_error)
                                            .font(font_sans(12.0))
                                            .color(pal.danger_text),
                                    );
                                });
                        }
                    });

                ui.add_space(16.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, "set_save", s.save_changes, 38.0, pal, mode).clicked() {
                        let delay = self
                            .settings_delay_buf
                            .trim()
                            .parse::<f64>()
                            .unwrap_or(210.0);
                        match self.engine.save_settings(
                            self.settings_lang,
                            self.settings_theme,
                            self.settings_m3,
                            self.settings_frosted,
                            delay,
                            &self.settings_token,
                        ) {
                            Ok(()) => {
                                self.pity_delay_buf = format!("{}", delay as u32);
                                self.settings_open = false;
                            }
                            Err(e) => self.settings_error = e,
                        }
                    }
                    if secondary_button(ui, "set_cancel", s.cancel, 38.0, pal, mode).clicked() {
                        self.settings_open = false;
                    }
                });
            });
    }

    fn render_toast(
        &mut self,
        ctx: &egui::Context,
        pal: Palette,
        mode: StyleMode,
        window_focused: bool,
    ) {
        let Some(toast) = &self.active_toast else {
            return;
        };
        let now = Instant::now();
        if now >= toast.expires_at {
            self.active_toast = None;
            return;
        }
        let enter = ease_expressive_spring(
            (now.duration_since(toast.created_at).as_secs_f32() / 0.22).min(1.0),
            mode.m3 * 0.4,
        );
        let remain = toast.expires_at.saturating_duration_since(now).as_secs_f32();
        let exit = if remain < 0.25 {
            (remain / 0.25).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let alpha = (enter.min(1.0) * exit).clamp(0.0, 1.0);
        let y_slide = (1.0 - enter) * 14.0;

        let border = match toast.kind {
            ToastKind::Success => pal.accent_border,
            ToastKind::Error => pal.danger_border,
            ToastKind::Info => mode.glass_stroke(pal, pal.border_strong),
        };
        let fg = match toast.kind {
            ToastKind::Error => pal.danger_text,
            _ => pal.text_primary,
        };
        let base_bg = mode.surface_fill(pal, pal.bg_elevated, 0.82);
        let with_alpha = |c: Color32| {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * alpha) as u8)
        };

        egui::Area::new(Id::new("toast_overlay"))
            .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-28.0, -24.0 + y_slide))
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                Frame::NONE
                    .fill(with_alpha(base_bg))
                    .stroke(Stroke::new(1.0_f32, with_alpha(border)))
                    .corner_radius(CornerRadius::same(lerp_f32(10.0, 18.0, mode.m3) as u8))
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&toast.message)
                                .font(font_sans(13.0))
                                .color(with_alpha(fg)),
                        );
                    });
            });

        if window_focused {
            if enter < 1.0 || remain < 0.3 {
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }
    }
}

impl eframe::App for JailSpyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let snap = self.engine.snapshot();
        let (window_focused, window_visible) = ctx.input(|i| {
            let vp = i.viewport();
            let focused = vp.focused.unwrap_or(true);
            let minimized = vp.minimized.unwrap_or(false);
            (focused && !minimized, !minimized)
        });

        let pal = self.update_theme_transition(ctx, snap.theme, window_visible);
        let mode = self.update_style_mode_transition(
            ctx,
            snap.m3_expressive,
            snap.m3_expressive && snap.frosted_glass,
            window_visible,
        );

        // Paint luminous ambient tonal backdrop directly into LayerId::background()
        // BEFORE TopBottomPanel & CentralPanel append to the same layer so it ALWAYS stays behind UI.
        if mode.frosted > 0.005 {
            paint_frosted_backdrop(ctx, pal, mode.frosted);
        }

        if let Some(t) = &snap.toast {
            if t.id > self.seen_toast_id {
                self.seen_toast_id = t.id;
                let now = Instant::now();
                self.active_toast = Some(ActiveToast {
                    kind: t.kind,
                    message: t.message.clone(),
                    created_at: now,
                    expires_at: now + Duration::from_secs(4),
                });
            }
        }

        let visible = self.filtered_rows(&snap);
        if visible.is_empty() {
            self.selected_idx = 0;
        } else if self.selected_idx >= visible.len() {
            self.selected_idx = visible.len() - 1;
        }

        self.handle_shortcuts(ctx, &snap, &visible);
        self.render_header(ctx, &snap, pal, mode, window_focused);
        self.render_body(ctx, &snap, &visible, pal, mode, window_focused);

        if snap.setup_required || self.force_setup {
            self.render_setup_modal(ctx, pal, mode);
        } else {
            self.render_settings_modal(ctx, pal, mode);
        }

        self.render_toast(ctx, pal, mode, window_focused);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.engine.stop();
    }
}

// ================================================== Frosted Glass & Graphics

/// Paints a deep, dark GPU-interpolated ambient tonal backdrop into `LayerId::background()`
/// before panels render so it is guaranteed to sit behind all panels, cards, and modals.
fn paint_frosted_backdrop(ctx: &egui::Context, pal: Palette, intensity: f32) {
    let rect = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());

    // Deepened dark base canvas so Frosted Glass stays rich and low-glare
    let deep_base = Color32::from_rgb(
        (pal.bg_canvas.r() as f32 * 0.62).round() as u8,
        (pal.bg_canvas.g() as f32 * 0.62).round() as u8,
        (pal.bg_canvas.b() as f32 * 0.62).round() as u8,
    );
    let canvas = lerp_color(pal.bg_canvas, deep_base, intensity);
    p.rect_filled(rect, 0.0, canvas);

    // Subtle vertical tonal gradient wash (top primary tint -> dark canvas)
    let top_a = (36.0 * intensity).round() as u8;
    let mid_y = rect.top() + rect.height() * 0.38;
    let top_col = Color32::from_rgba_unmultiplied(
        pal.ambient_top.r(),
        pal.ambient_top.g(),
        pal.ambient_top.b(),
        top_a,
    );
    let clear = Color32::from_rgba_unmultiplied(
        pal.ambient_top.r(),
        pal.ambient_top.g(),
        pal.ambient_top.b(),
        0,
    );
    let mut grad = Mesh::default();
    let v0 = grad.vertices.len() as u32;
    grad.colored_vertex(Pos2::new(rect.left(), rect.top()), top_col);
    grad.colored_vertex(Pos2::new(rect.right(), rect.top()), top_col);
    grad.colored_vertex(Pos2::new(rect.right(), mid_y), clear);
    grad.colored_vertex(Pos2::new(rect.left(), mid_y), clear);
    grad.add_triangle(v0, v0 + 1, v0 + 2);
    grad.add_triangle(v0, v0 + 2, v0 + 3);
    p.add(egui::Shape::mesh(grad));

    // Two restrained atmospheric washes for quiet glass depth without washing out darkness
    paint_radial_wash(
        &p,
        Pos2::new(rect.left() + rect.width() * 0.16, rect.top() + rect.height() * 0.12),
        rect.width() * 0.40,
        pal.ambient_top,
        (30.0 * intensity).round() as u8,
    );
    paint_radial_wash(
        &p,
        Pos2::new(rect.left() + rect.width() * 0.86, rect.top() + rect.height() * 0.84),
        rect.width() * 0.42,
        pal.ambient_secondary,
        (26.0 * intensity).round() as u8,
    );
}

fn paint_radial_wash(
    p: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: Color32,
    center_alpha: u8,
) {
    if center_alpha == 0 || radius <= 1.0 {
        return;
    }
    let segs = 32usize;
    let mut mesh = Mesh::default();
    let c_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), center_alpha);
    let edge_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
    mesh.colored_vertex(center, c_col);
    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        mesh.colored_vertex(
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius),
            edge_col,
        );
    }
    for i in 1..=segs as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    p.add(egui::Shape::mesh(mesh));
}

// =========================================================== Clean UI widgets

fn normalize_ru_key(ch: char) -> char {
    let low = ch.to_lowercase().next().unwrap_or(ch);
    const RU: &str = "йцукенгшщзхъфывапролджэячсмитьбю.";
    const EN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,./";
    RU.chars()
        .zip(EN.chars())
        .find(|(r, _)| *r == low)
        .map(|(_, e)| e)
        .unwrap_or(low)
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars || max_chars <= 1 {
        return s.to_string();
    }
    let prefix: String = s.chars().take(max_chars - 1).collect();
    format!("{prefix}…")
}

fn fmt_duration(secs: u64, sec_short: &str) -> String {
    let m = secs / 60;
    let rem = secs % 60;
    if m > 0 {
        format!("{m}m {rem:02}{sec_short}")
    } else {
        format!("{rem}{sec_short}")
    }
}

fn paint_modal_backdrop(ctx: &egui::Context, id_key: &str, anim: f32) -> egui::Response {
    let screen = ctx.screen_rect();
    let alpha = (185.0 * anim).round() as u8;
    let mut clicked_resp = None;
    egui::Area::new(Id::new(id_key))
        .fixed_pos(screen.min)
        .order(Order::Middle)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(6, 7, 9, alpha),
            );
            clicked_resp = Some(resp);
        });
    clicked_resp.unwrap()
}

fn paint_hsep(ui: &mut egui::Ui, border: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.left()..=rect.right(),
        rect.center().y,
        Stroke::new(1.0_f32, border),
    );
}

fn paint_search_icon(p: &egui::Painter, c: Pos2, col: Color32) {
    let st = Stroke::new(1.5_f32, col);
    p.circle_stroke(Pos2::new(c.x - 1.5, c.y - 1.5), 4.5, st);
    p.line_segment(
        [Pos2::new(c.x + 1.8, c.y + 1.8), Pos2::new(c.x + 5.2, c.y + 5.2)],
        st,
    );
}

fn paint_refresh_icon(p: &egui::Painter, c: Pos2, col: Color32, angle_offset: f32) {
    let st = Stroke::new(1.5_f32, col);
    let r = 5.6_f32;
    let segs = 18;
    let start_a = -0.8_f32 + angle_offset;
    let end_a = start_a + 4.7_f32;
    let pts: Vec<Pos2> = (0..=segs)
        .map(|i| {
            let a = start_a + (end_a - start_a) * (i as f32 / segs as f32);
            Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r)
        })
        .collect();
    p.add(egui::Shape::line(pts, st));

    let tip = Pos2::new(c.x + end_a.cos() * r, c.y + end_a.sin() * r);
    let tx = -end_a.sin();
    let ty = end_a.cos();
    let nx = end_a.cos();
    let ny = end_a.sin();
    let back = 3.2_f32;
    let wing = 2.6_f32;
    let p1 = Pos2::new(tip.x - tx * back + nx * wing, tip.y - ty * back + ny * wing);
    let p2 = Pos2::new(tip.x - tx * back - nx * wing, tip.y - ty * back - ny * wing);
    p.line_segment([tip, p1], st);
    p.line_segment([tip, p2], st);
}

fn paint_gear_icon(p: &egui::Painter, c: Pos2, col: Color32, rot: f32) {
    let st = Stroke::new(1.5_f32, col);
    p.circle_stroke(c, 2.4, st);
    p.circle_stroke(c, 5.5, st);
    for i in 0..8 {
        let a = rot + (i as f32) * std::f32::consts::FRAC_PI_4;
        p.line_segment(
            [
                Pos2::new(c.x + a.cos() * 5.5, c.y + a.sin() * 5.5),
                Pos2::new(c.x + a.cos() * 7.3, c.y + a.sin() * 7.3),
            ],
            st,
        );
    }
}

fn paint_copy_icon(p: &egui::Painter, c: Pos2, col: Color32, bg: Color32) {
    let st = Stroke::new(1.3_f32, col);
    let back = Rect::from_min_size(Pos2::new(c.x - 5.0, c.y - 5.0), Vec2::splat(7.5));
    let front = Rect::from_min_size(Pos2::new(c.x - 2.0, c.y - 2.0), Vec2::splat(7.5));
    p.rect_stroke(back, 1.5, st, StrokeKind::Inside);
    p.rect_filled(front, 1.5, bg);
    p.rect_stroke(front, 1.5, st, StrokeKind::Inside);
}

fn paint_progress_bar(p: &egui::Painter, rect: Rect, ratio: f32, fill: Color32, track: Color32) {
    let r = rect.height() * 0.5;
    p.rect_filled(rect, r, track);
    if ratio > 0.0 {
        let w = (rect.width() * ratio.clamp(0.0, 1.0)).max(rect.height());
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(w, rect.height())),
            r,
            fill,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn status_pill_34(
    ui: &mut egui::Ui,
    dot_col: Color32,
    label: &str,
    count: usize,
    pulse_live: bool,
    pulse_phase: f32,
    pal: Palette,
    mode: StyleMode,
) {
    let galley_lbl = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_medium(12.5), pal.text_primary);
    let galley_cnt = ui
        .painter()
        .layout_no_wrap(count.to_string(), font_mono(12.0), pal.text_muted);

    let pad_x = 12.0_f32;
    let dot_d = 10.0_f32;
    let gap = 7.0_f32;
    let total_w = pad_x + dot_d + gap + galley_lbl.size().x + gap + galley_cnt.size().x + pad_x;

    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 34.0), Sense::hover());
    let r = lerp_f32(8.0, 17.0, mode.m3);
    let fill = mode.surface_fill(pal, pal.bg_card, 0.68);
    let stroke = if mode.frosted > 0.01 {
        Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
    } else {
        Stroke::NONE
    };
    let p = ui.painter();
    p.rect(rect, r, fill, stroke, StrokeKind::Inside);

    let cy = rect.center().y;
    let dot_center = Pos2::new(rect.left() + pad_x + dot_d * 0.5, cy);
    if pulse_live && pulse_phase < 0.65 {
        let pr = ease_out_cubic(pulse_phase / 0.65);
        let ring_r = 4.0 + pr * 5.0;
        let ring_a = ((1.0 - pr) * 110.0).round() as u8;
        p.circle_stroke(
            dot_center,
            ring_r,
            Stroke::new(
                1.2_f32,
                Color32::from_rgba_unmultiplied(dot_col.r(), dot_col.g(), dot_col.b(), ring_a),
            ),
        );
    }
    p.circle_filled(dot_center, 4.0, dot_col);

    let lbl_x = rect.left() + pad_x + dot_d + gap;
    p.galley(
        Pos2::new(lbl_x, cy - galley_lbl.size().y * 0.5),
        galley_lbl.clone(),
        Color32::WHITE,
    );
    let cnt_x = lbl_x + galley_lbl.size().x + gap;
    p.galley(
        Pos2::new(cnt_x, cy - galley_cnt.size().y * 0.5),
        galley_cnt,
        Color32::WHITE,
    );
}

fn header_icon_btn(
    ui: &mut egui::Ui,
    id_key: &str,
    tooltip: &str,
    pal: Palette,
    mode: StyleMode,
    draw: impl FnOnce(&egui::Painter, Rect, Color32),
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(id_key), resp.hovered(), 0.13);
    let pressed = resp.is_pointer_button_down_on();
    let draw_rect = if pressed { rect.shrink(1.0) } else { rect };
    let base_bg = mode.surface_fill(pal, pal.bg_card, 0.68);
    let bg = lerp_color(base_bg, pal.bg_elevated, hov_t);
    let fg = lerp_color(pal.text_secondary, pal.text_primary, hov_t);
    let r = mode.cta_radius(34.0, pressed);
    let stroke = if mode.frosted > 0.01 {
        Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
    } else {
        Stroke::NONE
    };
    ui.painter()
        .rect(draw_rect, r, bg, stroke, StrokeKind::Inside);
    draw(ui.painter(), draw_rect, fg);
    resp.on_hover_text(tooltip)
}

fn header_theme_btn(
    ui: &mut egui::Ui,
    current: ThemeId,
    pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new("hdr_theme_btn"), resp.hovered(), 0.14);
    let base_bg = mode.surface_fill(pal, pal.bg_card, 0.68);
    let bg = lerp_color(base_bg, pal.bg_elevated, hov_t);
    let r = mode.cta_radius(34.0, resp.is_pointer_button_down_on());
    let stroke = if mode.frosted > 0.01 {
        Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
    } else {
        Stroke::NONE
    };
    let p = ui.painter();
    p.rect(rect, r, bg, stroke, StrokeKind::Inside);
    p.circle_stroke(
        rect.center(),
        6.5 + hov_t * 0.6,
        Stroke::new(1.5_f32, lerp_color(pal.border_strong, pal.accent, hov_t)),
    );
    p.circle_filled(rect.center(), 4.0 + hov_t * 0.8, pal.accent);
    resp.on_hover_text(current.label())
}

fn server_tab(
    ui: &mut egui::Ui,
    label: &str,
    count: usize,
    active: bool,
    auto_locked: bool,
    pal: Palette,
    mode: StyleMode,
) -> (Rect, egui::Response) {
    let id = ui.id().with(("tab", label));
    let active_lbl_col = lerp_color(pal.text_primary, pal.on_primary_container, mode.m3);
    let galley_lbl = ui.painter().layout_no_wrap(
        label.to_string(),
        font_medium(13.0),
        if auto_locked {
            pal.warning
        } else if active {
            active_lbl_col
        } else {
            pal.text_secondary
        },
    );
    let galley_cnt = ui.painter().layout_no_wrap(
        count.to_string(),
        font_mono(11.5),
        if active {
            lerp_color(pal.text_secondary, pal.on_primary_container, mode.m3 * 0.6)
        } else {
            pal.text_muted
        },
    );
    let w = 24.0 + galley_lbl.size().x + 6.0 + galley_cnt.size().x;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

    let hov_t = ui
        .ctx()
        .animate_bool_with_time(id, resp.hovered() && !active, 0.13);
    let active_bg = lerp_color(pal.bg_card, pal.primary_container, mode.m3);
    let fill = if active {
        active_bg
    } else {
        lerp_color(Color32::TRANSPARENT, pal.bg_elevated, hov_t)
    };
    let r = lerp_f32(9.0, 17.0, mode.m3);
    let p = ui.painter();
    if fill.a() > 0 {
        p.rect_filled(rect, r, fill);
    }
    let lbl_y = rect.center().y - galley_lbl.size().y * 0.5;
    let cnt_y = rect.center().y - galley_cnt.size().y * 0.5;
    p.galley(Pos2::new(rect.left() + 12.0, lbl_y), galley_lbl, Color32::WHITE);
    p.galley(
        Pos2::new(rect.right() - 12.0 - galley_cnt.size().x, cnt_y),
        galley_cnt,
        Color32::WHITE,
    );
    (rect, resp)
}

fn filter_pill_34(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    active: bool,
    pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_medium(12.5), Color32::WHITE);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 24.0, 34.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

    let act_t = ui
        .ctx()
        .animate_bool_with_time(Id::new((id_key, "act")), active, 0.15);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new((id_key, "hov")), resp.hovered() && !active, 0.12);
    let inactive_bg = lerp_color(pal.bg_elevated, pal.bg_hover, hov_t);
    let target_active_bg = lerp_color(pal.accent_soft, pal.primary_container, mode.m3);
    let target_active_fg = lerp_color(pal.accent, pal.on_primary_container, mode.m3);
    let bg = lerp_color(inactive_bg, target_active_bg, act_t);
    let fg = lerp_color(pal.text_secondary, target_active_fg, act_t);
    let pressed = resp.is_pointer_button_down_on();
    let draw_rect = if pressed { rect.shrink(1.0) } else { rect };
    let r = mode.cta_radius(34.0, pressed);

    let p = ui.painter();
    p.rect_filled(draw_rect, r, bg);
    p.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(12.5),
        fg,
    );
    resp
}

#[allow(clippy::too_many_arguments)]
fn big_action_button(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    border: Color32,
    height: f32,
    enabled: bool,
    mode: StyleMode,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), height),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let resp = if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    };
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(id_key), enabled && resp.hovered(), 0.13);
    let pressed = enabled && resp.is_pointer_button_down_on();
    let fill = lerp_color(bg, hover_bg, hov_t);
    let draw_rect = if pressed { rect.shrink(1.3) } else { rect };
    let radius = mode.cta_radius(height, pressed);
    let p = ui.painter();
    let stroke = if border == Color32::TRANSPARENT {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, border)
    };
    p.rect(draw_rect, radius, fill, stroke, StrokeKind::Inside);
    p.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(14.0),
        fg,
    );
    resp
}

fn toggle_switch(
    ui: &mut egui::Ui,
    id_key: &str,
    checked: bool,
    pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    // Fixed outer allocation prevents row jitter while M3 morphs the visual track size
    let (slot, resp) = ui.allocate_exact_size(Vec2::new(46.0, 26.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let w = lerp_f32(40.0, 46.0, mode.m3);
    let h = lerp_f32(22.0, 26.0, mode.m3);
    let rect = Rect::from_center_size(slot.center(), Vec2::new(w, h));
    let raw = ui
        .ctx()
        .animate_bool_with_time(Id::new(id_key), checked, 0.20);
    let t = spring_for_bool(raw, checked, mode.m3 * 0.28);
    let bg = lerp_color(pal.bg_elevated, pal.accent, raw);
    let thumb_col = lerp_color(pal.text_secondary, pal.accent_ink, raw);
    let base_r = h * 0.5 - 3.5;
    let thumb_r = lerp_f32(
        base_r * 0.80,
        base_r * 1.04,
        raw * mode.m3 + (1.0 - mode.m3) * 0.72,
    );
    let travel = (rect.width() - h).max(1.0);
    let tx = (rect.left() + h * 0.5) + travel * t;
    let p = ui.painter();
    p.rect_filled(rect, h * 0.5, bg);
    p.circle_filled(Pos2::new(tx, rect.center().y), thumb_r, thumb_col);
    resp
}

fn info_row(
    ui: &mut egui::Ui,
    label: &str,
    pal: Palette,
    value_ui: impl FnOnce(&mut egui::Ui),
) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 28.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.label(
                RichText::new(label)
                    .font(font_sans(13.0))
                    .color(pal.text_secondary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), value_ui);
        },
    );
}

fn lang_segment(
    ui: &mut egui::Ui,
    id_key: &str,
    current: Lang,
    long_labels: bool,
    pal: Palette,
    mode: StyleMode,
) -> Option<Lang> {
    let mut picked = None;
    let item_w = if long_labels { 74.0 } else { 34.0 };
    let gap = 2.0_f32;
    let inner_w = item_w * 2.0 + gap;

    let raw = ui.ctx().animate_bool_with_time(
        Id::new((id_key, "slide")),
        current == Lang::En,
        0.20,
    );
    let slide_t = spring_for_bool(raw, current == Lang::En, mode.m3 * 0.28).clamp(-0.04, 1.04);
    let outer_r = lerp_f32(8.0, 17.0, mode.m3) as u8;
    let inner_r = lerp_f32(6.0, 14.0, mode.m3);

    Frame::NONE
        .fill(mode.surface_fill(pal, pal.bg_card, 0.68))
        .stroke(if mode.frosted > 0.01 {
            Stroke::new(1.0_f32, mode.glass_stroke(pal, Color32::TRANSPARENT))
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::same(outer_r))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, 28.0), Sense::hover());

            let pill_x = outer_rect.left() + slide_t * (item_w + gap);
            let pill_rect =
                Rect::from_min_size(Pos2::new(pill_x, outer_rect.top()), Vec2::new(item_w, 28.0));
            let pill_bg = lerp_color(pal.bg_elevated, pal.primary_container, mode.m3);
            ui.painter().rect_filled(pill_rect, inner_r, pill_bg);

            let items = [(Lang::Ru, "RU", "Русский"), (Lang::En, "EN", "English")];
            for (idx, (lang, short, long)) in items.iter().enumerate() {
                let r = Rect::from_min_size(
                    Pos2::new(
                        outer_rect.left() + (idx as f32) * (item_w + gap),
                        outer_rect.top(),
                    ),
                    Vec2::new(item_w, 28.0),
                );
                let resp = ui
                    .interact(r, Id::new((id_key, idx)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let active_mix = if idx == 0 { 1.0 - raw } else { raw };
                let active_fg = lerp_color(pal.text_primary, pal.on_primary_container, mode.m3);
                let fg = lerp_color(pal.text_muted, active_fg, active_mix);
                let text = if long_labels { *long } else { *short };
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    text,
                    font_medium(12.0),
                    fg,
                );
                if resp.clicked() && current != *lang {
                    picked = Some(*lang);
                }
            }
        });
    picked
}

fn theme_swatch_card(
    ui: &mut egui::Ui,
    tid: ThemeId,
    width: f32,
    selected: bool,
    current_pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    let tp = tid.palette();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(("theme_sw", tid.code())), resp.hovered(), 0.14);
    let sel_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(("theme_sel", tid.code())), selected, 0.16);

    let bg = lerp_color(
        lerp_color(current_pal.bg_canvas, current_pal.bg_selected, sel_t),
        current_pal.bg_elevated,
        hov_t * (1.0 - sel_t * 0.5),
    );
    let border = lerp_color(
        lerp_color(current_pal.border, current_pal.border_strong, hov_t),
        current_pal.accent,
        sel_t,
    );
    let draw_rect = if resp.is_pointer_button_down_on() {
        rect.shrink(0.8)
    } else {
        rect
    };
    let r = lerp_f32(10.0, 16.0, mode.m3);

    let p = ui.painter();
    p.rect(
        draw_rect,
        r,
        bg,
        Stroke::new(1.0_f32 + sel_t * 0.6, border),
        StrokeKind::Inside,
    );

    let cy = draw_rect.center().y;
    p.circle_filled(Pos2::new(draw_rect.left() + 16.0, cy), 5.0, tp.bg_canvas);
    p.circle_stroke(
        Pos2::new(draw_rect.left() + 16.0, cy),
        5.0,
        Stroke::new(1.0_f32, tp.border_strong),
    );
    p.circle_filled(
        Pos2::new(draw_rect.left() + 26.0, cy),
        4.8 + hov_t * 1.1,
        tp.accent,
    );
    p.text(
        Pos2::new(draw_rect.left() + 38.0, cy),
        egui::Align2::LEFT_CENTER,
        tid.label(),
        font_medium(12.5),
        lerp_color(
            current_pal.text_secondary,
            current_pal.text_primary,
            sel_t.max(hov_t),
        ),
    );
    resp
}

fn centered_password_input(
    ui: &mut egui::Ui,
    buf: &mut String,
    hint: &str,
    pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    let mut inner_resp = None;
    Frame::NONE
        .fill(pal.bg_canvas)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .corner_radius(CornerRadius::same(lerp_f32(10.0, 16.0, mode.m3) as u8))
        .inner_margin(Margin::symmetric(12, 0))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), 40.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let r = ui.add(
                        TextEdit::singleline(buf)
                            .desired_width(ui.available_width())
                            .frame(false)
                            .password(true)
                            .hint_text(RichText::new(hint).color(pal.text_muted))
                            .font(font_mono(13.0)),
                    );
                    inner_resp = Some(r);
                },
            );
        });
    inner_resp.unwrap()
}

fn primary_button(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    height: f32,
    pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_medium(13.5), pal.accent_ink);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 32.0, height), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(id_key), resp.hovered(), 0.13);
    let pressed = resp.is_pointer_button_down_on();
    let fill = lerp_color(pal.accent, pal.accent_hover, hov_t);
    let draw_rect = if pressed { rect.shrink(1.0) } else { rect };
    let r = mode.cta_radius(height, pressed);
    ui.painter().rect_filled(draw_rect, r, fill);
    ui.painter().text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(13.5),
        pal.accent_ink,
    );
    resp
}

fn secondary_button(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    height: f32,
    pal: Palette,
    mode: StyleMode,
) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_medium(13.0), pal.text_primary);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 28.0, height), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(id_key), resp.hovered(), 0.13);
    let pressed = resp.is_pointer_button_down_on();
    let fill = lerp_color(pal.bg_elevated, pal.bg_hover, hov_t);
    let draw_rect = if pressed { rect.shrink(1.0) } else { rect };
    let r = mode.cta_radius(height, pressed);
    ui.painter().rect_filled(draw_rect, r, fill);
    ui.painter().text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(13.0),
        pal.text_primary,
    );
    resp
}
