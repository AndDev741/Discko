//! Tela de abertura (primeira vez): boas-vindas, escolha do app de música e conexão
//! opcional com o Spotify em 3 passos.

use std::time::{Duration, Instant};

use egui::{
    Align2, Area, Color32, CornerRadius, CursorIcon, Id, Layout, Order, Rect, Sense, Stroke,
    StrokeKind, TextEdit, TextureHandle, Ui, pos2, vec2,
};
use nuvem::Login;
use som::Source;

use crate::{fonts, icons, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Welcome,
    Source,
    /// Passo 1, 2 ou 3 da conexão do Spotify.
    Spotify(u8),
}

pub enum OnboardingAction {
    ChooseSource(Option<String>),
    ConnectSpotify(String),
    Finish,
}

pub struct OnboardingState {
    pub active: bool,
    pub step: Step,
    pub selected_source: Option<String>,
    pub client_id: String,
    pub copied_at: Option<Instant>,
    pub validation_error: Option<String>,
}

impl Default for OnboardingState {
    fn default() -> Self {
        Self {
            active: false,
            step: Step::Welcome,
            selected_source: None,
            client_id: String::new(),
            copied_at: None,
            validation_error: None,
        }
    }
}

pub fn show(
    ctx: &egui::Context,
    state: &mut OnboardingState,
    sources: &[Source],
    redirect_uri: &str,
    login: &Login,
    app_icon: Option<&TextureHandle>,
    actions: &mut Vec<OnboardingAction>,
) {
    if !state.active {
        return;
    }

    let screen = ctx.viewport_rect();
    Area::new(Id::unique("discko_onboarding_bg"))
        .order(Order::Foreground)
        .fade_in(false)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.set_max_size(screen.size());
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(6, 6, 6, 212));
            let _ = ui.interact(screen, Id::unique("onboarding_blocker"), Sense::click());
        });

    let card_w = (screen.width() - 36.0).clamp(320.0, 560.0);
    Area::new(Id::unique("discko_onboarding_card"))
        .order(Order::Tooltip)
        .fade_in(false)
        .anchor(Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::BG_BASE)
                .corner_radius(CornerRadius::same(theme::RADIUS))
                .stroke(Stroke::new(1.0, theme::BORDER))
                .shadow(theme::panel_shadow())
                .inner_margin(egui::Margin::same(30))
                .show(ui, |ui| {
                    ui.set_width((card_w - 60.0).max(260.0));
                    match state.step {
                        Step::Welcome => show_welcome(ui, state, app_icon),
                        Step::Source => show_source(ui, state, sources, actions),
                        Step::Spotify(n) => {
                            show_spotify(ui, state, n, redirect_uri, login, actions)
                        }
                    }
                });
        });
}

fn show_welcome(ui: &mut Ui, state: &mut OnboardingState, app_icon: Option<&TextureHandle>) {
    ui.vertical_centered(|ui| {
        ui.add_space(6.0);
        let (icon_r, _) = ui.allocate_exact_size(vec2(76.0, 76.0), Sense::hover());
        if let Some(tex) = app_icon {
            ui.painter().image(
                tex.id(),
                icon_r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            ui.painter()
                .circle_filled(icon_r.center(), 38.0, theme::BG_ELEVATED);
            icons::draw(
                ui.painter(),
                Rect::from_center_size(icon_r.center(), vec2(40.0, 40.0)),
                icons::Icon::Disc,
                theme::ACCENT,
            );
        }

        ui.add_space(18.0);
        ui.label(
            egui::RichText::new("Bem-vindo ao Discko")
                .font(fonts::bold(26.0))
                .color(theme::TEXT_PRIMARY),
        );
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("Sua sala de vinil para o que estiver tocando no computador.")
                .font(fonts::regular(15.0))
                .color(theme::TEXT_SECONDARY),
        );

        ui.add_space(24.0);

        // 3 destaques rápidos em cartão #181818
        let card_w = ui.available_width();
        egui::Frame::NONE
            .fill(theme::BG_ELEVATED)
            .corner_radius(CornerRadius::same(theme::RADIUS))
            .stroke(Stroke::new(1.0, theme::BORDER))
            .inner_margin(egui::Margin::symmetric(16, 14))
            .show(ui, |ui| {
                ui.set_width((card_w - 32.0).max(200.0));
                let features = [
                    (icons::Icon::Disc, "Acompanha seu player", "Spotify, Spotifast ou qualquer app de música aberto"),
                    (icons::Icon::Palette, "Temas e letra na parede", "Mude a luz da sala ou siga o ritmo do álbum"),
                    (icons::Icon::Queue, "Biblioteca e fila na mão", "Troque de playlist sem sair da sala"),
                ];
                for (i, (ic, title, desc)) in features.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 15.0, theme::BG_HIGHLIGHT);
                        icons::draw(
                            ui.painter(),
                            Rect::from_center_size(r.center(), vec2(15.0, 15.0)),
                            *ic,
                            theme::ACCENT,
                        );
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                egui::RichText::new(*title)
                                    .font(fonts::semibold(13.5))
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(*desc)
                                    .font(fonts::regular(12.0))
                                    .color(theme::TEXT_SECONDARY),
                            );
                        });
                    });
                    if i + 1 < features.len() {
                        ui.add_space(10.0);
                    }
                }
            });

        ui.add_space(24.0);
        if theme::pill_button(ui, "Começar", None, theme::PillStyle::Accent, 42.0).clicked() {
            state.step = Step::Source;
        }
    });
}

