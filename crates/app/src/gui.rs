//! The single scrolling page: Nút bấm → DPI → Hiệu năng → Khác.
//! Every change goes through `Mouse`, which writes it to the mouse on its own
//! once the user stops adjusting.

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, ComboBox, CornerRadius, Pos2, Rect, RichText, Stroke, Theme, ThemePreference,
    Vec2,
};
use mchose_core::device::A5_V2_ULTRA;
use mchose_core::mouse::{Mouse, WriteError, WriteStatus};
use mchose_core::profile::{export_profile, import_profile};
use mchose_core::settings::{Action, ButtonId, KeyCombo, Lod, SensorFlag};
use mchose_core::transport::{Disconnected, HidTransport, TransportError};

use crate::hid;

const PAGE_WIDTH: f32 = 840.0;

/// Top-down product photo with a transparent background, so it sits on both themes.
const A5_PHOTO: &[u8] = include_bytes!("../assets/a5-v2-ultra.png");

/// Colours for one theme.
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    card: Color32,
    raised: Color32,
    ink: Color32,
    muted: Color32,
    soft: Color32,
    border: Color32,
    accent: Color32,
    accent_soft: Color32,
    good: Color32,
    warn: Color32,
    danger: Color32,
    line: Color32,
    switch_off: Color32,
    shadow: Color32,
    hover: Color32,
}

const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xF3, 0xF4, 0xF7),
    card: Color32::WHITE,
    raised: Color32::from_rgb(0xF7, 0xF8, 0xFA),
    ink: Color32::from_rgb(0x17, 0x1A, 0x21),
    muted: Color32::from_rgb(0x5E, 0x65, 0x72),
    soft: Color32::from_rgb(0xEE, 0xF0, 0xF4),
    border: Color32::from_rgb(0xE3, 0xE6, 0xEB),
    accent: Color32::from_rgb(0x3D, 0x6B, 0xF2),
    accent_soft: Color32::from_rgb(0xE8, 0xEE, 0xFE),
    good: Color32::from_rgb(0x1E, 0x7F, 0x45),
    warn: Color32::from_rgb(0x99, 0x55, 0x00),
    danger: Color32::from_rgb(0xC0, 0x3A, 0x2B),
    line: Color32::from_rgb(0xA9, 0xAF, 0xBA),
    switch_off: Color32::from_rgb(0xD5, 0xD9, 0xE0),
    shadow: Color32::from_rgba_premultiplied(0, 0, 0, 14),
    hover: Color32::from_rgb(0xF1, 0xF3, 0xF7),
};

const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x11, 0x13, 0x17),
    card: Color32::from_rgb(0x1B, 0x1E, 0x24),
    raised: Color32::from_rgb(0x23, 0x27, 0x2E),
    ink: Color32::from_rgb(0xEC, 0xEE, 0xF2),
    muted: Color32::from_rgb(0x9C, 0xA3, 0xAF),
    soft: Color32::from_rgb(0x26, 0x2A, 0x31),
    border: Color32::from_rgb(0x2E, 0x33, 0x3B),
    accent: Color32::from_rgb(0x6B, 0x95, 0xFF),
    accent_soft: Color32::from_rgb(0x22, 0x2E, 0x4A),
    good: Color32::from_rgb(0x5C, 0xC9, 0x8A),
    warn: Color32::from_rgb(0xE9, 0xB0, 0x5C),
    danger: Color32::from_rgb(0xF0, 0x8A, 0x7E),
    line: Color32::from_rgb(0x5A, 0x60, 0x6B),
    switch_off: Color32::from_rgb(0x3A, 0x3F, 0x48),
    shadow: Color32::from_rgba_premultiplied(0, 0, 0, 60),
    hover: Color32::from_rgb(0x2A, 0x2F, 0x37),
};

const STAGE_COLORS: [Color32; 5] = [
    Color32::from_rgb(0xE5, 0x48, 0x3B),
    Color32::from_rgb(0x3D, 0x6B, 0xF2),
    Color32::from_rgb(0x2E, 0xA0, 0x5A),
    Color32::from_rgb(0xD9, 0x9A, 0x1E),
    Color32::from_rgb(0x8E, 0x5B, 0xE0),
];

