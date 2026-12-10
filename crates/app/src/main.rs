//! mchose-sense: configure MCHOSE mice.
//!
//! The window is a Tauri web view running the React UI in `ui/`. It calls the `state` and `act`
//! commands and listens for `state` events; `bridge.rs` is everything it sees and may ask for.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod hid;

use std::sync::Mutex;
use std::time::{Duration, Instant};

use mchose_core::device::A5_V2_ULTRA;
use mchose_core::mouse::Mouse;
use mchose_core::profile::{export_profile, import_profile};
use mchose_core::transport::{Disconnected, HidTransport};
use tauri::{AppHandle, Emitter, Manager, State};

use bridge::{Action, Snapshot};

type Transport = Box<dyn HidTransport + Send>;

struct App {
    mouse: Mutex<Mouse<Transport>>,
    connected: bool,
}

impl App {
    fn snapshot(&self) -> Snapshot {
        bridge::snapshot(&self.mouse.lock().unwrap(), self.connected)
    }
}

fn publish(handle: &AppHandle) {
    let _ = handle.emit("state", handle.state::<App>().snapshot());
}

#[tauri::command]
fn state(app: State<'_, App>) -> Snapshot {
    app.snapshot()
}

#[tauri::command]
fn act(action: Action, app: State<'_, App>, handle: AppHandle) -> Result<(), String> {
    let result = bridge::apply(&mut app.mouse.lock().unwrap(), action, Instant::now());
    publish(&handle);
    result.map_err(|e| e.to_string())
}

/// Saves the settings to a JSON file the user picks. Returns the file's path, or None if cancelled.
#[tauri::command]
async fn save_profile(app: State<'_, App>) -> Result<Option<String>, String> {
    let text = export_profile(app.mouse.lock().unwrap().settings());
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_file_name("mchose-profile.json")
        .add_filter("JSON", &["json"])
        .save_file()
        .await
    else {
        return Ok(None);
    };
    std::fs::write(file.path(), text).map_err(|e| e.to_string())?;
    Ok(Some(file.path().display().to_string()))
}

/// Loads settings from a JSON file the user picks. Returns false if cancelled.
#[tauri::command]
async fn open_profile(app: State<'_, App>, handle: AppHandle) -> Result<bool, String> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
        .await
    else {
        return Ok(false);
    };
    let text = std::fs::read_to_string(file.path()).map_err(|e| e.to_string())?;
    let settings = import_profile(&text).map_err(|e| e.to_string())?;
    let result = app
        .mouse
        .lock()
        .unwrap()
        .replace_settings(settings, Instant::now());
    publish(&handle);
    result.map(|()| true).map_err(|e| e.to_string())
}

/// Opens the project's page on GitHub.
#[tauri::command]
fn open_source() {
    let url = "https://github.com/thuo-huynh/mchose-sense";
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn run_window() {
    let (transport, model, connected): (Transport, _, bool) = match hid::open_first() {
        Some((t, model)) => (Box::new(t), model, true),
        None => (Box::new(Disconnected), &A5_V2_ULTRA, false),
    };
    let app = App {
        mouse: Mutex::new(Mouse::new(transport, model)),
        connected,
    };

    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            state,
            act,
            save_profile,
            open_profile,
            open_source
        ])
        .setup(|app| {
            // Auto-apply: the mouse writes pending changes once the user stops adjusting.
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(50));
                let app = handle.state::<App>();
                let changed = {
                    let mut mouse = app.mouse.lock().unwrap();
                    let before = mouse.status().clone();
                    mouse.tick(Instant::now()) != before
                };
                if changed {
                    publish(&handle);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the window failed to start");
}

/// Windows: the exe has no console of its own, so print to the terminal it was started from.
fn attach_console() {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::System::Console::AttachConsole(
            windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("probe") => {
            attach_console();
            let all = args.iter().any(|a| a == "--all");
            if let Err(e) = hid::probe(all) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("-h") | Some("--help") => {
            attach_console();
            println!("mchose-sense            mở giao diện cấu hình");
            println!("mchose-sense probe     liệt kê interface HID của chuột MCHOSE");
            println!("mchose-sense probe --all   liệt kê mọi thiết bị HID");
        }
        _ => run_window(),
    }
}
