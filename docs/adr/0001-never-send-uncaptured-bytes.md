# 0001: Chỉ gửi những lệnh đã capture từ app chính hãng

## Bối cảnh

Giao thức cấu hình của chuột MCHOSE không có tài liệu. Gửi byte đoán mò tới chuột có thể ghi
sai cấu hình, làm chuột cần reset, hoặc tệ hơn là chạm vào vùng firmware.

## Quyết định

- `DeviceModel::encode` của một model để `None` cho tới khi giao thức của model đó được capture
  từ M HUB và có fixture.
- Khi `encode` là `None`, `Mouse` vẫn nhận và kiểm tra thay đổi của người dùng nhưng không gửi gì,
  và báo `WriteError::ProtocolNotCaptured` để giao diện hiện rõ lý do.
- Không bao giờ gửi lệnh cập nhật firmware hay bootloader.

## Hệ quả

App dùng được ngay để xem và thử giao diện, nhưng chỉ thật sự ghi vào chuột khi đã có capture.
Mỗi lệnh mới cần một fixture và một test ở seam `Mouse`.
