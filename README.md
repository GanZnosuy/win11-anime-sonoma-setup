# Win11 Anime Sonoma + Windhawk & Antigravity Suite

<p align="center">
  <img src="docs/images/hero-banner.png" alt="Win11 Anime Sonoma + Windhawk Suite Banner" width="100%" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows%2011-Anime%20Sonoma%20UI-EC4899?style=for-the-badge&logo=windows11&logoColor=white" />
  <img src="https://img.shields.io/badge/Windhawk-25.9%20MB%20RAM%20(23%20Mods)-8B5CF6?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Secure%20Boot-ON%20(Vanguard%20Safe)-10B981?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Game%20Mode-Zero%20Terminal%20Silent-38BDF8?style=for-the-badge" />
  <img src="https://img.shields.io/badge/License-MIT-0EA5E9?style=for-the-badge" />
</p>

> **Trang Web Giới Thiệu & Nghe/Tải Voice Anime:** https://ganznosuy.github.io/win11-anime-sonoma-setup/

Bộ tuỳ biến **Windows 11 phong cách Anime macOS Sonoma** nhẹ tối đa (giữ **Secure Boot ON 100%**): màn hình chào **Video 24fps Pure Win32**, khoá **PIN & Avatar tròn**, **Windhawk 23 Mods (`Luminosity Dock`)**, hiệu ứng **Antigravity IDE Theme Studio + Voice MP3** (tự động **đồng bộ nền video + kính mờ sang Discord `9223` & Zalo `9224`** không sửa `app.asar`), tích hợp luôn gói **1-File Tăng FPS (`TOI_UU_PC_FPS.bat`)** tự động kích hoạt **không hiện cửa sổ terminal** khi chọn **`[2] Chơi game`**.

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
