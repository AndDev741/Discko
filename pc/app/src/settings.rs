//! Painel lateral direito de Ajustes: temas com amostras de cor, app de música, letra,
//! relógio de descanso, barra sempre visível, abrir em tela cheia, monitor e conta.

use egui::{
    Align2, Area, CornerRadius, CursorIcon, Id, Layout, Order, Rect, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, pos2, vec2,
};
use nuvem::Login;
use som::Source;

use crate::{fonts, icons, theme};

pub const REST_PRESETS: &[u32] = &[0, 1, 2, 5, 10, 15, 30, 60];

#[derive(Clone, Debug)]
pub struct MonitorEntry {
    pub index: usize,
    pub label: String,
    pub current: bool,
}

pub enum SettingsAction {
    Close,
    SelectTheme(&'static str),
    SelectSource(Option<String>),
    SetLyrics(bool),
    SetRestMinutes(u32),
    SetPinned(bool),
    SetStartFullscreen(bool),
    SelectMonitor(usize),
    NextMonitor,
    ConnectSpotify,
    DisconnectSpotify,
    ReplayOnboarding,
    PreviewRestClock,
}

pub struct SettingsState {
    pub open: bool,
    pub slide_t: f32,
    pub last_rect: Option<Rect>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            open: false,
            slide_t: 0.0,
            last_rect: None,
        }
    }
}

pub struct SettingsView<'a> {
    pub theme_id: &'a str,
    pub chosen_source: Option<&'a str>,
    pub sources: &'a [Source],
    pub show_lyrics: bool,
    pub rest_minutes: u32,
    pub pinned: bool,
    pub start_fullscreen: bool,
    pub monitors: &'a [MonitorEntry],
    pub login: &'a Login,
}

