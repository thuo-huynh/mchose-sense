<p align="center">
  <img src="docs/banner.svg" alt="mchose-sense" width="100%">
</p>

<h3 align="center">Your MCHOSE mouse, set up on one page.<br/>DPI, buttons and polling, without the vendor app.</h3>

<p align="center">
  <a href="https://github.com/thuo-huynh/mchose-sense/releases"><b>Download</b></a> ·
  <a href="#-tiếng-việt">Tiếng Việt</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#questions">Questions</a>
</p>

<p align="center">
  <a href="https://github.com/thuo-huynh/mchose-sense/actions/workflows/release.yml"><img src="https://github.com/thuo-huynh/mchose-sense/actions/workflows/release.yml/badge.svg" alt="Build"></a>
  <a href="https://github.com/thuo-huynh/mchose-sense/releases"><img src="https://img.shields.io/github/v/release/thuo-huynh/mchose-sense?include_prereleases&label=version&color=2155e5" alt="Version"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux-2155e5" alt="Windows, macOS and Linux">
  <img src="https://img.shields.io/badge/free-open%20source-1a7f37" alt="Free and open source">
</p>

<p align="center">
  <img src="docs/screenshots/app.png" width="40%" alt="mchose-sense in light mode">
  <img src="docs/screenshots/app-dark.png" width="40%" alt="mchose-sense in dark mode">
</p>

> **Preview release.** The whole app works, but it does **not write to the mouse yet**: MCHOSE's
> configuration protocol still has to be captured from the official app. Until then mchose-sense
> sends nothing to your mouse and says so at the top of the page.
> [Help capture it](docs/reverse-engineering.md), it takes about ten minutes.

---

## Why

MCHOSE makes great light mice, but setting them up means M HUB: a Windows-only desktop app or a
web page that only works in Chrome and Edge, spread over four tabs. On some models (like the M5) it
can only change DPI over a cable or the 2.4 GHz receiver; over Bluetooth the mouse is stuck on its
default DPI.

mchose-sense is a small native app that puts every setting on **one page**, saves on its own, and
runs on Windows, macOS and Linux.

<table>
<tr>
<td width="50%" valign="top">

### 🖱️ One page, no tabs

Remap a button right next to it on the picture of your mouse. Scroll down for DPI, polling rate and
the rest. There is no Save button: changes go to the mouse a moment after you stop adjusting.

</td>
<td width="50%" valign="top">

### 🔒 Safe by design

mchose-sense only sends commands that were captured from MCHOSE's own app and checked by tests.
It never sends guessed bytes and never touches firmware.

</td>
</tr>
</table>

## What you can do

| | |
|---|---|
| **Remap buttons** | Left, right, middle and both side buttons: clicks, back/forward, scroll, DPI up/down/cycle/sniper, media keys, shortcuts like Ctrl+C, or off. |
| **Set DPI** | Five stages from 50 to 30,000 in steps of 50, each with its own colour. Pick the one in use. |
| **Tune performance** | Polling rate up to 8000 Hz, lift-off distance, debounce, Motion Sync, Angle Snapping, Ripple Control. |
| **Save battery** | Choose when a wireless mouse goes to sleep. |
| **Keep profiles** | Export your setup to a JSON file and import it later. Profiles that don't fit your mouse are refused. |
| **Find your mouse** | `mchose-sense probe` lists the mouse's HID interfaces, VID and PID. |

## Quick start

