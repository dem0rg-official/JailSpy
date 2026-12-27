use crate::engine::{JailSpyEngine, UiSnapshot};
use crate::i18n::{self, Lang};
use crate::models::{Robbery, ToastKind, APP_VERSION};
use crate::platform;
use crate::theme::{ease_out_cubic, lerp_color, Palette, ThemeId};
use chrono::{Local, TimeZone};
use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Id, Key, Layout, Margin, Order, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    TextEdit, Vec2, Visuals,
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

    // Settings modal (animated open & close)
    settings_open: bool,
    settings_lang: Lang,
    settings_theme: ThemeId,
    settings_delay_buf: String,
    settings_token: String,
    settings_error: String,

    // Smooth micro-animation state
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
        Self {
            engine,
            theme_from: pal,
            theme_to_id: snap.theme,
            theme_current: pal,
            theme_anim_start: None,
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

    fn update_theme_transition(&mut self, ctx: &egui::Context, target: ThemeId, visible_window: bool) -> Palette {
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

    fn open_settings(&mut self, snap: &UiSnapshot) {
        self.settings_lang = snap.lang;
        self.settings_theme = snap.theme;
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
        window_focused: bool,
    ) {
        let s = i18n::strings(snap.lang);
        if snap.refreshing && window_focused {
            let dt = ctx.input(|i| i.stable_dt).min(0.05);
            self.refresh_spin_angle = (self.refresh_spin_angle + dt * 6.0) % std::f32::consts::TAU;
            ctx.request_repaint();
        } else if self.refresh_spin_angle.abs() > 0.01 {
            // Smoothly finish the current rotation instead of snapping
            let dt = ctx.input(|i| i.stable_dt).min(0.05);
            self.refresh_spin_angle += dt * 7.5;
            if self.refresh_spin_angle >= std::f32::consts::TAU {
                self.refresh_spin_angle = 0.0;
            } else if window_focused {
                ctx.request_repaint();
            }
        }

        // Subtle live radar breathing pulse (only animated while focused!)
        let pulse_phase = if snap.connected && window_focused {
            ctx.request_repaint_after(Duration::from_millis(33));
            (self.app_started_at.elapsed().as_secs_f32() % 2.8) / 2.8
        } else {
            0.0
        };

        egui::TopBottomPanel::top("app_header")
            .frame(Frame::NONE.fill(pal.bg_canvas).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 22,
                bottom: 10,
            }))
            .show(ctx, |ui| {
                // Row 1: Bold wide JAILSPY + uniformly aligned 34px right controls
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

                            // Settings gear button (smoothly rotates +35 deg on hover!)
                            let gear_hov = ctx.animate_bool_with_time(
                                Id::new("hdr_gear_rot"),
                                self.settings_open
                                    || ctx.memory(|m| {
                                        m.data.get_temp::<bool>(Id::new("hdr_settings_h")).unwrap_or(false)
                                    }),
                                0.18,
                            );
                            let gear_resp = header_icon_btn(
                                ui,
                                "hdr_settings",
                                s.kb_settings,
                                pal,
                                |p, r, col| {
                                    paint_gear_icon(p, r.center(), col, ease_out_cubic(gear_hov) * 0.65);
                                },
                            );
                            ctx.memory_mut(|m| {
                                m.data.insert_temp(Id::new("hdr_settings_h"), gear_resp.hovered());
                            });
                            if gear_resp.clicked() {
                                self.open_settings(snap);
                            }

                            // Refresh button (spins smoothly while refreshing)
                            let spin = self.refresh_spin_angle;
                            let is_ref = snap.refreshing;
                            if header_icon_btn(ui, "hdr_refresh", s.kb_refresh, pal, |p, r, col| {
                                paint_refresh_icon(
                                    p,
                                    r.center(),
                                    if is_ref { pal.accent } else { col },
                                    spin,
                                );
                            })
                            .clicked()
                            {
                                self.engine.trigger_refresh();
                            }

                            // Quick theme cycle button (live accent dot scales smoothly on hover)
                            if header_theme_btn(ui, snap.theme, pal).clicked() {
                                let idx = ThemeId::ALL
                                    .iter()
                                    .position(|t| *t == snap.theme)
                                    .unwrap_or(0);
                                let next = ThemeId::ALL[(idx + 1) % ThemeId::ALL.len()];
                                self.engine.set_theme(next);
                            }

                            // Sliding language toggle (RU | EN, exact 34px tall)
                            if let Some(new_lang) =
                                lang_segment(ui, "hdr_lang", snap.lang, false, pal)
                            {
                                self.engine.set_language(new_lang);
                            }

                            // Live status pill (exact 34px tall, LTR: ● В сети  1243)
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
                            );
                        });
                    },
                );

                ui.add_space(16.0);

                // Row 2: Robbery server tabs with smoothly gliding underline
                let mut counts: HashMap<&str, usize> = HashMap::new();
                for r in &snap.rows {
                    *counts.entry(r.marker.as_str()).or_insert(0) += 1;
                }
                let mut markers: Vec<(&str, usize)> = counts.into_iter().collect();
                markers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

                ScrollArea::horizontal()
                    .id_salt("robbery_tabs")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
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
                                let (rect, resp) =
                                    server_tab(ui, marker, *cnt, active, auto_locked, pal);
                                if active {
                                    active_rect = Some((
                                        rect,
                                        if auto_locked { pal.warning } else { pal.accent },
                                    ));
                                }
                                if resp.clicked() {
                                    self.switch_tab((*marker).to_string());
                                }
                            }
                        });

                        if let Some((target, col)) = active_rect {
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
                            ui.painter().rect_filled(bar, 1.0, col);
                        }
                    });
            });
    }

    fn render_body(
        &mut self,
        ctx: &egui::Context,
        snap: &UiSnapshot,
        visible: &[&Robbery],
        pal: Palette,
        window_focused: bool,
    ) {
        let s = i18n::strings(snap.lang);
        let selected_row = visible.get(self.selected_idx).copied();

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(pal.bg_canvas).inner_margin(Margin {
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
                        .corner_radius(CornerRadius::same(12))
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
                                    if secondary_button(ui, "fix_tok", s.update_token, 30.0, pal)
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
                                window_focused,
                            );
                        },
                    );

                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, total_h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.render_action_panel(ctx, ui, snap, selected_row, right_w, pal);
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
        window_focused: bool,
    ) {
        let s = i18n::strings(snap.lang);

        // Smooth subtle list entrance offset when switching robbery tabs
        let tab_raw = (self.tab_switched_at.elapsed().as_secs_f32() / 0.16).clamp(0.0, 1.0);
        if tab_raw < 1.0 && window_focused {
            ctx.request_repaint();
        }
        let tab_ease = ease_out_cubic(tab_raw);
        let tab_y_nudge = (1.0 - tab_ease) * 6.0;

        Frame::NONE
            .fill(pal.bg_card)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(width - 32.0, height - 32.0));
                ui.set_max_size(Vec2::new(width - 32.0, height - 32.0));

                // Uniform 34px filter toolbar
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 34.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        // Search box (exact 34px tall)
                        Frame::NONE
                            .fill(pal.bg_canvas)
                            .corner_radius(CornerRadius::same(10))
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

                            // Max players pill (exact 34px tall)
                            let max_on = snap.filters.player_count;
                            let max_t = ctx.animate_bool_with_time(
                                Id::new("pill_max_anim"),
                                max_on,
                                0.14,
                            );
                            let max_bg = lerp_color(pal.bg_elevated, pal.accent_soft, max_t);
                            let max_fg = lerp_color(pal.text_secondary, pal.accent, max_t);

                            Frame::NONE
                                .fill(max_bg)
                                .corner_radius(CornerRadius::same(10))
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
                            if secondary_button(ui, "reset_f", s.clear_filters, 34.0, pal).clicked()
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
                            let press_shrink = if resp.is_pointer_button_down_on() { 0.8 } else { 0.0 };

                            let base = lerp_color(pal.bg_card, pal.bg_elevated, hover_t);
                            let fill = lerp_color(base, pal.bg_selected, sel_t);
                            let draw_rect = rect.shrink(press_shrink);
                            let p = ui.painter();
                            p.rect_filled(draw_rect, 10.0, fill);

                            if sel_t > 0.02 {
                                let bar_col = if is_auto_current {
                                    pal.warning
                                } else {
                                    pal.accent
                                };
                                let max_h = draw_rect.height() - 18.0;
                                let h = max_h * ease_out_cubic(sel_t);
                                let bar = Rect::from_center_size(
                                    Pos2::new(draw_rect.left() + 5.5, draw_rect.center().y),
                                    Vec2::new(3.0, h),
                                );
                                p.rect_filled(bar, 1.5, bar_col);
                            }

                            let cy = draw_rect.center().y;
                            let x_nudge = (hover_t.max(sel_t)) * 3.0;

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
                                        fill,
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
                                p.rect_filled(badge_rect, 6.0, pal.danger_soft);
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

    fn render_action_panel(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        snap: &UiSnapshot,
        selected_row: Option<&Robbery>,
        width: f32,
        pal: Palette,
    ) {
        let s = i18n::strings(snap.lang);

        // ---- Card 1: Launch + Auto-Join ----
        Frame::NONE
            .fill(pal.bg_card)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_width(width - 40.0);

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
                                .corner_radius(CornerRadius::same(6))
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
                    let (bar_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 5.0),
                        Sense::hover(),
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
                        .corner_radius(CornerRadius::same(8))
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

                // BIG PRIMARY LAUNCH BUTTON
                let can_join = selected_row.is_some();
                if big_action_button(
                    ui,
                    "cta_join",
                    s.launch_btn,
                    if can_join { pal.accent } else { pal.bg_elevated },
                    if can_join { pal.accent_hover } else { pal.bg_elevated },
                    if can_join { pal.accent_ink } else { pal.text_muted },
                    Color32::TRANSPARENT,
                    46.0,
                    can_join,
                )
                .clicked()
                    && can_join
                {
                    if let Some(row) = selected_row {
                        self.engine.manual_join_async(row.clone());
                    }
                }

                ui.add_space(8.0);

                // AUTO-JOIN BUTTON RIGHT BELOW LAUNCH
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
                    (
                        pal.bg_elevated,
                        pal.bg_hover,
                        pal.text_primary,
                        pal.border_strong,
                        s.start_auto,
                    )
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
                    ui, "cta_auto", albl, abg, ahov, afg, aborder, 42.0, can_auto,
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
            .fill(pal.bg_card)
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                ui.set_width(width - 40.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.pity_title)
                            .font(font_medium(14.0))
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if toggle_switch(ui, "pity_sw", snap.pity_enabled, pal).clicked() {
                            self.engine.set_pity(Some(!snap.pity_enabled), None);
                        }
                    });
                });

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.delay_label)
                            .font(font_sans(13.0))
                            .color(pal.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        Frame::NONE
                            .fill(pal.bg_canvas)
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 0))
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(62.0, 30.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        let edit = ui.add(
                                            TextEdit::singleline(&mut self.pity_delay_buf)
                                                .desired_width(44.0)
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
                                            if let Ok(v) = self.pity_delay_buf.trim().parse::<u32>()
                                            {
                                                self.engine.set_pity(None, Some(v as f64));
                                            } else {
                                                self.pity_delay_buf =
                                                    format!("{}", snap.pity_delay as u32);
                                            }
                                        }
                                    },
                                );
                            });
                    });
                });

                ui.add_space(16.0);
                paint_hsep(ui, pal.border);
                ui.add_space(12.0);

                // Fixed LTR inside client status so dot is on the LEFT: ● Закрыт
                info_row(ui, s.client_label, pal, |ui| {
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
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
                    });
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

    fn render_setup_modal(&mut self, ctx: &egui::Context, pal: Palette) {
        let s = i18n::strings(self.setup_lang);
        let opened = *self.setup_opened_at.get_or_insert_with(Instant::now);
        let raw_t = (opened.elapsed().as_secs_f32() / 0.18).min(1.0);
        if raw_t < 1.0 {
            ctx.request_repaint();
        }
        let anim = ease_out_cubic(raw_t);
        let _ = paint_modal_backdrop(ctx, "setup_backdrop", anim);

        let y_off = (1.0 - anim) * 14.0;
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
                    .fill(pal.bg_card)
                    .stroke(Stroke::new(1.0_f32, pal.border_strong))
                    .corner_radius(CornerRadius::same(16))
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
                        if let Some(l) = lang_segment(ui, "setup_lang", self.setup_lang, true, pal)
                        {
                            self.setup_lang = l;
                        }
                    });
                });

                ui.add_space(16.0);

                Frame::NONE
                    .fill(pal.bg_canvas)
                    .corner_radius(CornerRadius::same(12))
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
                    if primary_button(ui, "setup_ok", s.setup_save, 38.0, pal).clicked()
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

    fn render_settings_modal(&mut self, ctx: &egui::Context, pal: Palette) {
        let open_t = ctx.animate_bool_with_time(
            Id::new("settings_modal_anim"),
            self.settings_open,
            0.18,
        );
        if open_t <= 0.01 {
            return;
        }
        let anim = ease_out_cubic(open_t);
        let s = i18n::strings(self.settings_lang);

        // Backdrop on Order::Middle; clicking outside smoothly closes Settings!
        if paint_modal_backdrop(ctx, "settings_backdrop", anim).clicked() {
            self.settings_open = false;
        }

        // Modal Window on Order::Foreground -> guaranteed crisp & ABOVE backdrop!
        let y_off = (1.0 - anim) * 14.0;
        egui::Window::new("settings_modal")
            .order(Order::Foreground)
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::new(0.0, y_off))
            .min_width(500.0)
            .max_width(500.0)
            .frame(
                Frame::NONE
                    .fill(pal.bg_card)
                    .stroke(Stroke::new(1.0_f32, pal.border_strong))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(24)),
            )
            .show(ctx, |ui| {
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

                ui.add_space(16.0);

                // Theme swatch grid (2 x 3) with instant smooth crossfade!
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
                            if theme_swatch_card(ui, tid, swatch_w, selected, pal).clicked() {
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

                // Language row (sliding pill!)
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
                        if let Some(l) =
                            lang_segment(ui, "set_lang", self.settings_lang, true, pal)
                        {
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
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 0))
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(68.0, 34.0),
                                    Layout::left_to_right(Align::Center),
                                    |ui| {
                                        ui.add(
                                            TextEdit::singleline(&mut self.settings_delay_buf)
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

                ui.add_space(20.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, "set_save", s.save_changes, 38.0, pal).clicked() {
                        let delay = self
                            .settings_delay_buf
                            .trim()
                            .parse::<f64>()
                            .unwrap_or(210.0);
                        match self.engine.save_settings(
                            self.settings_lang,
                            self.settings_theme,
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
                    if secondary_button(ui, "set_cancel", s.cancel, 38.0, pal).clicked() {
                        self.settings_open = false;
                    }
                });
            });
    }

    fn render_toast(&mut self, ctx: &egui::Context, pal: Palette, window_focused: bool) {
        let Some(toast) = &self.active_toast else {
            return;
        };
        let now = Instant::now();
        if now >= toast.expires_at {
            self.active_toast = None;
            return;
        }
        let enter = ease_out_cubic(
            (now.duration_since(toast.created_at).as_secs_f32() / 0.2).min(1.0),
        );
        let remain = toast.expires_at.saturating_duration_since(now).as_secs_f32();
        let exit = if remain < 0.25 {
            (remain / 0.25).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let alpha = (enter * exit).clamp(0.0, 1.0);
        let y_slide = (1.0 - enter) * 14.0;

        let border = match toast.kind {
            ToastKind::Success => pal.accent_border,
            ToastKind::Error => pal.danger_border,
            ToastKind::Info => pal.border_strong,
        };
        let fg = match toast.kind {
            ToastKind::Error => pal.danger_text,
            _ => pal.text_primary,
        };
        let with_alpha = |c: Color32| {
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * alpha) as u8)
        };

        egui::Area::new(Id::new("toast_overlay"))
            .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-28.0, -24.0 + y_slide))
            .order(Order::Tooltip)
            .show(ctx, |ui| {
                Frame::NONE
                    .fill(with_alpha(pal.bg_elevated))
                    .stroke(Stroke::new(1.0_f32, with_alpha(border)))
                    .corner_radius(CornerRadius::same(10))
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
        self.render_header(ctx, &snap, pal, window_focused);
        self.render_body(ctx, &snap, &visible, pal, window_focused);

        if snap.setup_required || self.force_setup {
            self.render_setup_modal(ctx, pal);
        } else {
            self.render_settings_modal(ctx, pal);
        }

        self.render_toast(ctx, pal, window_focused);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.engine.stop();
    }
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
    p.rect_filled(rect, 3.0, track);
    if ratio > 0.0 {
        let w = (rect.width() * ratio.clamp(0.0, 1.0)).max(4.0);
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(w, rect.height())),
            3.0,
            fill,
        );
    }
}

