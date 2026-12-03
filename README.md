# AetherGlass — Cross-Application Backdrop & Optical Glass Compositor

<p align="center">
  <img src="docs/images/hero-banner.png" alt="AetherGlass — Cross-Application Backdrop & Optical Glass Compositor Banner" width="100%" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/AetherGlass-Universal%20App%20Backdrop-EC4899?style=for-the-badge&logo=windows11&logoColor=white" />
  <img src="https://img.shields.io/badge/Optical%20Glass-Brightness%20%26%20Scrim%20HUD-38BDF8?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Windhawk-25.9%20MB%20RAM%20(23%20Mods)-8B5CF6?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Non--Invasive%20CDP-Zero%20asar%20Patch-10B981?style=for-the-badge" />
  <img src="https://img.shields.io/badge/License-MIT-0EA5E9?style=for-the-badge" />
</p>

> **Showcase & Voice Pack:** https://ganznosuy.github.io/win11-anime-sonoma-setup/

**AetherGlass** là hệ thống tùy biến & đồng bộ **hình nền động / ảnh tĩnh và kính mờ quang học (Optical Glassmorphism) cho mọi ứng dụng** trên Windows 11 mà **không sửa file cài đặt gốc (`app.asar`)**: phủ từ **Windows 11 Shell & Lock/Boot Screen (`Pure Win32 24fps` + `Windhawk 23 Mods`)** tới **Antigravity IDE**, **Discord (`9223`)**, **Zalo (`9224`)** và các ứng dụng Electron/Chromium qua **Chrome DevTools Protocol (CDP)**.

### Khả năng cốt lõi đa ứng dụng (Cross-Application Surface Layer)
- **Đổi nền độc lập hoặc đồng bộ cho mọi app:** Mỗi ứng dụng (Antigravity IDE, Discord, Zalo, Boot Welcome) có thể chạy **video MP4/WebM 4K hoặc ảnh tĩnh riêng**, hỗ trợ nút đồng bộ tức thì và kéo thả tải media trực tiếp.
- **Điều chỉnh độ sáng, lớp phủ & độ trong suốt theo thời gian thực:** Bảng điều khiển nổi trong từng app (`#agy-chat-dock`) và **AetherGlass / Theme Studio (Rust + WebView2)** cung cấp 3 chế độ nhanh (**Sáng trong**, **Cân bằng**, **Tối dễ đọc**) cùng 4 thanh trượt độc lập:
  - **Độ sáng ảnh nền** (`60–150%` — bộ lọc quang học trực tiếp lên `<video>` / `<img>`)
  - **Lớp phủ tối (Scrim)** (`0–85%` — radial vignette theo bảng màu `overlayRgb` của theme)
  - **Độ đục khung UI (Glass Opacity)** (`10–90%` — đồng bộ sidebar, header, khung nhập liệu, khung quote)
  - **Độ đậm tin nhắn & màu chữ** (`20–92%`, kèm chọn màu chữ chống chói `#FFF` / `#FEF3C7` / `#E0F2FE` / `#FCE7F3`)
- **Sonoma Floating Luminosity Taskbar (Windhawk) + FluentFlyout v2.15:** Thanh Taskbar nổi kính mờ kiểu macOS (`Luminosity_variant_Dock`) tích hợp widget nhạc trên Taskbar kèm **20-bar Audio Visualizer**, bảng Media Flyout kính Acrylic lấy màu theo ảnh bìa album, **Volume Mixer**, và **Caps/Num/Scroll Lock Keys** tiếng Việt (`fluentflyout/settings.xml`), tự ẩn khi chơi game toàn màn hình.
- **Màn hình chào & khóa PIN Pure Win32 + Game Boost không terminal:** Tích hợp **Sonoma Boot Welcome (`24fps` + Avatar tròn + SHA-256 PIN)**, **Windhawk 23 Mods (`25.9 MB RAM`)** và **1-File Tăng FPS (`TOI_UU_PC_FPS.bat`)** chạy ngầm `CREATE_NO_WINDOW` khi chọn `[2] Chơi game`.