fn pal(ctx: &egui::Context) -> Palette {
    if ctx.theme() == Theme::Dark {
        DARK
    } else {
        LIGHT
    }
}

fn style_for(p: Palette, dark: bool) -> egui::Style {
    use egui::{FontFamily, FontId, TextStyle};
    let mut style = egui::Style {
        text_styles: [
            (
                TextStyle::Heading,
                FontId::new(22.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(15.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(12.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(14.0, FontFamily::Monospace),
            ),
        ]
        .into(),
        ..Default::default()
    };
    style.spacing.button_padding = Vec2::new(16.0, 9.0);
    style.spacing.interact_size.y = 38.0;
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.combo_width = 220.0;

    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.bg;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.extreme_bg_color = p.card;
    v.faint_bg_color = p.raised;
    v.override_text_color = Some(p.ink);
    v.selection.bg_fill = p.accent;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.slider_trailing_fill = true;
    let r = CornerRadius::same(12);
    for (w, fill, stroke) in [
        (&mut v.widgets.inactive, p.raised, p.border),
        (&mut v.widgets.hovered, p.hover, p.line),
        (&mut v.widgets.active, p.accent_soft, p.accent),
        (&mut v.widgets.open, p.card, p.accent),
    ] {
        // bg_fill paints slider rails; weak_bg_fill paints buttons and combo boxes.
        w.bg_fill = p.soft;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0, stroke);
        w.corner_radius = r;
        w.fg_stroke = Stroke::new(1.5, p.ink);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.corner_radius = r;
    v.menu_corner_radius = CornerRadius::same(14);
    v.window_corner_radius = CornerRadius::same(14);
    v.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: p.shadow,
    };
    style.visuals = v;
    style
}

fn install_styles(ctx: &egui::Context) {
    ctx.set_style_of(Theme::Light, style_for(LIGHT, false));
    ctx.set_style_of(Theme::Dark, style_for(DARK, true));
}

/// Where each button's dot sits on the photo and where its dropdown goes,
/// in coordinates of the "Nút bấm" area (from the approved design).
struct Callout {
    button: ButtonId,
    label: &'static str,
    dot: Pos2,
    combo: Pos2,
}

const PHOTO_RECT: (f32, f32, f32, f32) = (259.0, 12.0, 262.0, 510.0);
const CALLOUTS: [Callout; 5] = [
    Callout {
        button: ButtonId::Left,
        label: "Nút trái",
        dot: Pos2::new(334.0, 108.0),
        combo: Pos2::new(0.0, 72.0),
    },
    Callout {
        button: ButtonId::Forward,
        label: "Nút hông trước",
        dot: Pos2::new(263.0, 208.0),
        combo: Pos2::new(0.0, 172.0),
    },
    Callout {
        button: ButtonId::Back,
        label: "Nút hông sau",
        dot: Pos2::new(269.0, 275.0),
        combo: Pos2::new(0.0, 252.0),
    },
    Callout {
        button: ButtonId::Right,
        label: "Nút phải",
        dot: Pos2::new(445.0, 108.0),
        combo: Pos2::new(560.0, 72.0),
    },
    Callout {
        button: ButtonId::Middle,
        label: "Nút giữa",
        dot: Pos2::new(400.0, 139.0),
        combo: Pos2::new(560.0, 152.0),
    },
];
const COMBO_W: f32 = 220.0;
/// Width of the photo-and-dropdowns layout above.
const BUTTONS_W: f32 = 780.0;

fn ctrl(key: &str) -> Action {
    Action::Key(KeyCombo {
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
        key: key.into(),
    })
}

/// Actions offered in each button's dropdown, grouped.
fn action_groups() -> Vec<(&'static str, Vec<Action>)> {
    vec![
        (
            "Chuột",
            vec![
                Action::LeftClick,
                Action::RightClick,
                Action::MiddleClick,
                Action::Forward,
                Action::Back,
                Action::ScrollUp,
                Action::ScrollDown,
            ],
        ),
        (
            "DPI",
            vec![
                Action::DpiUp,
                Action::DpiDown,
                Action::DpiCycle,
                Action::DpiSniper,
            ],
        ),
        (
            "Đa phương tiện",
            vec![
                Action::PlayPause,
                Action::Mute,
                Action::VolumeUp,
                Action::VolumeDown,
                Action::NextTrack,
                Action::PrevTrack,
            ],
        ),
        ("Phím tắt", vec![ctrl("C"), ctrl("V")]),
        ("Khác", vec![Action::Disabled]),
    ]
}

fn action_label(a: &Action) -> String {
    match a {
        Action::LeftClick => "Click trái".into(),
        Action::RightClick => "Click phải".into(),
        Action::MiddleClick => "Click giữa".into(),
        Action::Forward => "Tiến (Forward)".into(),
        Action::Back => "Lùi (Back)".into(),
        Action::ScrollUp => "Cuộn lên".into(),
        Action::ScrollDown => "Cuộn xuống".into(),
        Action::DpiUp => "DPI +".into(),
        Action::DpiDown => "DPI −".into(),
        Action::DpiCycle => "Chuyển vòng DPI".into(),
        Action::DpiSniper => "Giữ DPI thấp (Sniper)".into(),
        Action::PlayPause => "Play/Pause".into(),
        Action::Mute => "Tắt tiếng".into(),
        Action::VolumeUp => "Âm lượng +".into(),
        Action::VolumeDown => "Âm lượng −".into(),
        Action::NextTrack => "Bài tiếp".into(),
        Action::PrevTrack => "Bài trước".into(),
        Action::Key(k) => {
            let mut s = String::new();
            for (on, name) in [
                (k.ctrl, "Ctrl+"),
                (k.shift, "Shift+"),
                (k.alt, "Alt+"),
                (k.meta, "Meta+"),
            ] {
                if on {
                    s.push_str(name);
                }
            }
            s.push_str(&k.key);
            s
        }
        Action::Disabled => "Vô hiệu hoá".into(),
    }
}

fn status_text(p: &Palette, status: &WriteStatus, connected: bool) -> (String, Color32) {
    match status {
        WriteStatus::Idle if connected => ("Đã kết nối".into(), p.good),
        WriteStatus::Idle => ("Chưa kết nối chuột".into(), p.warn),
        WriteStatus::Pending => ("Đang ghi vào chuột…".into(), p.muted),
        WriteStatus::Saved => ("Đã lưu vào chuột".into(), p.good),
        WriteStatus::Failed(WriteError::ProtocolNotCaptured) => {
            ("Chưa ghi được: giao thức chưa được capture".into(), p.warn)
        }
        WriteStatus::Failed(WriteError::Transport(TransportError::PermissionDenied)) => (
            "Không có quyền mở chuột (Linux: xem packaging/99-mchose.rules)".into(),
            p.danger,
        ),
        WriteStatus::Failed(e) => (format!("Ghi thất bại: {e}"), p.danger),
    }
}

/// A soft rounded card holding one section, with title and subtitle.
fn card<R>(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let p = pal(ui.ctx());
    egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(20))
        .inner_margin(egui::Margin::symmetric(26, 24))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 20,
            spread: 0,
            color: p.shadow,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(title).size(19.0).strong());
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(13.5).color(p.muted));
            }
            ui.add_space(12.0);
            ui.spacing_mut().item_spacing.y = 10.0;
            add(ui)
        })
        .inner
}