fn show_source(
    ui: &mut Ui,
    state: &mut OnboardingState,
    sources: &[Source],
    actions: &mut Vec<OnboardingAction>,
) {
    ui.label(
        egui::RichText::new("PASSO 1 DE 2")
            .font(fonts::bold(11.0))
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Onde você ouve música?")
            .font(fonts::bold(23.0))
            .color(theme::TEXT_PRIMARY),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Escolha o app que o Discko deve ouvir. Você pode trocar depois nos Ajustes.")
            .font(fonts::regular(13.5))
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(16.0);

    // Cartão Automático
    let auto_selected = state.selected_source.is_none();
    if source_card(
        ui,
        "auto",
        "Automático",
        "Detecta automaticamente quem estiver tocando agora",
        false,
        auto_selected,
    ) {
        state.selected_source = None;
    }
    ui.add_space(8.0);

    if sources.is_empty() {
        egui::Frame::NONE
            .fill(theme::BG_ELEVATED)
            .corner_radius(CornerRadius::same(theme::RADIUS))
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width((ui.available_width()).max(200.0));
                ui.label(
                    egui::RichText::new("Nenhum app de música aberto no momento — o modo Automático pega assim que você der play.")
                        .font(fonts::regular(12.5))
                        .color(theme::TEXT_MUTED),
                );
            });
    } else {
        for s in sources {
            let selected = state.selected_source.as_deref() == Some(s.id.as_str());
            if source_card(ui, &s.id, &s.name, "Aberto agora", true, selected) {
                state.selected_source = Some(s.id.clone());
            }
            ui.add_space(8.0);
        }
    }

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        if theme::pill_button(ui, "Voltar", None, theme::PillStyle::Ghost, 36.0).clicked() {
            state.step = Step::Welcome;
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::pill_button(ui, "Continuar", None, theme::PillStyle::Accent, 38.0).clicked() {
                actions.push(OnboardingAction::ChooseSource(state.selected_source.clone()));
                state.step = Step::Spotify(1);
            }
        });
    });
}

