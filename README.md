# Tối Ưu PC Toàn Diện — FPS Boost · Windhawk · Sonoma Anime Suite

<p align="center">
  <img src="docs/images/hero-banner.png" alt="Tối Ưu PC Toàn Diện Banner" width="100%" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows%2011-T%E1%BB%91i%20%C6%B0u%20PC-0078D6?style=for-the-badge&logo=windows11&logoColor=white" />
  <img src="https://img.shields.io/badge/1--File%20FPS-PUBG%20%2B%20Valorant-10B981?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Secure%20Boot-ON%20(Vanguard%20Safe)-22C55E?style=for-the-badge" />
  <img src="https://img.shields.io/badge/Windhawk-v1.7.3%20(23%20Mods)-8B5CF6?style=for-the-badge" />
  <img src="https://img.shields.io/badge/License-MIT-38BDF8?style=for-the-badge" />
</p>

> **Trang Web Giới Thiệu & Tải Voice/Assets:** https://ganznosuy.github.io/win11-anime-sonoma-setup/

Bộ công cụ **Tối Ưu PC Toàn Diện** cho Windows 11 (giữ **Secure Boot ON 100%**, tương thích Valorant Vanguard & PUBG BattlEye): gộp toàn bộ tối ưu FPS & hệ thống vào **1 file duy nhất (`TOI_UU_PC_FPS.bat`)**, đi kèm bộ cài giao diện **Windhawk 23 Mods**, màn hình chào **Sonoma Live Video 24fps**, **Antigravity Theme Studio** và bộ **Voice Anime**.

---

## 1. Gộp 1-File Tối Ưu PC & Tăng FPS (`TOI_UU_PC_FPS.bat`)

Thay vì tách nhiều file riêng lẻ cho PUBG, Valorant, SignalRGB hay chế độ làm việc, tất cả được gộp vào **`TOI_UU_PC_FPS.bat`** (`pc_optimizer/`):

| Chế độ | Chức năng thực thi |
|---|---|
| `[1] Tối ưu PC Toàn Diện` | MMCSS Gaming Priority (`GPU Priority=8`, `NetworkThrottlingIndex=0xFFFFFFFF`), IFEO High CPU/IO cho game, tắt TCP Nagle (`TcpAckFrequency=1`, `TCPNoDelay=1`), tắt dịch vụ rác nền (`SysMain`, `DiagTrack`, `SignalRgb.Service`), dọn `NVIDIA DXCache` / `D3DSCache`, High Power Plan + PCIe ASPM Off, bật Governor |
| `[2] PUBG Anti-Stutter` | Áp dụng `[1]` + patch `GameUserSettings.ini` & `Engine.ini` (tự backup `.pre_autofix_backup`, tắt Replay/KillCam/FSO, giữ 100% native scale), tắt MPO (`OverlayTestMode=5`) và mở PUBG |
| `[3] Valorant + Stream OBS` | Áp dụng `[1]` + ép `obs64.exe` & ứng dụng nền sang E-Cores (nếu CPU Hybrid ≥ 12 luồng), giữ toàn bộ P-Cores cho game & mở Valorant |
| `[4] Khôi phục Làm Việc` | Tắt Governor `0.5ms` timer, trả toàn bộ Chrome/Discord/OBS về full CPU cores + Power Plan Balanced (không chạm `HKCU\Run` hay Antigravity) |

Chạy trực tiếp hoặc truyền tham số dòng lệnh:
```powershell
.\pc_optimizer\pc_optimizer.ps1 -Mode All
.\pc_optimizer\pc_optimizer.ps1 -Mode Pubg -NoLaunch
.\pc_optimizer\pc_optimizer.ps1 -Mode Restore
```

---

## 2. Hình ảnh minh hoạ & Hiệu ứng Antigravity

- **Màn hình chào Sonoma Live Video 24fps (`Winlogon\Userinit`):**
  ![Sonoma Live Welcome](docs/images/sonoma-welcome-live.png)
- **Màn hình khoá Avatar Tròn & Frosted PIN Lock (tuỳ chọn SHA-256, `Shift+F12` thoát khẩn cấp):**
  ![Sonoma PIN Lock](docs/images/sonoma-lock-pin.png)
- **Hiệu ứng Antigravity Theme Mod (`Sketch Reveal v2`, `Starfield Boot HUD`, `4K Video Range 206`, `Quicksand/Mali Tiếng Việt`, `Task Voice`):**
  ![Antigravity Demo](docs/images/antigravity-demo.webp)
- **Antigravity Theme Studio UI & Hệ thống Windhawk 23 Mods:**
  ![Theme Studio](docs/images/theme-studio-ui.png)
  ![Windhawk Architecture](docs/images/windhawk-architecture.png)

---

## 3. Cài đặt Toàn Bộ 1-Click (`SETUP_ALL_IN_ONE.bat`)

```powershell
git clone https://github.com/GanZnosuy/win11-anime-sonoma-setup.git
cd win11-anime-sonoma-setup
```

1. Chuột phải **`SETUP_ALL_IN_ONE.bat`** → **Run as administrator** để cài:
   - **Windhawk v1.7.3 + 23 Mods** (`ModsSource/*.wh.cpp`, binary `Engine/Mods`, `windhawk_hklm.reg`)
   - **Sonoma Boot Welcome 24fps** + **Ẩn vòng xoay boot Windows** (giữ Secure Boot ON) + **LockScreen Anime**
   - **Antigravity Theme Studio** + **Desktop Launcher `TOI_UU_PC_FPS.bat`**
2. **Khôi phục gốc:** Chuột phải **`UNINSTALL_ROLLBACK_ADMIN.bat`** → **Run as administrator**.

---

## Mã nguồn mở (MIT)
- Phát hành dưới giấy phép [MIT](LICENSE).
- Nền tảng Antigravity Theme Mod dựa trên `antigravity-custom-theme-mod` (upstream `furinamikuvn`) và tích hợp các Windhawk mods của cộng đồng Windhawk.
