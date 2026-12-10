# Reverse giao thức HID của chuột MCHOSE

Giao thức cấu hình của MCHOSE không được công bố. `mchose-sense` chỉ gửi những lệnh
đã được **capture từ app chính hãng** và lưu thành fixture (xem ADR 0001).

## 1. Tìm interface cấu hình

Cắm chuột (dây hoặc receiver), rồi chạy:

```sh
mchose-sense probe          # chỉ thiết bị MCHOSE / interface vendor
mchose-sense probe --all    # mọi thiết bị HID
```

Dòng có `usage page` từ `0xff00` trở lên (đánh dấu `<- vendor`) thường là interface cấu hình.
Ghi lại `VID:PID`, số interface và usage page cho từng kiểu kết nối (dây, receiver 2.4 GHz, Bluetooth).

## 2. Capture lệnh từ M HUB Web (khuyên dùng)

M HUB Web (https://www.mchose.com.cn/#/) nói chuyện với chuột qua WebHID, nên có thể
ghi lại toàn bộ byte ngay trong Chrome/Edge, không cần USBPcap:

1. Mở M HUB Web, mở DevTools (F12) → tab Console.
2. Dán toàn bộ nội dung `tools/webhid-capture.js` và Enter.
3. Kết nối chuột trong M HUB.
4. Với **từng** thay đổi, chỉ đổi đúng một thứ:
   ```js
   mchoseMark("dpi stage 2: 800 -> 1600")
   ```
   rồi đổi giá trị đó trong M HUB.
5. Gõ `mchoseDump()` để copy log JSON, lưu vào `fixtures/captures/<model>/<việc>.json`.

Nên capture theo cặp (ví dụ DPI 800 → 1600 rồi 1600 → 3200) để thấy byte nào là giá trị,
byte nào là checksum.

Danh sách cần capture cho A5 V2 Ultra: lúc kết nối (đọc cấu hình, pin, firmware), từng mức DPI,
mức DPI đang dùng, gán từng nút cho mỗi nhóm hành động, polling rate, LOD, debounce, Motion Sync,
Angle Snapping, Ripple Control, thời gian ngủ, đổi profile, khôi phục mặc định.
**Không** capture hay gửi lại lệnh cập nhật firmware.

## 3. Cách khác: USBPcap + Wireshark (Windows)

Dùng khi cần đối chiếu app desktop M HUB, hoặc khi chuột kết nối Bluetooth. Lọc theo địa chỉ
thiết bị, xem các gói `SET_REPORT` / `URB_INTERRUPT out`.

## 4. Từ capture đến code

Mỗi lệnh đã hiểu được viết thành bộ mã hoá cho model đó (`DeviceModel::encode`), kèm test ở
seam `Mouse` so sánh với byte trong fixture.
