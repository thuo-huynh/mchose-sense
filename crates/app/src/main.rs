mod gui;
mod hid;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("probe") => {
            let all = args.iter().any(|a| a == "--all");
            if let Err(e) = hid::probe(all) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some("-h") | Some("--help") => {
            println!("mchose-sense            mở giao diện cấu hình");
            println!("mchose-sense probe     liệt kê interface HID của chuột MCHOSE");
            println!("mchose-sense probe --all   liệt kê mọi thiết bị HID");
        }
        _ => {
            if let Err(e) = gui::run() {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
}
