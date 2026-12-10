//! The single scrolling page: Nút bấm → DPI → Hiệu năng → Khác.
//! Every change goes through `Mouse`, which writes it to the mouse on its own
//! once the user stops adjusting.

use std::path::PathBuf;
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
        WriteStatus::Idle => ("Chưa nhận diện được chuột".into(), Color32::from_rgb(0x9A, 0x4B, 0x00)),
        WriteStatus::Pending => ("Đang ghi vào chuột…".into(), MUTED),
        WriteStatus::Saved => ("Đã lưu vào chuột ✓".into(), Color32::from_rgb(0x1A, 0x7F, 0x37)),
        WriteStatus::Failed(WriteError::ProtocolNotCaptured) => (
            "Chưa ghi được: giao thức của chuột này chưa được capture".into(),
            Color32::from_rgb(0x9A, 0x4B, 0x00),
        ),
        WriteStatus::Failed(WriteError::Transport(TransportError::PermissionDenied)) => (
            "Không có quyền mở chuột (Linux: cài udev rule trong thư mục packaging/)".into(),
            Color32::from_rgb(0xB3, 0x26, 0x1E),
        ),
        WriteStatus::Failed(e) => (format!("Ghi thất bại: {e}"), Color32::from_rgb(0xB3, 0x26, 0x1E)),
    }
}

/// Optional product photo, looked up at runtime so the repo does not ship
/// MCHOSE's artwork. See README for where to put it.
fn photo_path(model_file: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("images").join(model_file));
        }
    }
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        candidates.push(PathBuf::from(home).join(".config/mchose-sense/images").join(model_file));
    }
    candidates.push(PathBuf::from("images").join(model_file));
    candidates.into_iter().find(|p| p.is_file()).and_then(|p| p.canonicalize().ok())
}

/// Vector stand-in for the product photo: a top-down mouse traced from the
/// design mock-up (220×380 units), scaled into `rect`.
fn draw_mouse_outline(painter: &egui::Painter, rect: Rect) {
    let sx = rect.width() / 220.0;
    let sy = rect.height() / 380.0;
    let p = |x: f32, y: f32| Pos2::new(rect.min.x + x * sx, rect.min.y + y * sy);
    let cubic = |pts: &mut Vec<Pos2>, a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)| {
        for i in 0..=16 {
            let t = i as f32 / 16.0;
            let u = 1.0 - t;
            let x = u * u * u * a.0 + 3.0 * u * u * t * b.0 + 3.0 * u * t * t * c.0 + t * t * t * d.0;
            let y = u * u * u * a.1 + 3.0 * u * u * t * b.1 + 3.0 * u * t * t * c.1 + t * t * t * d.1;
            pts.push(p(x, y));
        }
    };
    let mut body = Vec::new();
    cubic(&mut body, (110.0, 10.0), (50.0, 10.0), (28.0, 60.0), (28.0, 130.0));
    cubic(&mut body, (30.0, 280.0), (32.0, 345.0), (70.0, 372.0), (110.0, 372.0));
    cubic(&mut body, (110.0, 372.0), (150.0, 372.0), (188.0, 345.0), (190.0, 280.0));
    cubic(&mut body, (192.0, 130.0), (192.0, 60.0), (170.0, 10.0), (110.0, 10.0));
    let edge = Stroke::new(2.0, Color32::from_rgb(0xC4, 0xC8, 0xD0));
    let seam = Stroke::new(1.5, Color32::from_rgb(0x2A, 0x2D, 0x34));
    // Side buttons sit under the body's left edge.
    for y in [118.0, 168.0] {
        painter.rect(
            Rect::from_min_max(p(6.0, y), p(32.0, y + 40.0)),
            egui::CornerRadius::same(4),
            Color32::from_rgb(0xE6, 0xE7, 0xEB),
            edge,
            egui::StrokeKind::Inside,
        );
    }
    painter.add(egui::Shape::convex_polygon(body, Color32::WHITE, edge));
    painter.line_segment([p(110.0, 10.0), p(110.0, 150.0)], seam);
    let mut split = Vec::new();
    for i in 0..=16 {
        let t = i as f32 / 16.0;
        let u = 1.0 - t;
        split.push(p(u * u * 28.0 + 2.0 * u * t * 110.0 + t * t * 192.0, u * u * 150.0 + 2.0 * u * t * 176.0 + t * t * 150.0));
    }
    painter.add(egui::Shape::line(split, seam));
    painter.rect_filled(Rect::from_min_max(p(98.0, 48.0), p(122.0, 100.0)), egui::CornerRadius::same(12), INK);
}