fn source_card(
    ui: &mut Ui,
    id: &str,
    title: &str,
    subtitle: &str,
    live: bool,
    selected: bool,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 58.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let bg = if selected {
        theme::BG_HIGHLIGHT
    } else if resp.hovered() {
        Color32::from_rgb(0x20, 0x20, 0x20)
    } else {
        theme::BG_ELEVATED
    };
    let stroke = if selected {
        Stroke::new(1.5, theme::ACCENT)
    } else {
        Stroke::new(1.0, theme::BORDER)
    };

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(theme::RADIUS), bg);
    p.rect_stroke(rect, CornerRadius::same(theme::RADIUS), stroke, StrokeKind::Inside);

    let badge = Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), vec2(34.0, 34.0));
    p.circle_filled(badge.center(), 17.0, theme::BG_BASE);
    icons::draw(
        p,
        Rect::from_center_size(badge.center(), vec2(17.0, 17.0)),
        if id == "auto" { icons::Icon::Disc } else { icons::Icon::MusicNote },
        if selected || live { theme::ACCENT } else { theme::TEXT_SECONDARY },
    );

    let tx = badge.right() + 12.0;
    p.text(
        pos2(tx, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        fonts::semibold(14.0),
        theme::TEXT_PRIMARY,
    );

    if live {
        p.circle_filled(pos2(tx + 4.0, rect.center().y + 10.0), 3.5, theme::ACCENT);
        p.text(
            pos2(tx + 13.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            subtitle,
            fonts::regular(12.0),
            theme::ACCENT,
        );
    } else {
        p.text(
            pos2(tx, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            subtitle,
            fonts::regular(12.0),
            theme::TEXT_SECONDARY,
        );
    }

    if selected {
        let chk = Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), vec2(22.0, 22.0));
        p.circle_filled(chk.center(), 11.0, theme::ACCENT);
        icons::draw(
            p,
            Rect::from_center_size(chk.center(), vec2(12.0, 12.0)),
            icons::Icon::Check,
            Color32::from_rgb(0x0B, 0x0B, 0x0B),
        );
    }

    resp.clicked()
}

