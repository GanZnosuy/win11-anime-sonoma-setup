# Win11 Anime Sonoma + Windhawk All-in-One Setup

Bộ cài đặt tổng hợp 1-click cho Windows 11 (giữ **Secure Boot ON** 100%, tương thích Valorant Vanguard & PUBG BattlEye):

## Bao gồm những gì
1. **Windhawk v1.7.3 + 23 Mods & Toàn bộ Styler Configs** (`windhawk/`):
   - Taskbar Styler (`Luminosity_variant_Dock`), Start Menu Styler & Buttons, Notification Center Styler, Settings Styler
   - Dock animation, autohide instant show, `windows-animations`, `nilesoft-shell-animator`, `winui-context-menu-animation`, `open-in-admin-terminal`, `chrome-wheel-scroll-tabs`, v.v.
   - Đã đóng gói sẵn `ModsSource/*.wh.cpp`, `Engine/Mods/{32,64}`, `userprofile.json`, và `windhawk_hklm.reg`.
2. **Sonoma Live Video Boot Welcome & Lock Screen** (`boot/`):
   - `antigravity-boot-welcome.exe` (Pure Win32 + FFmpeg 24fps live video loop, chạy qua `Winlogon\Userinit`, thoát nhanh bằng `[1] Làm việc` / `[2] Chơi game` / `ESC` / `Shift+F12`).
   - Tự động ẩn vòng xoay boot Windows (`bcdedit custom:16000067`) mà vẫn bật Secure Boot.
   - Đồng bộ hình nền anime màn hình khóa (`PersonalizationCSP`) và tắt làm mờ Acrylic.
3. **Antigravity Custom Theme Mod & Studio** (`antigravity-custom-theme-mod/`):
   - `antigravity-theme-studio.exe` + Node daemon + preset *Gemini-chan Live*, cho phép chọn video/ảnh boot, avatar, tên hiển thị, và bật/tắt khóa PIN tùy chọn.
4. **PUBG Anti-Stutter & FPS Auto-Fix** (`pubg_autofix/`):
   - Tối ưu `GameUserSettings.ini` / `Engine.ini` + P/E-core governor tạo sẵn shortcut `AUTO_FIX_PUBG_FPS.bat` ngoài Desktop.

## Cài đặt 1-Click
```powershell
git clone https://github.com/GanZnosuy/win11-anime-sonoma-setup.git
cd win11-anime-sonoma-setup
```
1. Chuột phải **`SETUP_ALL_IN_ONE.bat`** → **Run as administrator**.
2. Có thể truyền cờ tùy chọn qua PowerShell:
   ```powershell
   .\setup_all_in_one.ps1 -SkipPubg -DirectToPin
   ```
   - `-SkipWindhawk`, `-SkipBoot`, `-SkipAntigravityTheme`, `-SkipPubg`
   - `-OverwriteBootAssets`: ghi đè hình nền/video/avatar boot mặc định nếu máy đã có sẵn.
   - `-DirectToPin`: bỏ qua màn rèm LockScreen để vào thẳng ô nhập PIN Windows.
3. Khởi động lại máy để trải nghiệm.

## Khôi phục gốc
Chuột phải **`UNINSTALL_ROLLBACK_ADMIN.bat`** → **Run as administrator** để trả lại `Winlogon\Userinit`, boot spinner và LockScreen mặc định của Windows.

## Mã nguồn mở (MIT)
- Dựa trên nền `antigravity-custom-theme-mod` (upstream `furinamikuvn`) và tích hợp các Windhawk mods của cộng đồng Windhawk.
- Phát hành dưới giấy phép [MIT](LICENSE).