fn status_pill_34(
    ui: &mut egui::Ui,
    dot_col: Color32,
    label: &str,
    count: usize,
    pulse_live: bool,
    pulse_phase: f32,
    pal: Palette,
) {
    Frame::NONE
        .fill(pal.bg_card)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 0))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(0.0, 34.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (dr, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    if pulse_live && pulse_phase < 0.65 {
                        let p = ease_out_cubic(pulse_phase / 0.65);
                        let ring_r = 4.0 + p * 5.0;
                        let ring_a = ((1.0 - p) * 110.0).round() as u8;
                        ui.painter().circle_stroke(
                            dr.center(),
                            ring_r,
                            Stroke::new(
                                1.2_f32,
                                Color32::from_rgba_unmultiplied(
                                    dot_col.r(),
                                    dot_col.g(),
                                    dot_col.b(),
                                    ring_a,
                                ),
                            ),
                        );
                    }
                    ui.painter().circle_filled(dr.center(), 4.0, dot_col);
                    ui.label(
                        RichText::new(label)
                            .font(font_medium(12.5))
                            .color(pal.text_primary),
                    );
                    ui.label(
                        RichText::new(count.to_string())
                            .font(font_mono(12.0))
                            .color(pal.text_muted),
                    );
                },
            );
        });
}

