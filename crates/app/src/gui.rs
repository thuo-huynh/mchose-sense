//! The single scrolling page: Nút bấm → DPI → Hiệu năng → Khác.
//! Every change goes through `Mouse`, which writes it to the mouse on its own
//! once the user stops adjusting.

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, ComboBox, Pos2, Rect, RichText, Stroke, Vec2};
use mchose_core::device::A5_V2_ULTRA;
use mchose_core::mouse::{Mouse, WriteError, WriteStatus};
use mchose_core::profile::{export_profile, import_profile};
use mchose_core::settings::{Action, ButtonId, KeyCombo, Lod, SensorFlag};
use mchose_core::transport::{Disconnected, HidTransport, TransportError};

use crate::hid;

const PAGE_WIDTH: f32 = 820.0;
const BG: Color32 = Color32::from_rgb(0xF3, 0xF3, 0xF6);
const INK: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);
const MUTED: Color32 = Color32::from_rgb(0x5B, 0x61, 0x6E);
const ACCENT: Color32 = Color32::from_rgb(0x21, 0x55, 0xE5);
const STAGE_COLORS: [Color32; 5] = [
    Color32::from_rgb(0xD9, 0x30, 0x25),
    Color32::from_rgb(0x21, 0x55, 0xE5),
    Color32::from_rgb(0x1A, 0x7F, 0x37),
    Color32::from_rgb(0xB0, 0x7A, 0x00),
    Color32::from_rgb(0x7B, 0x3F, 0xC4),
];

/// Where each button's dot sits on the photo and where its dropdown goes,
/// in page coordinates of the 820×540 "Nút bấm" area (from the approved design).
struct Callout {
    button: ButtonId,
    label: &'static str,
    dot: Pos2,
    combo: Pos2,
}

const PHOTO_RECT: (f32, f32, f32, f32) = (279.0, 20.0, 262.0, 495.0);
const CALLOUTS: [Callout; 5] = [
    Callout { button: ButtonId::Left, label: "Nút trái", dot: Pos2::new(354.0, 108.0), combo: Pos2::new(0.0, 80.0) },
    Callout { button: ButtonId::Forward, label: "Nút hông trước", dot: Pos2::new(283.0, 208.0), combo: Pos2::new(0.0, 180.0) },
    Callout { button: ButtonId::Back, label: "Nút hông sau", dot: Pos2::new(289.0, 275.0), combo: Pos2::new(0.0, 250.0) },
    Callout { button: ButtonId::Right, label: "Nút phải", dot: Pos2::new(465.0, 108.0), combo: Pos2::new(600.0, 80.0) },
    Callout { button: ButtonId::Middle, label: "Nút giữa", dot: Pos2::new(420.0, 139.0), combo: Pos2::new(600.0, 150.0) },
];

fn ctrl(key: &str) -> Action {
    Action::Key(KeyCombo { ctrl: true, shift: false, alt: false, meta: false, key: key.into() })
}

