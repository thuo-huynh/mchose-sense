Bản xem trước của **mchose-sense**, app cấu hình chuột MCHOSE viết bằng Rust.

### Mới trong v0.1.1
- Giao diện mới mềm mại hơn, có chế độ **sáng / tối** (mặc định theo hệ thống, đổi ở góc trên bên phải).
- Ảnh chuột thật, danh sách hành động chia nhóm, nút DPI nhanh.
- Windows: có thêm file `.exe` chạy luôn, không cần giải nén.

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
Linux: cần quyền `hidraw`, xem `99-mchose.rules`.