/// One settings row: label (and optional hint) on the left, control on the right.
fn row(ui: &mut egui::Ui, label: &str, hint: &str, add: impl FnOnce(&mut egui::Ui)) {
    let p = pal(ui.ctx());
    ui.horizontal(|ui| {
        ui.set_min_height(46.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(label);
            if !hint.is_empty() {
                ui.label(RichText::new(hint).size(12.5).color(p.muted));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

fn divider(ui: &mut egui::Ui) {
    let p = pal(ui.ctx());
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), egui::Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, p.border));
}

/// Pill-shaped segmented control. Returns the index clicked, if any.
fn segmented(ui: &mut egui::Ui, labels: &[String], selected: usize) -> Option<usize> {
    let p = pal(ui.ctx());
    let mut clicked = None;
    // Inside a right-aligned row items are laid out right to left, so add
    // them in reverse to keep the options reading left to right.
    let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
    egui::Frame::new()
        .fill(p.soft)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let mut order: Vec<usize> = (0..labels.len()).collect();
            if rtl {
                order.reverse();
            }
            for i in order {
                let on = i == selected;
                let text =
                    RichText::new(&labels[i])
                        .size(14.0)
                        .color(if on { p.ink } else { p.muted });
                let b = egui::Button::new(if on { text.strong() } else { text })
                    .fill(if on { p.card } else { Color32::TRANSPARENT })
                    .stroke(if on {
                        Stroke::new(1.0, p.border)
                    } else {
                        Stroke::NONE
                    })
                    .corner_radius(CornerRadius::same(9))
                    .min_size(Vec2::new(56.0, 32.0));
                if ui.add(b).clicked() {
                    clicked = Some(i);
                }
            }
        });
    clicked
}