struct App {
    mouse: Mouse<Box<dyn HidTransport>>,
    connected: bool,
    selected_stage: usize,
    photo: Option<String>,
    notice: Option<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = BG;
        visuals.selection.bg_fill = ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        cc.egui_ctx.set_visuals(visuals);

        let (transport, model, connected): (Box<dyn HidTransport>, _, bool) = match hid::open_first() {
            Some((t, model)) => (Box::new(t), model, true),
            None => (Box::new(Disconnected), &A5_V2_ULTRA, false),
        };
        let mouse = Mouse::new(transport, model);
        let selected_stage = mouse.settings().active_stage;
        App {
            mouse,
            connected,
            selected_stage,
            photo: photo_path("a5-v2-ultra.png").map(|p| format!("file://{}", p.display())),
            notice: None,
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(self.mouse.model().name).size(22.0).strong().color(INK));
                let (text, color) = status_text(self.mouse.status(), self.connected);
                ui.label(RichText::new(text).size(13.0).color(color));
            });
        });
        if !self.connected {
            ui.label(
                RichText::new(
                    "Chạy `mchose-sense probe` khi đã cắm chuột rồi gửi kết quả VID:PID để thêm hỗ trợ. \
                     Bạn vẫn có thể chỉnh thử trên giao diện.",
                )
                .size(12.0)
                .color(MUTED),
            );
        }
    }

    fn buttons_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        ui.label(RichText::new("Nút bấm").size(17.0).strong().color(INK));
        let (area, _) = ui.allocate_exact_size(Vec2::new(PAGE_WIDTH, 540.0), egui::Sense::hover());
        let at = |p: Pos2| area.min + p.to_vec2();
        let (px, py, pw, ph) = PHOTO_RECT;
        let photo_rect = Rect::from_min_size(at(Pos2::new(px, py)), Vec2::new(pw, ph));
        match &self.photo {
            Some(uri) => {
                egui::Image::new(uri.as_str()).paint_at(ui, photo_rect);
            }
            None => draw_mouse_outline(ui.painter(), photo_rect),
        }
        let line = Stroke::new(1.5, Color32::from_rgb(0x9A, 0xA0, 0xAB));
        for c in &CALLOUTS {
            let left_side = c.combo.x < 300.0;
            let anchor = Pos2::new(if left_side { c.combo.x + 220.0 } else { c.combo.x }, c.combo.y + 28.0);
            ui.painter().line_segment([at(anchor), at(c.dot)], line);
            ui.painter().circle(at(c.dot), 6.0, INK, Stroke::new(2.0, Color32::WHITE));
        }
        for c in &CALLOUTS {
            let rect = Rect::from_min_size(at(c.combo), Vec2::new(220.0, 56.0));
            let current = self.mouse.settings().buttons.get(&c.button).cloned().unwrap_or(Action::Disabled);
            let mut chosen = None;
            // A child Ui placed inside the already-allocated area, so the
            // dropdowns don't push the following sections down.
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            child.label(RichText::new(c.label).size(12.0).color(MUTED));
            ComboBox::from_id_salt(c.label)
                .width(210.0)
                .selected_text(action_label(&current))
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
        ui.label(RichText::new("DPI").size(17.0).strong().color(INK));
        ui.label(RichText::new("Nút DPI trên chuột xoay vòng qua các mức này").size(13.0).color(MUTED));
        let stages = self.mouse.settings().dpi_stages.clone();
        let active = self.mouse.settings().active_stage;
        // Importing a profile or restoring defaults can change the stage count.
        self.selected_stage = self.selected_stage.min(stages.len().saturating_sub(1));
        ui.horizontal(|ui| {
            for (i, dpi) in stages.iter().enumerate() {
                let selected = i == self.selected_stage;
                let text = RichText::new(format!("Mức {}{}\n{}", i + 1, if i == active { " ●" } else { "" }, dpi))
                    .size(16.0)
                    .color(if selected { INK } else { MUTED });
                let button = egui::Button::new(text)
                    .min_size(Vec2::new(150.0, 56.0))
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(2.0, if selected { INK } else { STAGE_COLORS[i % 5] }));
                if ui.add(button).clicked() {
                    self.selected_stage = i;
                }
            }
        });
        let model = self.mouse.model();
        let mut value = stages[self.selected_stage];
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = PAGE_WIDTH - 220.0;
            let changed = ui
                .add(egui::Slider::new(&mut value, model.dpi_min..=model.dpi_max).step_by(model.dpi_step as f64))
                .changed();
            if changed {
                let _ = self.mouse.set_dpi_stage(self.selected_stage, value, now);
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Dùng mức này ngay").clicked() {
                let _ = self.mouse.set_active_dpi_stage(self.selected_stage, now);
            }
            let mut bt = self.mouse.settings().dpi_over_bluetooth;
            if ui.checkbox(&mut bt, "Dùng cùng DPI này khi kết nối Bluetooth (thử nghiệm)").changed() {
                self.mouse.set_dpi_over_bluetooth(bt, now);
            }
        });
    }

    fn performance_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        ui.label(RichText::new("Hiệu năng").size(17.0).strong().color(INK));
        let s = self.mouse.settings().clone();
        let model = self.mouse.model();
        ui.horizontal(|ui| {
            ui.label("Tần số phản hồi (Hz)");
            for &hz in model.polling_rates {
                if ui.selectable_label(s.polling_hz == hz, hz.to_string()).clicked() {
                    let _ = self.mouse.set_polling_rate(hz, now);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Khoảng cách nhấc (LOD)");
            for (lod, label) in [(Lod::Mm07, "0.7 mm"), (Lod::Mm1, "1 mm"), (Lod::Mm2, "2 mm")] {
                if ui.selectable_label(s.lod == lod, label).clicked() {
                    self.mouse.set_lod(lod, now);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Debounce");
            let mut ms = s.debounce_ms;
            if ui.add(egui::Slider::new(&mut ms, 0..=model.max_debounce_ms).suffix(" ms")).changed() {
                let _ = self.mouse.set_debounce(ms, now);
            }
        });
        for (flag, label) in [
            (SensorFlag::MotionSync, "Motion Sync"),
            (SensorFlag::AngleSnapping, "Angle Snapping"),
            (SensorFlag::RippleControl, "Ripple Control"),
        ] {
            let mut on = s.sensor_flag(flag);
            if ui.checkbox(&mut on, label).changed() {
                self.mouse.set_sensor_flag(flag, on, now);
            }
        }
    }

    fn other_section(&mut self, ui: &mut egui::Ui, now: Instant) {
        ui.label(RichText::new("Khác").size(17.0).strong().color(INK));
        let sleep = self.mouse.settings().sleep_secs;
        ui.horizontal(|ui| {
            ui.label("Tự ngủ sau");
            for (secs, label) in [(30, "30 giây"), (60, "1 phút"), (300, "5 phút")] {
                if ui.selectable_label(sleep == secs, label).clicked() {
                    self.mouse.set_sleep_timeout(secs, now);
                }
            }
        });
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
            if ui.button(RichText::new("Khôi phục mặc định").color(Color32::from_rgb(0xB3, 0x26, 0x1E))).clicked() {
                self.mouse.restore_defaults(now);
            }
        });
        if let Some(n) = &self.notice {
            ui.label(RichText::new(n).size(12.0).color(MUTED));
        }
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
                        ui.spacing_mut().item_spacing.y = 12.0;
                        self.header(ui);
                        ui.add_space(24.0);
                        self.buttons_section(ui, now);
                        ui.separator();
                        self.dpi_section(ui, now);
                        ui.separator();
                        self.performance_section(ui, now);
                        ui.separator();
                        self.other_section(ui, now);
                        ui.add_space(48.0);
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
        .unwrap_or([900.0, 900.0])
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