1. **Download** from [Releases](https://github.com/thuo-huynh/mchose-sense/releases): on Windows the single `mchose-sense-…-windows-x64.exe` (nothing to unzip or install), on macOS and Linux the archive for your system.
2. **Open** `mchose-sense` (`mchose-sense.exe` on Windows).
3. **Plug in** your mouse or its receiver.

> Builds are not signed yet. Windows: **More info → Run anyway**. macOS: right-click the app → **Open**.
> Linux: needs WebKitGTK (`libwebkit2gtk-4.1-0`); allow access to the mouse with [`packaging/99-mchose.rules`](packaging/99-mchose.rules).

## Which mice?

| Mouse | Status |
|---|---|
| **A5 V2 Ultra** | App ready, waiting for the protocol capture. |
| **M5** | Planned, including DPI over Bluetooth (experimental). |
| Other MCHOSE mice | Likely similar. [Open an issue](https://github.com/thuo-huynh/mchose-sense/issues) with the output of `mchose-sense probe`. |

## Questions

<details>
<summary><b>Why doesn't it change my mouse yet?</b></summary>
<br/>
The commands MCHOSE uses are not published. mchose-sense will only send ones copied from the official
app, so the first step is recording them. <a href="docs/reverse-engineering.md">This guide</a> shows how to do it
in your browser with M HUB Web and a small script.
</details>

<details>
<summary><b>Can it break my mouse?</b></summary>
<br/>
It is built not to: no firmware updates, no guessed commands, and every value is checked against what
your model supports before anything is sent.
</details>

<details>
<summary><b>Does it send my data anywhere?</b></summary>
<br/>
No. It talks only to your mouse. No accounts, ads or tracking.
</details>

<details>
<summary><b>Do I still need M HUB?</b></summary>
<br/>
For firmware updates, yes. Everything else is meant to live in mchose-sense.
</details>

## 🇻🇳 Tiếng Việt

**mchose-sense** là app miễn phí để chỉnh chuột MCHOSE ngay trên máy tính (Windows, macOS, Linux),
không cần M HUB: gán nút, chỉnh 5 mức DPI, polling rate, LOD, debounce, Motion Sync… tất cả trên
**một trang**, chỉnh xong là tự lưu.

Đây là **bản xem trước**: giao diện đã dùng được nhưng **chưa ghi vào chuột**, vì giao thức của MCHOSE
chưa được capture. Bạn có thể giúp bằng cách làm theo [hướng dẫn này](docs/reverse-engineering.md)
(khoảng 10 phút, chỉ cần Chrome và M HUB Web).

Tải bản mới nhất ở [Releases](https://github.com/thuo-huynh/mchose-sense/releases).

## For developers

mchose-sense is written in Rust with [Tauri 2](https://tauri.app) and
[hidapi](https://github.com/ruabmbua/hidapi-rs). The window is React, Tailwind CSS and Radix,
in the same style as [Earmate for Sony](https://github.com/thuo-huynh/earmate-for-sony).

```sh
cargo test                                   # Rust tests
(cd crates/app/ui && npm ci && npm test)     # UI tests
(cd crates/app/ui && npm run dev)            # preview the UI in a browser, with a demo mouse
(cd crates/app/ui && npm run build) && cargo run -p mchose-sense   # open the app
cargo run -p mchose-sense -- probe [--all]   # list HID interfaces
```

On Linux, building needs `libwebkit2gtk-4.1-dev`.

| Folder | Inside |
|--------|--------|
| `crates/core` | `Mouse`, the one interface the app uses: settings, validation, auto-save, profiles. Fully tested through a fake HID transport. |
| `crates/app` | The Tauri window, the `hidapi` transport and the `probe` command. `src/bridge.rs` is all the window sees and may ask for. |
| `crates/app/ui` | The window's UI (React, Tailwind CSS, Radix, Motion). |
| `tools/webhid-capture.js` | Records what M HUB Web sends to the mouse. |
| `docs/adr/` | The big decisions, starting with [never sending uncaptured bytes](docs/adr/0001-never-send-uncaptured-bytes.md). |
| `packaging/` | Linux udev rule. |

Planned work lives in [Issues](https://github.com/thuo-huynh/mchose-sense/issues). Pull requests are welcome.

---

<sub>mchose-sense is free software under the <a href="LICENSE">MIT licence</a>. It is an independent project, not
made by or affiliated with MCHOSE. MCHOSE and product names are trademarks of their owners. The product photo is MCHOSE's and is
used only to show which button is which.</sub>