/// iOS-style switch. Returns true when flipped.
fn switch(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let p = pal(ui.ctx());
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(46.0, 26.0), egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg = if *on { p.accent } else { p.switch_off };
    ui.painter().rect_filled(rect, CornerRadius::same(13), bg);
    let x = egui::lerp((rect.left() + 13.0)..=(rect.right() - 13.0), t);
    ui.painter().circle_filled(
        Pos2::new(x, rect.center().y + 1.0),
        10.0,
        Color32::from_black_alpha(35),
    );
    ui.painter()
        .circle_filled(Pos2::new(x, rect.center().y), 10.0, Color32::WHITE);
    response.changed()
}

/// Rounded status pill with a coloured dot.
fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    let p = pal(ui.ctx());
    egui::Frame::new()
        .fill(p.card)
        .corner_radius(CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(12, 6))
        .shadow(egui::Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: p.shadow,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (r, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, color);
                ui.label(RichText::new(text).size(13.0).color(p.ink));
            });
        });
}

struct App {
    mouse: Mouse<Box<dyn HidTransport>>,
    connected: bool,
    selected_stage: usize,
    theme: ThemePreference,
    notice: Option<String>,
}

fn initial_theme() -> ThemePreference {
    // MCHOSE_THEME=light|dark is used for README screenshots.
    match std::env::var("MCHOSE_THEME").as_deref() {
        Ok("light") => ThemePreference::Light,
        Ok("dark") => ThemePreference::Dark,
        _ => ThemePreference::System,
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        install_styles(&cc.egui_ctx);
        let theme = initial_theme();
        cc.egui_ctx.set_theme(theme);

        let (transport, model, connected): (Box<dyn HidTransport>, _, bool) =
            match hid::open_first() {
                Some((t, model)) => (Box::new(t), model, true),
                None => (Box::new(Disconnected), &A5_V2_ULTRA, false),
            };
        let mouse = Mouse::new(transport, model);
        let selected_stage = mouse.settings().active_stage;
        App {
            mouse,
            connected,
            selected_stage,
            theme,
            notice: None,
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let p = pal(ui.ctx());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("MCHOSE").size(12.5).strong().color(p.muted));
                ui.label(RichText::new(self.mouse.model().name).size(28.0).strong());
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let options = [
                    ThemePreference::System,
                    ThemePreference::Light,
                    ThemePreference::Dark,
                ];
                let labels = ["Tự động", "Sáng", "Tối"].map(String::from);
                let sel = options.iter().position(|t| *t == self.theme).unwrap_or(0);
                if let Some(i) = segmented(ui, &labels, sel) {
                    self.theme = options[i];
                    ui.ctx().set_theme(self.theme);
                }
            });
        });
        let (text, color) = status_text(&p, self.mouse.status(), self.connected);
        chip(ui, &text, color);
        if !self.connected {
            ui.label(
                RichText::new(
                    "Cắm chuột hoặc receiver rồi mở lại app. Trong lúc chờ, bạn vẫn có thể chỉnh thử ở dưới.",
                )
                .size(13.0)
                .color(p.muted),
            );
        }
    }

    fn buttons_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let p = pal(ui.ctx());
        card(
            ui,
            "Nút bấm",
            "Chọn việc mà mỗi nút trên chuột sẽ làm",
            |ui| {
                let width = ui.available_width();
                let (area, _) =
                    ui.allocate_exact_size(Vec2::new(width, 530.0), egui::Sense::hover());
                // Centre the layout in the card.
                let offset = Vec2::new(((width - BUTTONS_W) / 2.0).max(0.0), 0.0);
                let at = |q: Pos2| area.min + offset + q.to_vec2();
                let (px, py, pw, ph) = PHOTO_RECT;
                let photo_rect = Rect::from_min_size(at(Pos2::new(px, py)), Vec2::new(pw, ph));
                egui::Image::from_bytes("bytes://a5-v2-ultra.png", A5_PHOTO)
                    .paint_at(ui, photo_rect);

                let line = Stroke::new(1.25, p.line);
                for c in &CALLOUTS {
                    let left_side = c.combo.x < 300.0;
                    let end = at(c.combo) + Vec2::new(if left_side { COMBO_W } else { 0.0 }, 44.0);
                    ui.painter().line_segment([end, at(c.dot)], line);
                    ui.painter().circle_filled(end, 3.0, p.line);
                    ui.painter()
                        .circle(at(c.dot), 6.5, p.accent, Stroke::new(2.5, Color32::WHITE));
                }
                for c in &CALLOUTS {
                    let rect = Rect::from_min_size(at(c.combo), Vec2::new(COMBO_W, 66.0));
                    let current = self
                        .mouse
                        .settings()
                        .buttons
                        .get(&c.button)
                        .cloned()
                        .unwrap_or(Action::Disabled);
                    let mut chosen = None;
                    // A child Ui inside the already-allocated area, so the dropdowns
                    // don't push the following sections down.
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                    child.spacing_mut().item_spacing.y = 4.0;
                    child.label(RichText::new(c.label).size(12.5).color(p.muted));
                    ComboBox::from_id_salt(c.label)
                        .width(COMBO_W)
                        .height(480.0)
                        .selected_text(RichText::new(action_label(&current)).strong())
                        .show_ui(&mut child, |ui| {
                            ui.set_min_width(COMBO_W - 12.0);
                            for (group, actions) in action_groups() {
                                ui.add_space(4.0);
                                ui.label(RichText::new(group).size(11.5).strong().color(p.muted));
                                for a in actions {
                                    if ui
                                        .selectable_label(a == current, action_label(&a))
                                        .clicked()
                                    {
                                        chosen = Some(a);
                                    }
                                }
                            }
                        });
                    if let Some(a) = chosen {
                        let _ = self.mouse.assign_button(c.button, a, now);
                    }
                }
            },
        );
    }

    fn dpi_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let p = pal(ui.ctx());
        let stages = self.mouse.settings().dpi_stages.clone();
        let active = self.mouse.settings().active_stage;
        // Importing a profile or restoring defaults can change the stage count.
        self.selected_stage = self.selected_stage.min(stages.len().saturating_sub(1));
        let model = self.mouse.model();
        card(
            ui,
            "DPI",
            "Nút DPI trên chuột xoay vòng qua các mức này. Bấm vào một mức để chỉnh.",
            |ui| {
                let gap = 12.0;
                let w = (ui.available_width() - gap * (stages.len() as f32 - 1.0))
                    / stages.len() as f32;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (i, dpi) in stages.iter().enumerate() {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(w, 84.0), egui::Sense::click());
                        let selected = i == self.selected_stage;
                        let color = STAGE_COLORS[i % STAGE_COLORS.len()];
                        let fill = if selected {
                            p.accent_soft
                        } else if resp.hovered() {
                            p.hover
                        } else {
                            p.soft
                        };
                        let painter = ui.painter();
                        painter.rect(
                            rect,
                            CornerRadius::same(16),
                            fill,
                            if selected {
                                Stroke::new(1.5, p.accent)
                            } else {
                                Stroke::NONE
                            },
                            egui::StrokeKind::Inside,
                        );
                        painter.circle_filled(rect.min + Vec2::new(20.0, 24.0), 5.0, color);
                        painter.text(
                            rect.min + Vec2::new(32.0, 24.0),
                            egui::Align2::LEFT_CENTER,
                            format!("Mức {}", i + 1),
                            egui::FontId::proportional(12.5),
                            p.muted,
                        );
                        if i == active {
                            painter.text(
                                rect.right_top() + Vec2::new(-14.0, 24.0),
                                egui::Align2::RIGHT_CENTER,
                                "đang dùng",
                                egui::FontId::proportional(11.0),
                                p.accent,
                            );
                        }
                        painter.text(
                            rect.min + Vec2::new(16.0, 58.0),
                            egui::Align2::LEFT_CENTER,
                            dpi.to_string(),
                            egui::FontId::proportional(26.0),
                            p.ink,
                        );
                        if resp.clicked() {
                            self.selected_stage = i;
                        }
                    }
                });
                ui.add_space(6.0);
                let mut value = stages[self.selected_stage];
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Mức {}", self.selected_stage + 1)).color(p.muted),
                    );
                    ui.spacing_mut().slider_width = (ui.available_width() - 110.0).max(120.0);
                    let slider = egui::Slider::new(&mut value, model.dpi_min..=model.dpi_max)
                        .step_by(model.dpi_step as f64)
                        .show_value(false);
                    let a = ui.add(slider).changed();
                    let b = ui
                        .add(
                            egui::DragValue::new(&mut value)
                                .range(model.dpi_min..=model.dpi_max)
                                .speed(50),
                        )
                        .changed();
                    if a || b {
                        value = (value / model.dpi_step) * model.dpi_step;
                        let _ = self.mouse.set_dpi_stage(self.selected_stage, value, now);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Nhanh:").size(13.0).color(p.muted));
                    for preset in [400, 800, 1600, 3200] {
                        let b = egui::Button::new(RichText::new(preset.to_string()).size(13.5))
                            .fill(p.soft)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(255))
                            .min_size(Vec2::new(0.0, 30.0));
                        if ui.add(b).clicked() {
                            let _ = self.mouse.set_dpi_stage(self.selected_stage, preset, now);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.selected_stage != active {
                            let b = egui::Button::new(
                                RichText::new("Dùng mức này").color(Color32::WHITE).strong(),
                            )
                            .fill(p.accent)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(255));
                            if ui.add(b).clicked() {
                                let _ = self.mouse.set_active_dpi_stage(self.selected_stage, now);
                            }
                        }
                    });
                });
                divider(ui);
                let mut bt = self.mouse.settings().dpi_over_bluetooth;
                row(
                    ui,
                    "Giữ DPI khi dùng Bluetooth",
                    "Thử nghiệm, cần giao thức Bluetooth của chuột",
                    |ui| {
                        if switch(ui, &mut bt) {
                            self.mouse.set_dpi_over_bluetooth(bt, now);
                        }
                    },
                );
            },
        );
    }

    fn performance_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let s = self.mouse.settings().clone();
        let model = self.mouse.model();
        card(
            ui,
            "Hiệu năng",
            "Để mặc định nếu bạn không chắc",
            |ui| {
                row(
                    ui,
                    "Tần số phản hồi (Hz)",
                    "Cao hơn thì mượt hơn nhưng tốn pin hơn",
                    |ui| {
                        let labels: Vec<String> = model
                            .polling_rates
                            .iter()
                            .map(|hz| hz.to_string())
                            .collect();
                        let sel = model
                            .polling_rates
                            .iter()
                            .position(|&hz| hz == s.polling_hz)
                            .unwrap_or(0);
                        if let Some(i) = segmented(ui, &labels, sel) {
                            let _ = self.mouse.set_polling_rate(model.polling_rates[i], now);
                        }
                    },
                );
                row(
                    ui,
                    "Khoảng cách nhấc (LOD)",
                    "Chuột ngừng nhận khi nhấc cao hơn mức này",
                    |ui| {
                        let lods = [Lod::Mm07, Lod::Mm1, Lod::Mm2];
                        let labels = ["0.7 mm", "1 mm", "2 mm"].map(String::from);
                        let sel = lods.iter().position(|&l| l == s.lod).unwrap_or(1);
                        if let Some(i) = segmented(ui, &labels, sel) {
                            self.mouse.set_lod(lods[i], now);
                        }
                    },
                );
                row(
                    ui,
                    "Debounce",
                    "Tăng lên nếu chuột hay bị double-click",
                    |ui| {
                        let mut ms = s.debounce_ms;
                        ui.label(RichText::new(format!("{ms} ms")).strong());
                        ui.spacing_mut().slider_width = 200.0;
                        if ui
                            .add(
                                egui::Slider::new(&mut ms, 0..=model.max_debounce_ms)
                                    .show_value(false),
                            )
                            .changed()
                        {
                            let _ = self.mouse.set_debounce(ms, now);
                        }
                    },
                );
                divider(ui);
                for (flag, label, hint) in [
                    (
                        SensorFlag::MotionSync,
                        "Motion Sync",
                        "Chuyển động đều hơn, trễ thêm chút xíu",
                    ),
                    (
                        SensorFlag::AngleSnapping,
                        "Angle Snapping",
                        "Làm thẳng nét kéo chuột, nên tắt khi chơi game",
                    ),
                    (
                        SensorFlag::RippleControl,
                        "Ripple Control",
                        "Giảm rung ở DPI rất cao",
                    ),
                ] {
                    let mut on = s.sensor_flag(flag);
                    row(ui, label, hint, |ui| {
                        if switch(ui, &mut on) {
                            self.mouse.set_sensor_flag(flag, on, now);
                        }
                    });
                }
            },
        );
    }

    fn other_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let p = pal(ui.ctx());
        let sleep = self.mouse.settings().sleep_secs;
        card(ui, "Khác", "", |ui| {
            row(ui, "Tự ngủ sau", "Khi dùng không dây", |ui| {
                let options = [
                    (30, "30 giây"),
                    (60, "1 phút"),
                    (300, "5 phút"),
                    (600, "10 phút"),
                ];
                let labels: Vec<String> = options.iter().map(|(_, l)| l.to_string()).collect();
                let sel = options.iter().position(|(s, _)| *s == sleep).unwrap_or(1);
                if let Some(i) = segmented(ui, &labels, sel) {
                    self.mouse.set_sleep_timeout(options[i].0, now);
                }
            });
            divider(ui);
            ui.horizontal(|ui| {
                if ui.button("Xuất profile").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("mchose-profile.json")
                        .save_file()
                    {
                        self.notice = Some(
                            match std::fs::write(&path, export_profile(self.mouse.settings())) {
                                Ok(()) => format!("Đã lưu {}", path.display()),
                                Err(e) => format!("Không lưu được: {e}"),
                            },
                        );
                    }
                }
                if ui.button("Nhập profile").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        let result = std::fs::read_to_string(&path)
                            .map_err(|e| e.to_string())
                            .and_then(|text| import_profile(&text).map_err(|e| e.to_string()));
                        self.notice = Some(match result {
                            Ok(settings) => match self.mouse.replace_settings(settings, now) {
                                Ok(()) => "Đã nhập profile".into(),
                                Err(e) => format!("Profile không hợp với chuột này: {e}"),
                            },
                            Err(e) => format!("Không nhập được: {e}"),
                        });
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = egui::Button::new(RichText::new("Khôi phục mặc định").color(p.danger))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE);
                    if ui.add(b).clicked() {
                        self.mouse.restore_defaults(now);
                    }
                });
            });
            if let Some(n) = &self.notice {
                ui.label(RichText::new(n).size(12.5).color(p.muted));
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal(&ctx).bg))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let margin = ((ui.available_width() - PAGE_WIDTH) / 2.0).max(16.0);
                    ui.horizontal(|ui| {
                        ui.add_space(margin);
                        ui.vertical(|ui| {
                            ui.set_max_width(PAGE_WIDTH.min(ui.available_width() - 16.0));
                            ui.spacing_mut().item_spacing.y = 18.0;
                            ui.add_space(24.0);
                            self.header(ui);
                            self.buttons_section(ui, now);
                            self.dpi_section(ui, now);
                            self.performance_section(ui, now);
                            self.other_section(ui, now);
                            ui.add_space(40.0);
                        });
                    });
                });
            });
        if self.mouse.tick(now) == WriteStatus::Pending {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}

/// Window size, overridable with MCHOSE_WINDOW_SIZE=WIDTHxHEIGHT (used for README screenshots).
fn window_size() -> [f32; 2] {
    std::env::var("MCHOSE_WINDOW_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.parse().ok()?, h.parse().ok()?])
        })
        .unwrap_or([980.0, 1000.0])
}

pub fn run() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("mchose-sense")
            .with_inner_size(window_size())
            .with_min_inner_size([900.0, 600.0]),
        // Set MCHOSE_RENDERER=glow on machines where the default wgpu renderer
        // cannot create a surface (old GPUs, VMs, remote desktops).
        renderer: if std::env::var("MCHOSE_RENDERER").as_deref() == Ok("glow") {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::default()
        },
        ..Default::default()
    };
    eframe::run_native(
        "mchose-sense",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
    .map_err(|e| e.to_string())
}