fn action_choices() -> Vec<Action> {
    vec![
        Action::LeftClick,
        Action::RightClick,
        Action::MiddleClick,
        Action::Forward,
        Action::Back,
        Action::ScrollUp,
        Action::ScrollDown,
        Action::DpiUp,
        Action::DpiDown,
        Action::DpiCycle,
        Action::DpiSniper,
        Action::PlayPause,
        Action::Mute,
        Action::VolumeUp,
        Action::VolumeDown,
        Action::NextTrack,
        Action::PrevTrack,
        ctrl("C"),
        ctrl("V"),
        Action::Disabled,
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
            for (on, name) in [(k.ctrl, "Ctrl+"), (k.shift, "Shift+"), (k.alt, "Alt+"), (k.meta, "Meta+")] {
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

fn status_text(status: &WriteStatus, connected: bool) -> (String, Color32) {
    match status {
        WriteStatus::Idle if connected => ("Đã kết nối".into(), MUTED),
        WriteStatus::Idle => ("Chưa kết nối".into(), Color32::from_rgb(0x9A, 0x4B, 0x00)),
        WriteStatus::Pending => ("Đang ghi vào chuột…".into(), MUTED),
        WriteStatus::Saved => ("Đã lưu vào chuột ✓".into(), Color32::from_rgb(0x1A, 0x7F, 0x37)),
        WriteStatus::Failed(WriteError::ProtocolNotCaptured) => (
            "Chưa ghi vào chuột: giao thức chưa được capture".into(),
            Color32::from_rgb(0x9A, 0x4B, 0x00),
        ),
        WriteStatus::Failed(WriteError::Transport(TransportError::PermissionDenied)) => (
            "Không có quyền mở chuột (Linux: cài udev rule trong thư mục packaging/)".into(),
            Color32::from_rgb(0xB3, 0x26, 0x1E),
        ),
        WriteStatus::Failed(e) => (format!("Ghi thất bại: {e}"), Color32::from_rgb(0xB3, 0x26, 0x1E)),
    }
}

/// Top-down product photo, embedded so the app shows the real mouse out of the box.
const A5_PHOTO: &[u8] = include_bytes!("../assets/a5-v2-ultra.png");

const CARD: Color32 = Color32::WHITE;
const BORDER: Color32 = Color32::from_rgb(0xDA, 0xDD, 0xE3);
const SOFT: Color32 = Color32::from_rgb(0xE6, 0xE7, 0xEB);
const GOOD: Color32 = Color32::from_rgb(0x1A, 0x7F, 0x37);
const WARN: Color32 = Color32::from_rgb(0x9A, 0x4B, 0x00);
const DANGER: Color32 = Color32::from_rgb(0xB3, 0x26, 0x1E);

fn apply_theme(ctx: &egui::Context) {
    use egui::{CornerRadius, FontFamily, FontId, TextStyle};
    let mut style = (*ctx.global_style()).clone();
    style.text_styles = [
        (TextStyle::Heading, FontId::new(22.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(14.0, FontFamily::Monospace)),
    ]
    .into();
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.interact_size.y = 36.0;
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.slider_rail_height = 6.0;

    let mut v = egui::Visuals::light();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = CARD;
    v.override_text_color = Some(INK);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    let r = CornerRadius::same(10);
    for (w, fill, stroke) in [
        (&mut v.widgets.inactive, CARD, BORDER),
        (&mut v.widgets.hovered, Color32::from_rgb(0xF7, 0xF8, 0xFA), Color32::from_rgb(0xB8, 0xBE, 0xC9)),
        (&mut v.widgets.active, Color32::from_rgb(0xEE, 0xF1, 0xF7), INK),
        (&mut v.widgets.open, CARD, INK),
    ] {
        // bg_fill paints slider rails and checkboxes; weak_bg_fill paints buttons and combo boxes.
        w.bg_fill = SOFT;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0, stroke);
        w.corner_radius = r;
        w.fg_stroke = Stroke::new(1.5, INK);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, SOFT);
    v.slider_trailing_fill = true;
    v.widgets.noninteractive.corner_radius = r;
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_corner_radius = CornerRadius::same(12);
    style.visuals = v;
    ctx.set_global_style(style);
}

/// A white rounded card holding one section.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::same(22))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn section_title(ui: &mut egui::Ui, title: &str, hint: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(18.0).strong());
        if !hint.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(hint).size(13.0).color(MUTED));
            });
        }
    });
}

/// One settings row: label on the left, control on the right.
fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(40.0);
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

/// Pill-shaped segmented control. Returns the index clicked, if any.
fn segmented(ui: &mut egui::Ui, labels: &[String], selected: usize) -> Option<usize> {
    let mut clicked = None;
    egui::Frame::new()
        .fill(SOFT)
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // Inside a right-aligned row items are laid out right to left, so add
            // them in reverse to keep the options reading left to right.
            let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
            ui.horizontal(|ui| {
                let mut order: Vec<usize> = (0..labels.len()).collect();
                if rtl {
                    order.reverse();
                }
                for i in order {
                    let label = &labels[i];
                    let on = i == selected;
                    let text = RichText::new(label).size(14.0).color(if on { INK } else { MUTED });
                    let text = if on { text.strong() } else { text };
                    let b = egui::Button::new(text)
                        .fill(if on { CARD } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(8))
                        .min_size(Vec2::new(56.0, 30.0));
                    if ui.add(b).clicked() {
                        clicked = Some(i);
                    }
                }
            });
        });
    clicked
}