pub fn show(
    ctx: &egui::Context,
    state: &mut SettingsState,
    view: &SettingsView<'_>,
    actions: &mut Vec<SettingsAction>,
) -> f32 {
    let target = if state.open { 1.0 } else { 0.0 };
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
    if (state.slide_t - target).abs() > 0.005 {
        let rate = 1.0 - (-dt * 14.0).exp();
        state.slide_t += (target - state.slide_t) * rate;
        if (state.slide_t - target).abs() <= 0.005 {
            state.slide_t = target;
        } else {
            ctx.request_repaint();
        }
    } else {
        state.slide_t = target;
    }

    if state.slide_t <= 0.005 {
        state.last_rect = None;
        return 0.0;
    }

    let screen = ctx.viewport_rect();
    let panel_w = (screen.width() - 24.0).clamp(300.0, 384.0);
    let margin = 12.0;
    let shown_x = screen.right() - panel_w - margin;
    let hidden_x = screen.right() + 16.0;
    let x = hidden_x + (shown_x - hidden_x) * state.slide_t;
    let rect = Rect::from_min_size(
        pos2(x.round(), screen.top() + margin),
        vec2(panel_w, (screen.height() - margin * 2.0).max(240.0)),
    );
    state.last_rect = Some(rect);

    Area::new(Id::unique("discko_settings"))
        .order(Order::Middle)
        .fade_in(false)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            ui.set_clip_rect(rect);

            let cr = CornerRadius::same(theme::RADIUS);
            let painter = ui.painter();
            painter.add(theme::panel_shadow().as_shape(rect, cr));
            painter.rect_filled(rect, cr, theme::BG_BASE);
            painter.rect_stroke(
                rect,
                cr,
                Stroke::new(1.0, theme::BORDER),
                StrokeKind::Inside,
            );

            let inner = rect.shrink2(vec2(14.0, 14.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                // Cabeçalho
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Ajustes")
                            .font(fonts::bold(20.0))
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::icon_button(
                            ui,
                            30.0,
                            15.0,
                            icons::Icon::Close,
                            false,
                            false,
                            "Fechar (Esc)",
                        )
                        .clicked()
                        {
                            actions.push(SettingsAction::Close);
                        }
                    });
                });

                ui.add_space(10.0);

                ScrollArea::vertical()
                    .id_salt("settings_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 14.0;

                        // 1. Tema da sala
                        section_card(ui, "TEMA DA SALA", |ui| {
                            let cols = 4usize;
                            let avail = ui.available_width();
                            let cell_w = (avail / cols as f32).floor();
                            let cell_h = 70.0;
                            let rows = (sala::THEMES.len() + cols - 1) / cols;
                            let (grid_rect, _) = ui.allocate_exact_size(
                                vec2(avail, rows as f32 * cell_h),
                                Sense::hover(),
                            );
                            for (i, t) in sala::THEMES.iter().enumerate() {
                                let col = i % cols;
                                let row = i / cols;
                                let cell = Rect::from_min_size(
                                    pos2(
                                        grid_rect.left() + col as f32 * cell_w,
                                        grid_rect.top() + row as f32 * cell_h,
                                    ),
                                    vec2(cell_w, cell_h),
                                );
                                let resp = ui.interact(
                                    cell,
                                    Id::unique(("set_theme", t.id)),
                                    Sense::click(),
                                );
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    ui.painter().rect_filled(
                                        cell.shrink(2.0),
                                        CornerRadius::same(theme::RADIUS),
                                        theme::BG_HIGHLIGHT,
                                    );
                                }
                                let active = t.id == view.theme_id;
                                icons::draw_swatch(
                                    ui.painter(),
                                    pos2(cell.center().x, cell.top() + 25.0),
                                    16.0,
                                    t.swatch,
                                    active,
                                );
                                ui.painter().text(
                                    pos2(cell.center().x, cell.bottom() - 12.0),
                                    Align2::CENTER_CENTER,
                                    t.title,
                                    if active { fonts::semibold(11.0) } else { fonts::regular(11.0) },
                                    if active { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
                                );
                                if resp.clicked() {
                                    actions.push(SettingsAction::SelectTheme(t.id));
                                }
                            }
                        });

                        // 2. App de música
                        section_card(ui, "APP DE MÚSICA", |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                                let auto_on = view.chosen_source.is_none();
                                if theme::pill_button(
                                    ui,
                                    "Automático",
                                    None,
                                    if auto_on {
                                        theme::PillStyle::ActiveWhite
                                    } else {
                                        theme::PillStyle::Secondary
                                    },
                                    30.0,
                                )
                                .clicked()
                                {
                                    actions.push(SettingsAction::SelectSource(None));
                                }
                                for s in view.sources {
                                    let on = view.chosen_source == Some(s.id.as_str());
                                    if theme::pill_button(
                                        ui,
                                        &s.name,
                                        None,
                                        if on {
                                            theme::PillStyle::ActiveWhite
                                        } else {
                                            theme::PillStyle::Secondary
                                        },
                                        30.0,
                                    )
                                    .clicked()
                                    {
                                        actions.push(SettingsAction::SelectSource(Some(
                                            s.id.clone(),
                                        )));
                                    }
                                }
                            });
                            if view.sources.is_empty() {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new("Abra seu player de música para vê-lo listado aqui.")
                                        .font(fonts::regular(11.5))
                                        .color(theme::TEXT_MUTED),
                                );
                            }
                        });

                        // 3. Sala e janela
                        section_card(ui, "SALA E JANELA", |ui| {
                            let mut lyrics = view.show_lyrics;
                            if toggle_row(ui, "Letra na parede", Some("Clique num verso para pular até ele"), &mut lyrics) {
                                actions.push(SettingsAction::SetLyrics(lyrics));
                            }
                            hairline(ui);
                            let mut pinned = view.pinned;
                            if toggle_row(ui, "Barra sempre visível", None, &mut pinned) {
                                actions.push(SettingsAction::SetPinned(pinned));
                            }
                            hairline(ui);
                            let mut full = view.start_fullscreen;
                            if toggle_row(ui, "Abrir em tela cheia", None, &mut full) {
                                actions.push(SettingsAction::SetStartFullscreen(full));
                            }
                            hairline(ui);

                            // Relógio de descanso
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        egui::RichText::new("Relógio de descanso")
                                            .font(fonts::semibold(13.5))
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.label(
                                        egui::RichText::new("Com a música parada (0 = nunca)")
                                            .font(fonts::regular(11.5))
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if theme::pill_button(
                                        ui,
                                        "Testar",
                                        None,
                                        theme::PillStyle::Ghost,
                                        26.0,
                                    )
                                    .clicked()
                                    {
                                        actions.push(SettingsAction::PreviewRestClock);
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                                for &m in REST_PRESETS {
                                    let label = match m {
                                        0 => "Nunca".to_string(),
                                        60 => "1h".to_string(),
                                        n => format!("{n} min"),
                                    };
                                    let style = if view.rest_minutes == m {
                                        theme::PillStyle::ActiveWhite
                                    } else {
                                        theme::PillStyle::Secondary
                                    };
                                    if theme::pill_button(ui, &label, None, style, 28.0).clicked() {
                                        actions.push(SettingsAction::SetRestMinutes(m));
                                    }
                                }
                            });

                            hairline(ui);

                            // Monitor
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Monitor")
                                        .font(fonts::semibold(13.5))
                                        .color(theme::TEXT_PRIMARY),
                                );
                                if view.monitors.len() > 1 {
                                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                        if theme::pill_button(
                                            ui,
                                            "Próximo",
                                            Some(icons::Icon::Monitor),
                                            theme::PillStyle::Secondary,
                                            26.0,
                                        )
                                        .clicked()
                                        {
                                            actions.push(SettingsAction::NextMonitor);
                                        }
                                    });
                                }
                            });
                            ui.add_space(6.0);
                            if view.monitors.is_empty() {
                                ui.label(
                                    egui::RichText::new("Monitor principal")
                                        .font(fonts::regular(12.0))
                                        .color(theme::TEXT_SECONDARY),
                                );
                            } else {
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                                    for mon in view.monitors {
                                        let style = if mon.current {
                                            theme::PillStyle::ActiveWhite
                                        } else {
                                            theme::PillStyle::Secondary
                                        };
                                        if theme::pill_button(ui, &mon.label, None, style, 28.0)
                                            .clicked()
                                        {
                                            actions.push(SettingsAction::SelectMonitor(mon.index));
                                        }
                                    }
                                });
                            }
                        });

                        // 4. Conta do Spotify
                        section_card(ui, "CONTA DO SPOTIFY", |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    let (status_txt, status_col) = match view.login {
                                        Login::On => ("Conectada", theme::ACCENT),
                                        Login::Waiting => ("Aguardando navegador…", theme::ACCENT),
                                        Login::Failed(_) => ("Erro na conexão", theme::DANGER),
                                        Login::Off => ("Desconectada", theme::TEXT_SECONDARY),
                                    };
                                    ui.label(
                                        egui::RichText::new(status_txt)
                                            .font(fonts::semibold(13.5))
                                            .color(status_col),
                                    );
                                    let sub = match view.login {
                                        Login::On => "Playlists, fila e busca liberadas",
                                        Login::Failed(msg) => msg.as_str(),
                                        _ => "Para ver playlists, fila e buscar músicas",
                                    };
                                    ui.label(
                                        egui::RichText::new(sub)
                                            .font(fonts::regular(11.5))
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if matches!(view.login, Login::On) {
                                        if theme::pill_button(
                                            ui,
                                            "Sair",
                                            None,
                                            theme::PillStyle::Secondary,
                                            32.0,
                                        )
                                        .clicked()
                                        {
                                            actions.push(SettingsAction::DisconnectSpotify);
                                        }
                                    } else if theme::pill_button(
                                        ui,
                                        "Conectar",
                                        None,
                                        theme::PillStyle::Accent,
                                        32.0,
                                    )
                                    .clicked()
                                    {
                                        actions.push(SettingsAction::ConnectSpotify);
                                    }
                                });
                            });
                        });

                        // 5. Geral + atalhos
                        section_card(ui, "GERAL", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Tela de abertura")
                                        .font(fonts::semibold(13.5))
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                    if theme::pill_button(
                                        ui,
                                        "Ver de novo",
                                        None,
                                        theme::PillStyle::Secondary,
                                        30.0,
                                    )
                                    .clicked()
                                    {
                                        actions.push(SettingsAction::ReplayOnboarding);
                                    }
                                });
                            });
                            hairline(ui);
                            ui.label(
                                egui::RichText::new(
                                    "Atalhos: Espaço (tocar), ←/→ (faixa), ↑/↓ (volume), F/F11 (tela cheia), L (letra), Q (fila), Ctrl+K (busca), Ctrl+, (ajustes).",
                                )
                                .font(fonts::regular(11.5))
                                .color(theme::TEXT_MUTED),
                            );
                        });
                        ui.add_space(6.0);
                    });
            });
        });

    (panel_w + margin * 2.0) * state.slide_t
}

fn section_card(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(
            egui::RichText::new(title)
                .font(fonts::bold(11.0))
                .color(theme::TEXT_SECONDARY),
        );
        egui::Frame::NONE
            .fill(theme::BG_ELEVATED)
            .corner_radius(CornerRadius::same(theme::RADIUS))
            .stroke(Stroke::new(1.0, theme::BORDER))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width((ui.available_width()).max(180.0));
                ui.spacing_mut().item_spacing.y = 8.0;
                body(ui);
            });
    });
}

fn toggle_row(ui: &mut Ui, title: &str, subtitle: Option<&str>, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                egui::RichText::new(title)
                    .font(fonts::semibold(13.5))
                    .color(theme::TEXT_PRIMARY),
            );
            if let Some(sub) = subtitle {
                ui.label(
                    egui::RichText::new(sub)
                        .font(fonts::regular(11.5))
                        .color(theme::TEXT_SECONDARY),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::spotify_toggle(ui, value).changed() {
                changed = true;
            }
        });
    });
    changed
}

fn hairline(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, theme::BORDER);
}
