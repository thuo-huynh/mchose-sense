# mchose-sense

App desktop (Rust) để cấu hình chuột MCHOSE: DPI, gán nút, polling rate, LOD, debounce,
Motion Sync… trên **một trang cuộn**, tự ghi vào chuột ngay khi bạn ngừng chỉnh (không có nút Lưu).

Model đầu tiên: **A5 V2 Ultra**. Tiếp theo: M5 (kể cả DPI qua Bluetooth, thử nghiệm).

> Trạng thái: giao diện, kiểm tra giá trị, tự ghi và xuất/nhập profile đã chạy.
> Giao thức HID của chuột **chưa được capture**, nên app chưa gửi lệnh nào tới chuột
> (xem [ADR 0001](docs/adr/0001-never-send-uncaptured-bytes.md) và
> [hướng dẫn reverse](docs/reverse-engineering.md)).

## Chạy

```sh
cargo run --release -p mchose-sense            # giao diện
cargo run --release -p mchose-sense -- probe    # liệt kê interface HID của chuột
```

Trên máy ảo, remote desktop hay GPU cũ, nếu cửa sổ không mở được: `MCHOSE_RENDERER=glow`.

### Ảnh chuột

Repo không kèm ảnh sản phẩm của MCHOSE. Đặt ảnh chụp từ trên xuống (nền `#F3F3F6`,
tỉ lệ khoảng 262×495) vào một trong các chỗ sau, app sẽ tự dùng:

- `images/a5-v2-ultra.png` cạnh file chạy, hoặc trong thư mục hiện tại
- `~/.config/mchose-sense/images/a5-v2-ultra.png`

Không có ảnh thì app vẽ khung đơn giản.

### Linux

Cần quyền mở `hidraw`: xem `packaging/99-mchose.rules`.

## Cấu trúc

- `crates/core`: `Mouse` (seam duy nhất mà GUI/CLI dùng), `HidTransport`, mô tả model, settings, profile JSON.
- `crates/app`: GUI egui, transport `hidapi`, lệnh `probe`.
- `tools/webhid-capture.js`: ghi lại lệnh WebHID của M HUB Web.

## Test

```sh
cargo test
```