fn show_spotify(
    ui: &mut Ui,
    state: &mut OnboardingState,
    sub: u8,
    redirect_uri: &str,
    login: &Login,
    actions: &mut Vec<OnboardingAction>,
) {
    let sub = sub.clamp(1, 3);
    ui.label(
        egui::RichText::new(format!("CONECTAR SPOTIFY (OPCIONAL) · PASSO {sub} DE 3"))
            .font(fonts::bold(11.0))
            .color(theme::TEXT_SECONDARY),
    );
    ui.add_space(8.0);

    // Barra de progresso dos 3 passos
    let bar_w = ui.available_width();
    let (prog_r, _) = ui.allocate_exact_size(vec2(bar_w, 4.0), Sense::hover());
    let seg_gap = 6.0;
    let seg_w = (bar_w - seg_gap * 2.0) / 3.0;
    for i in 0..3u8 {
        let r = Rect::from_min_size(
            pos2(prog_r.left() + i as f32 * (seg_w + seg_gap), prog_r.top()),
            vec2(seg_w, 4.0),
        );
        let col = if i < sub { theme::ACCENT } else { theme::BG_HIGHLIGHT };
        ui.painter().rect_filled(r, CornerRadius::same(2), col);
    }

    ui.add_space(16.0);

    match sub {
        1 => {
            ui.label(
                egui::RichText::new("Crie seu app no Spotify")
                    .font(fonts::bold(22.0))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Conectar libera playlists, fila e busca na biblioteca. Cada pessoa cria seu próprio app gratuito no painel do Spotify (requer conta Premium).")
                    .font(fonts::regular(13.5))
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if theme::pill_button(
                    ui,
                    "Abrir painel do Spotify",
                    Some(icons::Icon::ExternalLink),
                    theme::PillStyle::Accent,
                    38.0,
                )
                .clicked()
                {
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab("https://developer.spotify.com/dashboard"));
                }
                if theme::pill_button(ui, "Já abri", None, theme::PillStyle::Secondary, 38.0)
                    .clicked()
                {
                    state.step = Step::Spotify(2);
                }
            });
        }
        2 => {
            ui.label(
                egui::RichText::new("Cole este endereço de retorno")
                    .font(fonts::bold(22.0))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Clique em Create app, cole o endereço abaixo em Redirect URIs, marque Web API e salve.")
                    .font(fonts::regular(13.5))
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(16.0);

            let copied = state
                .copied_at
                .map(|t| t.elapsed() < Duration::from_secs(2))
                .unwrap_or(false);

            egui::Frame::NONE
                .fill(theme::BG_ELEVATED)
                .corner_radius(CornerRadius::same(theme::RADIUS))
                .stroke(Stroke::new(1.0, theme::BORDER))
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width((ui.available_width()).max(200.0));
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(redirect_uri)
                                .font(fonts::mono(13.5))
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            let label = if copied { "Copiado" } else { "Copiar" };
                            let ic = if copied { icons::Icon::Check } else { icons::Icon::Copy };
                            let st = if copied {
                                theme::PillStyle::Accent
                            } else {
                                theme::PillStyle::Secondary
                            };
                            if theme::pill_button(ui, label, Some(ic), st, 32.0).clicked() {
                                ui.ctx().copy_text(redirect_uri.to_string());
                                state.copied_at = Some(Instant::now());
                            }
                        });
                    });
                });

            ui.add_space(18.0);
            if theme::pill_button(ui, "Já colei e salvei", None, theme::PillStyle::Accent, 38.0)
                .clicked()
            {
                state.step = Step::Spotify(3);
            }
        }
        _ => {
            ui.label(
                egui::RichText::new("Cole o Client ID")
                    .font(fonts::bold(22.0))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Ele aparece na página do app que você acabou de criar. Não é senha — só identifica o app.")
                    .font(fonts::regular(13.5))
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(14.0);

            let input_w = ui.available_width();
            let (box_r, _) = ui.allocate_exact_size(vec2(input_w, 42.0), Sense::hover());
            let edit_id = Id::unique("discko_client_id_input");
            let focused = ui.ctx().memory(|m| m.has_focus(edit_id));
            ui.painter().rect_filled(
                box_r,
                CornerRadius::same(theme::RADIUS),
                theme::BG_INPUT,
            );
            ui.painter().rect_stroke(
                box_r,
                CornerRadius::same(theme::RADIUS),
                Stroke::new(
                    if focused { 1.5 } else { 1.0 },
                    if focused { theme::TEXT_PRIMARY } else { theme::BORDER },
                ),
                StrokeKind::Inside,
            );
            let inner = box_r.shrink2(vec2(12.0, 9.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                let resp = ui.add(
                    TextEdit::singleline(&mut state.client_id)
                        .id(edit_id)
                        .frame(egui::Frame::NONE)
                        .font(fonts::mono(14.0))
                        .text_color(theme::TEXT_PRIMARY)
                        .hint_text(
                            egui::RichText::new("Cole aqui o Client ID (32 caracteres)")
                                .font(fonts::mono(13.0))
                                .color(theme::TEXT_MUTED),
                        )
                        .desired_width(inner.width()),
                );
                if resp.changed() {
                    state.validation_error = None;
                }
            });

            ui.add_space(10.0);
            if let Some(err) = &state.validation_error {
                ui.label(
                    egui::RichText::new(err)
                        .font(fonts::regular(12.5))
                        .color(theme::DANGER),
                );
                ui.add_space(6.0);
            } else {
                match login {
                    Login::Waiting => {
                        ui.label(
                            egui::RichText::new("Abrindo navegador… conclua a autorização para continuar.")
                                .font(fonts::semibold(12.5))
                                .color(theme::ACCENT),
                        );
                        ui.add_space(6.0);
                    }
                    Login::Failed(msg) => {
                        ui.label(
                            egui::RichText::new(msg)
                                .font(fonts::regular(12.5))
                                .color(theme::DANGER),
                        );
                        ui.add_space(6.0);
                    }
                    Login::On => {
                        ui.label(
                            egui::RichText::new("Conta conectada com sucesso!")
                                .font(fonts::semibold(12.5))
                                .color(theme::ACCENT),
                        );
                        ui.add_space(6.0);
                    }
                    Login::Off => {}
                }
            }

            if theme::pill_button(
                ui,
                "Entrar com o Spotify",
                None,
                theme::PillStyle::Accent,
                38.0,
            )
            .clicked()
            {
                let trimmed = state.client_id.trim().to_string();
                let valid = trimmed.len() == 32 && trimmed.chars().all(|c| c.is_ascii_alphanumeric());
                if valid {
                    state.validation_error = None;
                    actions.push(OnboardingAction::ConnectSpotify(trimmed));
                } else {
                    state.validation_error =
                        Some("O Client ID precisa ter 32 letras e números.".into());
                }
            }
        }
    }

    ui.add_space(22.0);
    let (sep_r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(sep_r, 0.0, theme::BORDER);
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        if theme::pill_button(ui, "Voltar", None, theme::PillStyle::Ghost, 34.0).clicked() {
            state.step = if sub <= 1 {
                Step::Source
            } else {
                Step::Spotify(sub - 1)
            };
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::pill_button(ui, "Pular por enquanto", None, theme::PillStyle::Ghost, 34.0)
                .clicked()
            {
                actions.push(OnboardingAction::Finish);
            }
        });
    });
}