---

## Tiêu thụ RAM thực tế (Đo trực tiếp trên Windows 11 2560×1440)

| Thành phần | RAM thực tế (`WorkingSet`) | Cơ chế tiết kiệm tài nguyên |
|---|---|---|
| **Windhawk v1.7.3 (đủ 23 mods)** | **`25.9 MB`** (`4.5 MB` Private) | Hook native C++ nhẹ không chạy Electron |
| **Sonoma Boot Welcome (`antigravity-boot-welcome.exe`)** | **`95.9 MB`** lúc chào → **`0 MB`** sau khi vào Desktop | Pure Win32 API + GDI DIB, tự thoát sạch & tắt FFmpeg ngay khi đóng |
| **Antigravity Theme Daemon (`theme_daemon.js`)** | **`66.8 MB`** | Node.js gốc không `node_modules`, dùng ảnh kính mờ dựng sẵn (`syncPrebakedGlass`) |
| **Game E-Core Governor (`pc_game_governor.py`)** | **`28.7 MB`** | Chỉ chạy khi bật Game Mode; tự tắt hoàn toàn khi chọn `[1] Làm việc` |

---

## 1. Hình ảnh minh hoạ & Hiệu ứng Antigravity

- **Màn hình chào Sonoma Live Video 24fps (`Winlogon\Userinit`) — `[2] Chơi game` kích hoạt ngầm không hiện terminal:**
  ![Sonoma Live Welcome](docs/images/sonoma-welcome-live.png)
- **Màn hình khoá Avatar Tròn & Frosted PIN Lock (tuỳ chọn SHA-256, `Shift+F12` thoát khẩn cấp):**
  ![Sonoma PIN Lock](docs/images/sonoma-lock-pin.png)
- **Hiệu ứng Antigravity Theme Mod (`Sketch Reveal v2`, `Starfield Boot HUD`, `4K Video Range 206`, `Quicksand/Mali Tiếng Việt`, `Task Voice`, `Discord + Zalo CDP Sync`):**
  ![Antigravity Demo](docs/images/antigravity-demo.webp)
- **Antigravity Theme Studio UI & Đồng bộ Discord/Zalo (`theme_daemon.js` + switch bật/tắt riêng Discord `9223` / Zalo `9224`, không sửa `app.asar`):**
  ![Theme Studio](docs/images/theme-studio-ui.png)
  ![Windhawk Architecture](docs/images/windhawk-architecture.png)

---

## 2. Gộp 1-File Tăng FPS & Kích hoạt ngầm không Terminal

- Khi chọn **`[2] Chơi game`** trên màn chào Sonoma: tự kích hoạt tác vụ ngầm (`Antigravity_Game_Boost` / `pc_optimizer.ps1 -Silent`) bằng `CREATE_NO_WINDOW`, **không bật cửa sổ terminal đen** gây vướng màn hình.
- Hoặc mở thủ công **`TOI_UU_PC_FPS.bat`** ngoài Desktop để chọn nhanh 4 chế độ (`[1]` Toàn Diện, `[2]` PUBG Anti-Stutter, `[3]` Valorant + OBS E-Core, `[4]` Trả chế độ Làm Việc).

---

## 3. Cài đặt Toàn Bộ 1-Click (`SETUP_ALL_IN_ONE.bat`)

```powershell
git clone https://github.com/GanZnosuy/win11-anime-sonoma-setup.git
cd win11-anime-sonoma-setup
```

1. Chuột phải **`SETUP_ALL_IN_ONE.bat`** → **Run as administrator**.
2. Khôi phục gốc 1-click: chuột phải **`UNINSTALL_ROLLBACK_ADMIN.bat`** → **Run as administrator**.

---

## Mã nguồn mở (MIT)
- Phát hành dưới giấy phép [MIT](LICENSE). Dựa trên nền `antigravity-custom-theme-mod` (upstream `furinamikuvn`) và các mod của cộng đồng Windhawk.
