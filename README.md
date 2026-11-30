# Win11 Anime Sonoma + Windhawk All-in-One Setup

<p align="center">
  <img src="docs/images/hero-banner.png" alt="Win11 Anime Sonoma + Windhawk Suite Banner" width="100%" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows%2011-Pro%20%2F%20Home-0078D6?style=for-the-badge&logo=windows11&logoColor=white" />
  <img src="https://img.shields.io/badge/Secure%20Boot-ON%20(Vanguard%20Safe)-10B981?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Windhawk-v1.7.3%20(23%20Mods)-8B5CF6?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Sonoma%20Boot-Pure%20Win32%20%2B%20FFmpeg-F59E0B?style=for-the-badge" />
  <img src="https://img.shields.io/badge/License-MIT-38BDF8?style=for-the-badge" />
</p>

Bộ cài đặt tự động **1-Click** cho Windows 11, đóng gói toàn bộ giao diện **Windhawk + Sonoma Live Video Welcome + Anime Avatar/PIN Lock + Antigravity Theme Studio + PUBG Anti-Stutter**, giữ **Secure Boot ON 100%** (chạy ổn định Valorant Vanguard & PUBG BattlEye).

---

## Hình ảnh minh hoạ thực tế

### 1. Màn hình Chào Sonoma Live Video (`Winlogon\Userinit`)
> Phát video anime 24fps trực tiếp bằng **Pure Win32 + FFmpeg pipe**, hiển thị ngày giờ phong cách macOS Sonoma, phát giọng chào anime ngẫu nhiên (`boot/voice/*.mp3`), tích hợp launcher **[1] Làm việc** & **[2] Chơi game** + thoát nhanh `ESC`.

<p align="center">
  <img src="docs/images/sonoma-welcome-live.png" alt="Sonoma Live Video Welcome Screen" width="95%" />
</p>

---

### 2. Màn hình Khóa Avatar Tròn & Frosted PIN Lock (tuỳ chọn)
> Hỗ trợ khóa phụ bằng mã PIN (SHA-256) với avatar anime cắt tròn khử răng cưa SDF, hiệu ứng hộp kính mờ (`272×46`) và phím thoát khẩn cấp **`Shift + F12`**. Tự động giữ nguyên Windows Hello PIN & Chrome DPAPI/cookies khi để `boot_pin_enabled = 0`.

<p align="center">
  <img src="docs/images/sonoma-lock-pin.png" alt="Sonoma Circular Avatar & PIN Lock" width="95%" />
</p>

---

### 3. Antigravity Anime Theme Studio (`WebView2 + Rust`)
> Công cụ desktop (`antigravity-theme-studio.exe`) để chọn video/ảnh nền Boot & IDE, cắt avatar 256×256, đổi tên hiển thị, bật/tắt khóa PIN Sonoma, và xem trước ngay lập tức.

<p align="center">
  <img src="docs/images/theme-studio-ui.png" alt="Antigravity Theme Studio UI" width="95%" />
</p>

---

### 4. Hệ thống Windhawk v1.7.3 (23 Mods) & Luồng Cài Đặt
> Đã export trọn bộ `ModsSource/*.wh.cpp`, binary đã biên dịch `Engine/Mods/{32,64}` và `HKLM\SOFTWARE\Windhawk` (`windhawk_hklm.reg`) để khôi phục offline hoàn chỉnh ngay sau khi cài Windhawk.

<p align="center">
  <img src="docs/images/windhawk-architecture.png" alt="Windhawk 23 Mods & Boot Pipeline" width="95%" />
</p>

---

## Cài đặt 1-Click trên máy mới

```powershell
git clone https://github.com/GanZnosuy/win11-anime-sonoma-setup.git
cd win11-anime-sonoma-setup
```

1. Chuột phải **`SETUP_ALL_IN_ONE.bat`** → **Run as administrator**.
2. Script sẽ tự thực hiện tuần tự:
   - Cài **Windhawk (`RamenSoftware.Windhawk`)** & **FFmpeg (`Gyan.FFmpeg`)** qua `winget` nếu máy chưa có.
   - Nạp đủ **23 Windhawk mods** + toàn bộ cấu hình **Luminosity Taskbar Dock / Start Menu / Notification Center / Settings Styler / Animations** vào `C:\ProgramData\Windhawk` & Registry.
   - Cài đặt **Sonoma Boot Welcome (`antigravity-boot-welcome.exe`)** vào `%USERPROFILE%\.antigravity_boot`, ẩn vòng xoay boot Windows (`bcdedit custom:16000067` vẫn bật Secure Boot), đồng bộ hình nền anime LockScreen và tắt làm mờ Acrylic.
   - Tạo shortcut **Antigravity Theme Studio** và **AUTO_FIX_PUBG_FPS.bat** ngoài Desktop.
3. Khởi động lại máy để trải nghiệm.

### Tuỳ chọn cờ PowerShell nâng cao

```powershell
.\setup_all_in_one.ps1 -SkipPubg -DirectToPin
```

| Tham số | Chức năng |
|---|---|
| `-SkipWindhawk` | Bỏ qua bước cài & khôi phục Windhawk |
| `-SkipBoot` | Bỏ qua cấu hình Sonoma Boot Welcome & LockScreen |
| `-SkipAntigravityTheme` | Bỏ qua cài Antigravity Custom Theme Studio & Daemon |
| `-SkipPubg` | Bỏ qua bộ tối ưu PUBG Anti-Stutter |
| `-OverwriteBootAssets` | Ghi đè ảnh/video/avatar mặc định nếu máy đã có sẵn `.antigravity_boot` |
| `-DirectToPin` | Bật `NoLockScreen=1` để vào thẳng ô nhập PIN Windows |

---

## Phím tắt màn hình Sonoma Boot

| Phím | Hành động |
|---|---|
| `1` | **Làm việc** — mở Chrome + Antigravity Theme Daemon |
| `2` | **Chơi game** — dừng daemon nền & kích hoạt cấu hình gaming |
| `ESC` / `Enter` | Đóng màn chào vào thẳng Desktop (khi đang ở trạng thái mở khoá) |
| `Shift + F12` | Thoát khẩn cấp khi đang bật màn khóa PIN Sonoma |

---

## Khôi phục mặc định Windows (1-Click Rollback)

Chuột phải **`UNINSTALL_ROLLBACK_ADMIN.bat`** → **Run as administrator** để trả lại `Winlogon\Userinit`, vòng xoay boot và màn hình khoá mặc định của Windows.

---

## Mã nguồn mở (MIT)
- Phát hành dưới giấy phép [MIT](LICENSE).
- Nền tảng IDE Theme Mod dựa trên `antigravity-custom-theme-mod` (upstream `furinamikuvn`) và tích hợp các Windhawk mods của cộng đồng Windhawk.
