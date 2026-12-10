Bản xem trước của **mchose-sense**, app cấu hình chuột MCHOSE viết bằng Rust.

### Mới trong v0.1.2
- Giao diện làm lại hoàn toàn theo phong cách Earmate: ảnh chuột trên quầng sáng tím, các nút được đánh số ngay trên ảnh, thẻ bo tròn, chế độ **sáng / tối / theo hệ thống**.
- Windows: file `.exe` chạy luôn, không cần cài (cần WebView2, Windows 10/11 đã có sẵn).

### Đã có
- Giao diện một trang: gán nút trên ảnh chuột, 5 mức DPI (50 – 30.000, bước 50), polling rate, LOD, debounce, Motion Sync / Angle Snapping / Ripple Control, thời gian ngủ.
- Tự ghi 300 ms sau lần chỉnh cuối, không có nút Lưu.
- Xuất / nhập profile JSON (có kiểm tra theo giới hạn của chuột), khôi phục mặc định.
- `mchose-sense probe`: liệt kê interface HID để tìm VID:PID của chuột.

### Chưa có
- **Chưa ghi được vào chuột thật**: giao thức HID của A5 V2 Ultra chưa được capture. App không gửi byte đoán mò (xem ADR 0001). Cách giúp capture: `docs/reverse-engineering.md`.
- Hỗ trợ M5 và DPI qua Bluetooth.

### Cách dùng
Windows: tải file `.exe` và chạy. Các hệ khác: giải nén, chạy `mchose-sense`.
macOS: bản build chưa được ký, lần đầu mở bằng chuột phải → Open.
Linux: cần WebKitGTK (`libwebkit2gtk-4.1-0`) và quyền `hidraw`, xem `99-mchose.rules`.