fn header_icon_btn(
    ui: &mut egui::Ui,
    id_key: &str,
    tooltip: &str,
    pal: Palette,
    draw: impl FnOnce(&egui::Painter, Rect, Color32),
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new(id_key), resp.hovered(), 0.13);
    let draw_rect = if resp.is_pointer_button_down_on() {
        rect.shrink(1.0)
    } else {
        rect
    };
    let bg = lerp_color(pal.bg_card, pal.bg_elevated, hov_t);
    let fg = lerp_color(pal.text_secondary, pal.text_primary, hov_t);
    ui.painter().rect_filled(draw_rect, 8.0, bg);
    draw(ui.painter(), draw_rect, fg);
    resp.on_hover_text(tooltip)
}

fn header_theme_btn(ui: &mut egui::Ui, current: ThemeId, pal: Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let hov_t = ui
        .ctx()
        .animate_bool_with_time(Id::new("hdr_theme_btn"), resp.hovered(), 0.14);
    let bg = lerp_color(pal.bg_card, pal.bg_elevated, hov_t);
    let p = ui.painter();
    p.rect_filled(rect, 8.0, bg);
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
) -> (Rect, egui::Response) {
    let id = ui.id().with(("tab", label));
    let galley_lbl = ui.painter().layout_no_wrap(
        label.to_string(),
        font_medium(13.0),
        if auto_locked {
            pal.warning
        } else if active {
            pal.text_primary
        } else {
            pal.text_secondary
        },
    );
    let galley_cnt = ui.painter().layout_no_wrap(
        count.to_string(),
        font_mono(11.5),
        if active {
            pal.text_secondary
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
    let fill = if active {
        pal.bg_card
    } else {
        lerp_color(pal.bg_canvas, pal.bg_card, hov_t)
    };
    let p = ui.painter();
    p.rect_filled(rect, 9.0, fill);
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
    let bg = lerp_color(inactive_bg, pal.accent_soft, act_t);
    let fg = lerp_color(pal.text_secondary, pal.accent, act_t);
    let draw_rect = if resp.is_pointer_button_down_on() {
        rect.shrink(1.0)
    } else {
        rect
    };

    let p = ui.painter();
    p.rect_filled(draw_rect, 10.0, bg);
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
    let fill = lerp_color(bg, hover_bg, hov_t);
    let draw_rect = if enabled && resp.is_pointer_button_down_on() {
        rect.shrink(1.2)
    } else {
        rect
    };
    let p = ui.painter();
    let stroke = if border == Color32::TRANSPARENT {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, border)
    };
    p.rect(draw_rect, 11.0, fill, stroke, StrokeKind::Inside);
    p.text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(14.0),
        fg,
    );
    resp
}