/// iOS-style switch. Returns true when flipped.
fn switch(ui: &mut egui::Ui, on: &mut bool) -> bool {
    let size = Vec2::new(44.0, 24.0);
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg = if *on { ACCENT } else { Color32::from_rgb(0xC9, 0xCD, 0xD5) };
    ui.painter().rect_filled(rect, egui::CornerRadius::same(12), bg);
    let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
    ui.painter().circle_filled(Pos2::new(x, rect.center().y), 9.0, Color32::WHITE);
    response.changed()
}

fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(egui::CornerRadius::same(255))
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.5).color(color));
        });
}

struct App {
    mouse: Mouse<Box<dyn HidTransport>>,
    connected: bool,
    selected_stage: usize,
    notice: Option<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx);

        let (transport, model, connected): (Box<dyn HidTransport>, _, bool) = match hid::open_first() {
            Some((t, model)) => (Box::new(t), model, true),
            None => (Box::new(Disconnected), &A5_V2_ULTRA, false),
        };
        let mouse = Mouse::new(transport, model);
        let selected_stage = mouse.settings().active_stage;
        App { mouse, connected, selected_stage, notice: None }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("MCHOSE").size(13.0).strong().color(MUTED));
            ui.label(RichText::new(self.mouse.model().name).size(26.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (text, color) = status_text(self.mouse.status(), self.connected);
                chip(ui, &text, color);
                if self.connected {
                    chip(ui, "Đã kết nối", GOOD);
                }
            });
        });
        if !self.connected {
            ui.label(
                RichText::new(
                    "Chưa thấy chuột. Cắm chuột hoặc receiver, rồi chạy `mchose-sense probe` để lấy VID:PID. \
                     Bạn vẫn có thể chỉnh thử trên giao diện.",
                )
                .size(13.0)
                .color(MUTED),
            );
        }
    }

    fn buttons_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        section_title(ui, "Nút bấm", "Chọn hành động cho từng nút");
        let (area, _) = ui.allocate_exact_size(Vec2::new(PAGE_WIDTH, 540.0), egui::Sense::hover());
        let at = |p: Pos2| area.min + p.to_vec2();
        let (px, py, pw, ph) = PHOTO_RECT;
        let photo_rect = Rect::from_min_size(at(Pos2::new(px, py)), Vec2::new(pw, ph));
        egui::Image::from_bytes("bytes://a5-v2-ultra.png", A5_PHOTO).paint_at(ui, photo_rect);

        let line = Stroke::new(1.5, Color32::from_rgb(0x9A, 0xA0, 0xAB));
        for c in &CALLOUTS {
            let left_side = c.combo.x < 300.0;
            let anchor = Pos2::new(if left_side { c.combo.x + 220.0 } else { c.combo.x }, c.combo.y + 38.0);
            ui.painter().line_segment([at(anchor), at(c.dot)], line);
            ui.painter().circle(at(c.dot), 6.0, INK, Stroke::new(2.0, Color32::WHITE));
        }
        for c in &CALLOUTS {
            let rect = Rect::from_min_size(at(c.combo), Vec2::new(220.0, 64.0));
            let current = self.mouse.settings().buttons.get(&c.button).cloned().unwrap_or(Action::Disabled);
            let mut chosen = None;
            // A child Ui placed inside the already-allocated area, so the
            // dropdowns don't push the following sections down.
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            child.spacing_mut().item_spacing.y = 4.0;
            child.label(RichText::new(c.label).size(12.5).color(MUTED));
            ComboBox::from_id_salt(c.label)
                .width(220.0)
                .height(420.0)
                .selected_text(RichText::new(action_label(&current)).strong())
                .show_ui(&mut child, |ui| {
                    for a in action_choices() {
                        if ui.selectable_label(a == current, action_label(&a)).clicked() {
                            chosen = Some(a);
                        }
                    }
                });
            if let Some(a) = chosen {
                let _ = self.mouse.assign_button(c.button, a, now);
            }
        }
    }

    fn dpi_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let stages = self.mouse.settings().dpi_stages.clone();
        let active = self.mouse.settings().active_stage;
        // Importing a profile or restoring defaults can change the stage count.
        self.selected_stage = self.selected_stage.min(stages.len().saturating_sub(1));
        let model = self.mouse.model();
        card(ui, |ui| {
            section_title(ui, "DPI", "Nút DPI trên chuột xoay vòng qua các mức này");
            ui.add_space(4.0);
            let gap = 10.0;
            let w = (ui.available_width() - gap * (stages.len() as f32 - 1.0)) / stages.len() as f32;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (i, dpi) in stages.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 76.0), egui::Sense::click());
                    let selected = i == self.selected_stage;
                    let p = ui.painter();
                    let fill = if selected { Color32::from_rgb(0xF7, 0xF8, 0xFA) } else { CARD };
                    let stroke = if selected {
                        Stroke::new(2.0, INK)
                    } else if resp.hovered() {
                        Stroke::new(1.0, Color32::from_rgb(0xB8, 0xBE, 0xC9))
                    } else {
                        Stroke::new(1.0, BORDER)
                    };
                    p.rect(rect, egui::CornerRadius::same(14), fill, stroke, egui::StrokeKind::Inside);
                    let color = STAGE_COLORS[i % STAGE_COLORS.len()];
                    p.circle_filled(rect.min + Vec2::new(20.0, 22.0), 5.0, color);
                    p.text(
                        rect.min + Vec2::new(32.0, 22.0),
                        egui::Align2::LEFT_CENTER,
                        format!("Mức {}", i + 1),
                        egui::FontId::proportional(12.5),
                        MUTED,
                    );
                    if i == active {
                        p.text(
                            rect.right_top() + Vec2::new(-14.0, 22.0),
                            egui::Align2::RIGHT_CENTER,
                            "Đang dùng",
                            egui::FontId::proportional(11.5),
                            ACCENT,
                        );
                    }
                    p.text(
                        rect.min + Vec2::new(14.0, 52.0),
                        egui::Align2::LEFT_CENTER,
                        dpi.to_string(),
                        egui::FontId::proportional(24.0),
                        INK,
                    );
                    if resp.clicked() {
                        self.selected_stage = i;
                    }
                }
            });
            ui.add_space(6.0);
            let mut value = stages[self.selected_stage];
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Mức {}", self.selected_stage + 1)).color(MUTED));
                ui.spacing_mut().slider_width = ui.available_width() - 120.0;
                let slider = egui::Slider::new(&mut value, model.dpi_min..=model.dpi_max)
                    .step_by(model.dpi_step as f64)
                    .show_value(false);
                let a = ui.add(slider).changed();
                let b = ui
                    .add(egui::DragValue::new(&mut value).range(model.dpi_min..=model.dpi_max).speed(50))
                    .changed();
                if a || b {
                    value = (value / model.dpi_step) * model.dpi_step;
                    let _ = self.mouse.set_dpi_stage(self.selected_stage, value, now);
                }
            });
            ui.horizontal(|ui| {
                let is_active = self.selected_stage == active;
                if ui.add_enabled(!is_active, egui::Button::new("Dùng mức này ngay")).clicked() {
                    let _ = self.mouse.set_active_dpi_stage(self.selected_stage, now);
                }
            });
            ui.separator();
            let mut bt = self.mouse.settings().dpi_over_bluetooth;
            row(ui, "Dùng cùng DPI khi kết nối Bluetooth", |ui| {
                if switch(ui, &mut bt) {
                    self.mouse.set_dpi_over_bluetooth(bt, now);
                }
                ui.label(RichText::new("thử nghiệm").size(12.0).color(WARN));
            });
        });
    }

    fn performance_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let s = self.mouse.settings().clone();
        let model = self.mouse.model();
        card(ui, |ui| {
            section_title(ui, "Hiệu năng", "");
            row(ui, "Tần số phản hồi (Hz)", |ui| {
                let labels: Vec<String> = model.polling_rates.iter().map(|hz| hz.to_string()).collect();
                let sel = model.polling_rates.iter().position(|&hz| hz == s.polling_hz).unwrap_or(0);
                if let Some(i) = segmented(ui, &labels, sel) {
                    let _ = self.mouse.set_polling_rate(model.polling_rates[i], now);
                }
            });
            row(ui, "Khoảng cách nhấc (LOD)", |ui| {
                let lods = [Lod::Mm07, Lod::Mm1, Lod::Mm2];
                let labels = ["0.7 mm", "1 mm", "2 mm"].map(String::from);
                let sel = lods.iter().position(|&l| l == s.lod).unwrap_or(1);
                if let Some(i) = segmented(ui, &labels, sel) {
                    self.mouse.set_lod(lods[i], now);
                }
            });
            row(ui, "Debounce", |ui| {
                let mut ms = s.debounce_ms;
                ui.label(RichText::new(format!("{ms} ms")).strong());
                ui.spacing_mut().slider_width = 240.0;
                if ui.add(egui::Slider::new(&mut ms, 0..=model.max_debounce_ms).show_value(false)).changed() {
                    let _ = self.mouse.set_debounce(ms, now);
                }
            });
            ui.separator();
            for (flag, label) in [
                (SensorFlag::MotionSync, "Motion Sync"),
                (SensorFlag::AngleSnapping, "Angle Snapping"),
                (SensorFlag::RippleControl, "Ripple Control"),
            ] {
                let mut on = s.sensor_flag(flag);
                row(ui, label, |ui| {
                    if switch(ui, &mut on) {
                        self.mouse.set_sensor_flag(flag, on, now);
                    }
                });
            }
        });
    }

    fn other_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        let sleep = self.mouse.settings().sleep_secs;
        card(ui, |ui| {
            section_title(ui, "Khác", "");
            row(ui, "Tự ngủ sau", |ui| {
                let options = [(30, "30 giây"), (60, "1 phút"), (300, "5 phút"), (600, "10 phút")];
                let labels: Vec<String> = options.iter().map(|(_, l)| l.to_string()).collect();
                let sel = options.iter().position(|(s, _)| *s == sleep).unwrap_or(1);
                if let Some(i) = segmented(ui, &labels, sel) {
                    self.mouse.set_sleep_timeout(options[i].0, now);
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Xuất profile").clicked() {
                    if let Some(path) = rfd::FileDialog::new().set_file_name("mchose-profile.json").save_file() {
                        self.notice = Some(match std::fs::write(&path, export_profile(self.mouse.settings())) {
                            Ok(()) => format!("Đã lưu {}", path.display()),
                            Err(e) => format!("Không lưu được: {e}"),
                        });
                    }
                }
                if ui.button("Nhập profile").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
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
                    let b = egui::Button::new(RichText::new("Khôi phục mặc định").color(DANGER))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0xE5, 0xB4, 0xB0)));
                    if ui.add(b).clicked() {
                        self.mouse.restore_defaults(now);
                    }
                });
            });
            if let Some(n) = &self.notice {
                ui.label(RichText::new(n).size(12.5).color(MUTED));
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let margin = ((ui.available_width() - PAGE_WIDTH) / 2.0).max(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(margin);
                    ui.vertical(|ui| {
                        ui.set_max_width(PAGE_WIDTH);
                        ui.spacing_mut().item_spacing.y = 16.0;
                        ui.add_space(20.0);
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
        .unwrap_or([960.0, 1000.0])
}

pub fn run() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("mchose-sense")
            .with_inner_size(window_size()),
        // Set MCHOSE_RENDERER=glow on machines where the default wgpu renderer
        // cannot create a surface (old GPUs, VMs, remote desktops).
        renderer: if std::env::var("MCHOSE_RENDERER").as_deref() == Ok("glow") {
            eframe::Renderer::Glow
        } else {
            eframe::Renderer::default()
        },
        ..Default::default()
    };
    eframe::run_native("mchose-sense", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
        .map_err(|e| e.to_string())
}