fn toggle_switch(ui: &mut egui::Ui, id_key: &str, checked: bool, pal: Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let t = ease_out_cubic(ui.ctx().animate_bool_with_time(Id::new(id_key), checked, 0.16));
    let bg = lerp_color(pal.bg_elevated, pal.accent, t);
    let thumb_col = lerp_color(pal.text_secondary, pal.accent_ink, t);
    let tx = (rect.left() + 11.0) + (rect.width() - 22.0) * t;
    let p = ui.painter();
    p.rect_filled(rect, 11.0, bg);
    p.circle_filled(Pos2::new(tx, rect.center().y), 7.5, thumb_col);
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
) -> Option<Lang> {
    let mut picked = None;
    let item_w = if long_labels { 74.0 } else { 34.0 };
    let gap = 2.0_f32;
    let inner_w = item_w * 2.0 + gap;

    let slide_t = ease_out_cubic(ui.ctx().animate_bool_with_time(
        Id::new((id_key, "slide")),
        current == Lang::En,
        0.16,
    ));

    Frame::NONE
        .fill(pal.bg_card)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, 28.0), Sense::hover());

            // Smoothly sliding pill highlight behind the active language
            let pill_x = outer_rect.left() + slide_t * (item_w + gap);
            let pill_rect =
                Rect::from_min_size(Pos2::new(pill_x, outer_rect.top()), Vec2::new(item_w, 28.0));
            ui.painter().rect_filled(pill_rect, 6.0, pal.bg_elevated);

            let items = [(Lang::Ru, "RU", "Русский"), (Lang::En, "EN", "English")];
            for (idx, (lang, short, long)) in items.iter().enumerate() {
                let r = Rect::from_min_size(
                    Pos2::new(outer_rect.left() + (idx as f32) * (item_w + gap), outer_rect.top()),
                    Vec2::new(item_w, 28.0),
                );
                let resp = ui
                    .interact(r, Id::new((id_key, idx)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                let active_mix = if idx == 0 { 1.0 - slide_t } else { slide_t };
                let fg = lerp_color(pal.text_muted, pal.text_primary, active_mix);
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
) -> egui::Response {
    let tp = tid.palette();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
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

    let p = ui.painter();
    p.rect(
        draw_rect,
        10.0,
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
        lerp_color(current_pal.text_secondary, current_pal.text_primary, sel_t.max(hov_t)),
    );
    resp
}

fn centered_password_input(
    ui: &mut egui::Ui,
    buf: &mut String,
    hint: &str,
    pal: Palette,
) -> egui::Response {
    let mut inner_resp = None;
    Frame::NONE
        .fill(pal.bg_canvas)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .corner_radius(CornerRadius::same(10))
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
    let fill = lerp_color(pal.accent, pal.accent_hover, hov_t);
    let draw_rect = if resp.is_pointer_button_down_on() {
        rect.shrink(1.0)
    } else {
        rect
    };
    ui.painter().rect_filled(draw_rect, 10.0, fill);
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
    let fill = lerp_color(pal.bg_elevated, pal.bg_hover, hov_t);
    let draw_rect = if resp.is_pointer_button_down_on() {
        rect.shrink(1.0)
    } else {
        rect
    };
    ui.painter().rect_filled(draw_rect, 10.0, fill);
    ui.painter().text(
        draw_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_medium(13.0),
        pal.text_primary,
    );
    resp
}
