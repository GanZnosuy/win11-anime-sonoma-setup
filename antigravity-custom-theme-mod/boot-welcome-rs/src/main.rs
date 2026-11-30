// c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod\boot-welcome-rs\src\main.rs — Pure Win32 macOS Sonoma Minimal Lock Screen + 24fps Live Video Loop
#![windows_subsystem = "windows"]

use image::GenericImageView;
use std::ffi::OsStr;
use std::fs;
use std::io::Read;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;

const DEFAULT_GREETING: &str = "Chào chủ nhân, chủ nhân muốn hỏi gì nào";
static FALLBACK_POSTER: &[u8] = include_bytes!("../../themes/assets/wallpapergeminichan-poster.webp");

fn boot_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| r"C:\Users\vuong".into());
    PathBuf::from(home).join(".antigravity_boot")
}

const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;
const SW_SHOW: i32 = 5;

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_KEYDOWN: u32 = 0x0100;
const WM_CHAR: u32 = 0x0102;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_TIMER: u32 = 0x0113;
const WM_APP_VIDEO_FRAME: u32 = 0x800A;

const VK_BACK: usize = 0x08;
const VK_SHIFT: i32 = 0x10;
const VK_ESCAPE: usize = 0x1B;
const VK_1: usize = 0x31;
const VK_2: usize = 0x32;
const VK_NUMPAD1: usize = 0x61;
const VK_NUMPAD2: usize = 0x62;
const VK_RETURN: usize = 0x0D;
const VK_LEFT: usize = 0x25;
const VK_RIGHT: usize = 0x27;
const VK_F12: usize = 0x7B;

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SRCCOPY: u32 = 0x00CC_0020;
const DIB_RGB_COLORS: u32 = 0;
const TRANSPARENT_BK: i32 = 1;
const DT_LEFT: u32 = 0x0000;
const DT_CENTER: u32 = 0x0001;
const DT_VCENTER: u32 = 0x0004;
const DT_SINGLELINE: u32 = 0x0020;
const DT_CALCRECT: u32 = 0x0400;
const FW_THIN: i32 = 200;
const FW_NORMAL: i32 = 400;
const FW_MEDIUM: i32 = 500;
const FW_SEMIBOLD: i32 = 600;
const FW_BOLD: i32 = 700;
const DEFAULT_CHARSET: u32 = 1;
const CLEARTYPE_QUALITY: u32 = 5;
const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;
const TIMER_TICK: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MSG {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: isize,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: isize,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: isize,
    f_erase: i32,
    rc_paint: RECT,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmi_header: BITMAPINFOHEADER,
    bmi_colors: [u32; 1],
}

#[repr(C)]
struct TRACKMOUSEEVENT {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: isize,
    dw_hover_time: u32,
}

#[repr(C)]
#[derive(Default)]
struct SYSTEMTIME {
    w_year: u16,
    w_month: u16,
    w_day_of_week: u16,
    w_day: u16,
    w_hour: u16,
    w_minute: u16,
    w_second: u16,
    w_milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> isize;
    fn GetLocalTime(lp_system_time: *mut SYSTEMTIME);
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: isize,
        h_menu: isize,
        h_instance: isize,
        lp_param: *mut u8,
    ) -> isize;
    fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
    fn UpdateWindow(hwnd: isize) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn SetFocus(hwnd: isize) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(lp_msg: *mut MSG, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(lp_msg: *const MSG) -> i32;
    fn DispatchMessageW(lp_msg: *const MSG) -> isize;
    fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn PostQuitMessage(exit_code: i32);
    fn BeginPaint(hwnd: isize, lp_paint: *mut PAINTSTRUCT) -> isize;
    fn EndPaint(hwnd: isize, lp_paint: *const PAINTSTRUCT) -> i32;
    fn InvalidateRect(hwnd: isize, lp_rect: *const RECT, b_erase: i32) -> i32;
    fn LoadCursorW(h_instance: isize, lp_cursor_name: *const u16) -> isize;
    fn LoadIconW(h_instance: isize, lp_icon_name: *const u16) -> isize;
    fn SetCursor(h_cursor: isize) -> isize;
    fn TrackMouseEvent(lp_event_track: *mut TRACKMOUSEEVENT) -> i32;
    fn DrawTextW(hdc: isize, lp_ch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: u32) -> i32;
    fn SetWindowLongPtrW(hwnd: isize, n_index: i32, dw_new_long: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: isize, n_index: i32) -> isize;
    fn SetTimer(hwnd: isize, n_id_event: usize, u_elapse: u32, lp_timer_func: isize) -> usize;
    fn KillTimer(hwnd: isize, u_id_event: usize) -> i32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn GetKeyState(n_virt_key: i32) -> i16;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn CreateDIBSection(
        hdc: isize,
        lpbmi: *const BITMAPINFO,
        usage: u32,
        ppv_bits: *mut *mut u8,
        h_section: isize,
        offset: u32,
    ) -> isize;
    fn SelectObject(hdc: isize, h: isize) -> isize;
    fn DeleteObject(ho: isize) -> i32;
    fn BitBlt(
        hdc: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: isize,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> isize;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn GdiFlush() -> i32;
}

#[link(name = "winmm")]
extern "system" {
    fn mciSendStringW(
        lpsz_command: *const u16,
        lpsz_return_string: *mut u16,
        cch_return: u32,
        hwnd_callback: isize,
    ) -> u32;
}

const GWLP_USERDATA: i32 = -21;
const TME_LEAVE: u32 = 0x0000_0002;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoverTarget {
    None,
    Work,
    Game,
    Skip,
    Submit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UiStage {
    Locked,
    Unlocked,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LaunchChoice {
    None,
    Work,
    Game,
}

struct VideoStreamState {
    shared_frame: Mutex<Vec<u8>>,
    frame_ready: AtomicBool,
    stop: AtomicBool,
    ffmpeg_pid: Mutex<Option<u32>>,
}

struct AppUi {
    width: i32,
    height: i32,
    bg_pixels: Vec<u8>,
    avatar_pixels: Vec<u8>,
    vignette_lut: Vec<u16>, // 8.8 fixed-point row multiplier (0..256)
    blur_tmp1: Vec<u8>,
    blur_tmp2: Vec<u8>,
    video: Arc<VideoStreamState>,
    frame_dc: isize,
    frame_ptr: *mut u8,
    font_clock: isize,
    font_date: isize,
    font_greeting: isize,
    font_pill_title: isize,
    font_pill_sub: isize,
    font_keycap: isize,
    font_esc: isize,
    greeting: String,
    username: String,
    stage: UiStage,
    pin_hash: String,
    pin_expected_len: usize,
    typed_pin: String,
    wrong_flash: u8,
    pin_rect: RECT,
    submit_rect: RECT,
    work_rect: RECT,
    game_rect: RECT,
    skip_rect: RECT,
    hover: HoverTarget,
    selected_idx: i32, // 0 = Work, 1 = Game
    last_minute: u16,
    timer_ticks: u32,
    cursor_arrow: isize,
    cursor_hand: isize,
    tracking_mouse: bool,
    choice: LaunchChoice,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn make_rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn pt_in_rect(rc: RECT, x: i32, y: i32) -> bool {
    x >= rc.left && x < rc.right && y >= rc.top && y < rc.bottom
}

fn load_greeting() -> String {
    let p = boot_dir().join("greeting.txt");
    if let Ok(raw) = fs::read_to_string(p) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    DEFAULT_GREETING.to_string()
}

fn format_sonoma_datetime() -> (String, String, u16) {
    let mut st = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut st) };
    let weekday = match st.w_day_of_week {
        0 => "Chủ Nhật",
        1 => "Thứ 2",
        2 => "Thứ 3",
        3 => "Thứ 4",
        4 => "Thứ 5",
        5 => "Thứ 6",
        _ => "Thứ 7",
    };
    let date_str = format!("{}, {} Tháng {}", weekday, st.w_day, st.w_month);
    let time_str = format!("{:02}:{:02}", st.w_hour, st.w_minute);
    (date_str, time_str, st.w_minute)
}

fn load_background_bgra(screen_w: i32, screen_h: i32) -> Vec<u8> {
    let bg_path = boot_dir().join("welcome_bg.jpg");
    let img = fs::read(&bg_path)
        .ok()
        .and_then(|bytes| image::load_from_memory(&bytes).ok())
        .or_else(|| image::load_from_memory(FALLBACK_POSTER).ok());

    let total = (screen_w as usize) * (screen_h as usize) * 4;
    let mut out = vec![0u8; total];

    let Some(img) = img else {
        for y in 0..screen_h {
            let t = (y as f32) / (screen_h.max(1) as f32);
            let r = (18.0 * (1.0 - t) + 10.0) as u8;
            let g = (22.0 * (1.0 - t) + 12.0) as u8;
            let b = (40.0 * (1.0 - t) + 22.0) as u8;
            for x in 0..screen_w {
                let idx = ((y * screen_w + x) as usize) * 4;
                out[idx] = b;
                out[idx + 1] = g;
                out[idx + 2] = r;
                out[idx + 3] = 255;
            }
        }
        return out;
    };

    let (iw, ih) = img.dimensions();
    let sw = screen_w as f32;
    let sh = screen_h as f32;
    let scale = (sw / iw as f32).max(sh / ih as f32);
    let target_w = ((iw as f32 * scale).round() as u32).max(screen_w as u32);
    let target_h = ((ih as f32 * scale).round() as u32).max(screen_h as u32);

    let resized = img.resize_exact(target_w, target_h, image::imageops::FilterType::Triangle);
    let rgba = resized.to_rgba8();
    let ox = ((target_w as i32 - screen_w) / 2).max(0) as u32;
    let oy = ((target_h as i32 - screen_h) / 2).max(0) as u32;

    let src_raw = rgba.as_raw();
    let stride = target_w as usize * 4;
    for y in 0..screen_h as usize {
        let sy = y + oy as usize;
        let row_src = sy * stride + (ox as usize) * 4;
        let row_dst = y * (screen_w as usize) * 4;
        for x in 0..screen_w as usize {
            let s = row_src + x * 4;
            let d = row_dst + x * 4;
            out[d] = src_raw[s + 2];
            out[d + 1] = src_raw[s + 1];
            out[d + 2] = src_raw[s];
            out[d + 3] = 255;
        }
    }
    out
}

fn build_vignette_lut(h: i32) -> Vec<u16> {
    let sh = h.max(1) as f32;
    (0..h.max(1))
        .map(|y| {
            let yf = y as f32 / sh;
            let dim = if yf < 0.22 {
                0.78 + (yf / 0.22) * 0.22
            } else if yf > 0.62 {
                let k = ((yf - 0.62) / 0.38).clamp(0.0, 1.0);
                1.0 - k * k * 0.64
            } else {
                1.0
            };
            (dim * 256.0).round().clamp(0.0, 256.0) as u16
        })
        .collect()
}

fn resolve_ffmpeg_exe() -> String {
    let hint_file = boot_dir().join("ffmpeg_path.txt");
    if let Ok(raw) = fs::read_to_string(hint_file) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && Path::new(trimmed).exists() {
            return trimmed.to_string();
        }
    }
    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| r"C:\Users\vuong\AppData\Local".into());
    let winget_default = PathBuf::from(local_app)
        .join(r"Microsoft\WinGet\Packages\Gyan.FFmpeg_Microsoft.Winget.Source_8wekyb3d8bbwe\ffmpeg-9.0.1-full_build\bin\ffmpeg.exe");
    if winget_default.exists() {
        return winget_default.to_string_lossy().into_owned();
    }
    "ffmpeg".to_string()
}

fn should_stream_video() -> Option<PathBuf> {
    let mode_path = boot_dir().join("boot_mode.txt");
    if let Ok(raw) = fs::read_to_string(&mode_path) {
        if raw.trim().eq_ignore_ascii_case("image") {
            return None;
        }
    }
    let mp4 = boot_dir().join("welcome_bg.mp4");
    if mp4.exists() {
        Some(mp4)
    } else {
        None
    }
}

fn kill_ffmpeg_child(video: &VideoStreamState) {
    video.stop.store(true, Ordering::SeqCst);
    if let Ok(mut guard) = video.ffmpeg_pid.lock() {
        if let Some(pid) = guard.take() {
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }
}

fn spawn_video_decoder(hwnd: isize, sw: i32, sh: i32, video: Arc<VideoStreamState>) {
    let Some(mp4) = should_stream_video() else {
        return;
    };
    let ffmpeg = resolve_ffmpeg_exe();
    let frame_bytes = (sw as usize) * (sh as usize) * 4;

    std::thread::spawn(move || {
        let vf = format!(
            "scale={sw}:{sh}:force_original_aspect_ratio=increase,crop={sw}:{sh},fps=24"
        );
        let child = Command::new(&ffmpeg)
            .args([
                "-nostdin",
                "-loglevel",
                "error",
                "-stream_loop",
                "-1",
                "-re",
                "-i",
                &mp4.to_string_lossy(),
                "-an",
                "-sn",
                "-vf",
                &vf,
                "-pix_fmt",
                "bgra",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();

        let Ok(mut child) = child else {
            return;
        };
        {
            if let Ok(mut guard) = video.ffmpeg_pid.lock() {
                *guard = Some(child.id());
            }
        }
        let Some(mut stdout) = child.stdout.take() else {
            let _ = child.kill();
            return;
        };

        let mut local_buf = vec![0u8; frame_bytes];
        while !video.stop.load(Ordering::Relaxed) {
            if stdout.read_exact(&mut local_buf).is_err() {
                break;
            }
            if video.stop.load(Ordering::Relaxed) {
                break;
            }
            if let Ok(mut shared) = video.shared_frame.lock() {
                std::mem::swap(&mut *shared, &mut local_buf);
                video.frame_ready.store(true, Ordering::Release);
            }
            unsafe {
                PostMessageW(hwnd, WM_APP_VIDEO_FRAME, 0, 0);
            }
        }

        let _ = child.kill();
        let _ = child.wait();
        if let Ok(mut guard) = video.ffmpeg_pid.lock() {
            *guard = None;
        }
    });
}

fn create_dib_32(hdc: isize, w: i32, h: i32) -> (isize, *mut u8) {
    let mut bmi = BITMAPINFO {
        bmi_header: BITMAPINFOHEADER {
            bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            bi_width: w,
            bi_height: -h,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0],
    };
    let mut bits: *mut u8 = null_mut();
    let hbmp = unsafe { CreateDIBSection(hdc, &mut bmi, DIB_RGB_COLORS, &mut bits, 0, 0) };
    (hbmp, bits)
}

#[inline]
fn sdf_rounded_box(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r);
    let qy = (py - cy).abs() - (hy - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

#[inline]
unsafe fn blend_pixel_bgra(ptr: *mut u8, r: f32, g: f32, b: f32, alpha: f32) {
    if alpha <= 0.001 {
        return;
    }
    let a = alpha.min(1.0);
    let inv = 1.0 - a;
    let db = *ptr.add(0) as f32;
    let dg = *ptr.add(1) as f32;
    let dr = *ptr.add(2) as f32;
    *ptr.add(0) = (b * a + db * inv).clamp(0.0, 255.0) as u8;
    *ptr.add(1) = (g * a + dg * inv).clamp(0.0, 255.0) as u8;
    *ptr.add(2) = (r * a + dr * inv).clamp(0.0, 255.0) as u8;
}

unsafe fn blur_region_to_scratch(ui: &mut AppUi, x0: i32, y0: i32, rw: usize, rh: usize, radius: usize) {
    let len = rw * rh * 4;
    if ui.blur_tmp1.len() < len {
        ui.blur_tmp1.resize(len, 0);
    }
    if ui.blur_tmp2.len() < len {
        ui.blur_tmp2.resize(len, 0);
    }
    let src_stride = ui.width as usize * 4;
    let r = radius as isize;
    let win = (radius * 2 + 1) as u32;

    // Horizontal pass from frame_ptr -> blur_tmp1
    for y in 0..rh {
        let row_src = std::slice::from_raw_parts(
            ui.frame_ptr.add((y0 as usize + y) * src_stride + x0 as usize * 4),
            rw * 4,
        );
        let row_dst = &mut ui.blur_tmp1[y * rw * 4..(y + 1) * rw * 4];
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        for dx in -r..=r {
            let sx = dx.clamp(0, rw as isize - 1) as usize;
            let idx = sx * 4;
            sb += row_src[idx] as u32;
            sg += row_src[idx + 1] as u32;
            sr += row_src[idx + 2] as u32;
        }
        for x in 0..rw {
            let d = x * 4;
            row_dst[d] = (sb / win) as u8;
            row_dst[d + 1] = (sg / win) as u8;
            row_dst[d + 2] = (sr / win) as u8;
            row_dst[d + 3] = 255;

            let sub_x = (x as isize - r).clamp(0, rw as isize - 1) as usize * 4;
            let add_x = (x as isize + r + 1).clamp(0, rw as isize - 1) as usize * 4;
            sb = sb + row_src[add_x] as u32 - row_src[sub_x] as u32;
            sg = sg + row_src[add_x + 1] as u32 - row_src[sub_x + 1] as u32;
            sr = sr + row_src[add_x + 2] as u32 - row_src[sub_x + 2] as u32;
        }
    }

    // Vertical pass from blur_tmp1 -> blur_tmp2
    for x in 0..rw {
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        for dy in -r..=r {
            let sy = dy.clamp(0, rh as isize - 1) as usize;
            let idx = (sy * rw + x) * 4;
            sb += ui.blur_tmp1[idx] as u32;
            sg += ui.blur_tmp1[idx + 1] as u32;
            sr += ui.blur_tmp1[idx + 2] as u32;
        }
        for y in 0..rh {
            let d = (y * rw + x) * 4;
            ui.blur_tmp2[d] = (sb / win) as u8;
            ui.blur_tmp2[d + 1] = (sg / win) as u8;
            ui.blur_tmp2[d + 2] = (sr / win) as u8;
            ui.blur_tmp2[d + 3] = 255;

            let sub_y = (y as isize - r).clamp(0, rh as isize - 1) as usize;
            let add_y = (y as isize + r + 1).clamp(0, rh as isize - 1) as usize;
            let s_idx = (sub_y * rw + x) * 4;
            let a_idx = (add_y * rw + x) * 4;
            sb = sb + ui.blur_tmp1[a_idx] as u32 - ui.blur_tmp1[s_idx] as u32;
            sg = sg + ui.blur_tmp1[a_idx + 1] as u32 - ui.blur_tmp1[s_idx + 1] as u32;
            sr = sr + ui.blur_tmp1[a_idx + 2] as u32 - ui.blur_tmp1[s_idx + 2] as u32;
        }
    }
}

unsafe fn draw_sonoma_glass(
    ui: &mut AppUi,
    rc: RECT,
    radius: f32,
    tint: (u8, u8, u8),
    tint_alpha: f32,
    rim_accent: Option<(u8, u8, u8)>,
    active: bool,
    shadow_px: f32,
    blur_radius: usize,
) {
    if ui.frame_ptr.is_null() {
        return;
    }
    let w = (rc.right - rc.left) as f32;
    let h = (rc.bottom - rc.top) as f32;
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let hx = w * 0.5;
    let hy = h * 0.5;
    let cx = rc.left as f32 + hx;
    let cy = rc.top as f32 + hy;
    let r = radius.min(hx).min(hy);

    // Local backdrop blur inside rect (plus slight margin) before drawing shadows/tint
    let bx0 = rc.left.max(0);
    let by0 = rc.top.max(0);
    let bx1 = rc.right.min(ui.width);
    let by1 = rc.bottom.min(ui.height);
    let bw = (bx1 - bx0).max(0) as usize;
    let bh = (by1 - by0).max(0) as usize;
    if blur_radius > 0 && bw > 2 && bh > 2 {
        blur_region_to_scratch(ui, bx0, by0, bw, bh, blur_radius);
    }

    let pad = (shadow_px.ceil() as i32) + 8;
    let min_x = (rc.left - pad).max(0);
    let max_x = (rc.right + pad).min(ui.width);
    let min_y = (rc.top - pad).max(0);
    let max_y = (rc.bottom + pad + 8).min(ui.height);

    let stride = ui.width as usize * 4;
    let shadow_dy = 8.0_f32;
    let border_w = if active { 1.45 } else { 1.05 };

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        let row_ptr = ui.frame_ptr.add(y as usize * stride);
        let rel_y = ((py - rc.top as f32) / h).clamp(0.0, 1.0);
        let top_sheen = (1.0 - rel_y).powi(3) * 16.0;

        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let d = sdf_rounded_box(px, py, cx, cy, hx, hy, r);
            let dst = row_ptr.add(x as usize * 4);

            // Soft drop shadow outside the rounded pill
            if shadow_px > 0.5 && d > -1.0 {
                let ds = sdf_rounded_box(px, py - shadow_dy, cx, cy, hx, hy, r);
                if ds > -2.0 && ds < shadow_px {
                    let t = (1.0 - (ds.max(0.0) / shadow_px)).clamp(0.0, 1.0);
                    let outside = (d + 0.5).clamp(0.0, 1.0);
                    let sa = t * t * t * 0.36 * outside;
                    if sa > 0.002 {
                        blend_pixel_bgra(dst, 2.0, 4.0, 10.0, sa);
                    }
                }
            }

            if d < 0.5 {
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let (br, bg_c, bb) = if blur_radius > 0 && x >= bx0 && x < bx1 && y >= by0 && y < by1 {
                    let li = ((y - by0) as usize * bw + (x - bx0) as usize) * 4;
                    let raw_b = ui.blur_tmp2[li] as f32;
                    let raw_g = ui.blur_tmp2[li + 1] as f32;
                    let raw_r = ui.blur_tmp2[li + 2] as f32;
                    let lum = 0.299 * raw_r + 0.587 * raw_g + 0.114 * raw_b;
                    (
                        (lum + (raw_r - lum) * 1.28).clamp(0.0, 255.0),
                        (lum + (raw_g - lum) * 1.28).clamp(0.0, 255.0),
                        (lum + (raw_b - lum) * 1.28).clamp(0.0, 255.0),
                    )
                } else {
                    (*dst.add(2) as f32, *dst.add(1) as f32, *dst.add(0) as f32)
                };

                let inv_t = 1.0 - tint_alpha;
                let gr = (br * inv_t + tint.0 as f32 * tint_alpha + top_sheen).min(255.0);
                let gg = (bg_c * inv_t + tint.1 as f32 * tint_alpha + top_sheen).min(255.0);
                let gb = (bb * inv_t + tint.2 as f32 * tint_alpha + top_sheen * 1.1).min(255.0);

                let orig_b = *dst.add(0) as f32;
                let orig_g = *dst.add(1) as f32;
                let orig_r = *dst.add(2) as f32;
                let inv_c = 1.0 - cov;
                let mut out_r = gr * cov + orig_r * inv_c;
                let mut out_g = gg * cov + orig_g * inv_c;
                let mut out_b = gb * cov + orig_b * inv_c;

                if d > -(border_w + 0.5) {
                    let b_cov = cov * (d + border_w + 0.5).clamp(0.0, 1.0);
                    if b_cov > 0.001 {
                        let base_rim = (1.0 - rel_y * 0.65) * if active { 0.72 } else { 0.36 };
                        let (rr, rg, rb, ra) = if let Some(ac) = rim_accent {
                            let mix = if active { 0.72 } else { 0.35 };
                            (
                                255.0 * (1.0 - mix) + ac.0 as f32 * mix,
                                255.0 * (1.0 - mix) + ac.1 as f32 * mix,
                                255.0 * (1.0 - mix) + ac.2 as f32 * mix,
                                if active { 0.80 - rel_y * 0.22 } else { base_rim },
                            )
                        } else {
                            (245.0, 249.0, 255.0, base_rim)
                        };
                        let ba = ra * b_cov;
                        out_r = out_r * (1.0 - ba) + rr * ba;
                        out_g = out_g * (1.0 - ba) + rg * ba;
                        out_b = out_b * (1.0 - ba) + rb * ba;
                    }
                }

                *dst.add(0) = out_b.clamp(0.0, 255.0) as u8;
                *dst.add(1) = out_g.clamp(0.0, 255.0) as u8;
                *dst.add(2) = out_r.clamp(0.0, 255.0) as u8;
            }
        }
    }
}

unsafe fn draw_work_glyph(ui: &AppUi, cx: f32, cy: f32) {
    if ui.frame_ptr.is_null() {
        return;
    }
    let pad = 14;
    let min_x = (cx as i32 - pad).max(0);
    let max_x = (cx as i32 + pad).min(ui.width);
    let min_y = (cy as i32 - pad).max(0);
    let max_y = (cy as i32 + pad).min(ui.height);
    let stride = ui.width as usize * 4;

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        let row_ptr = ui.frame_ptr.add(y as usize * stride);
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let dx = px - cx;
            let dy = py - cy;
            let ax = dx.abs();
            let ay = dy.abs();
            let reach = 10.0_f32;
            if ax + ay < reach + 1.5 {
                let arm_h = (ay - (1.0 - (ax / reach).clamp(0.0, 1.0)).powi(2) * 3.0).max(ax - reach);
                let arm_v = (ax - (1.0 - (ay / reach).clamp(0.0, 1.0)).powi(2) * 3.0).max(ay - reach);
                let d_star = arm_h.min(arm_v);
                if d_star < 0.8 {
                    let cov = (0.7 - d_star).clamp(0.0, 1.0);
                    blend_pixel_bgra(row_ptr.add(x as usize * 4), 145.0, 226.0, 255.0, cov * 0.96);
                }
            }
        }
    }
}

unsafe fn draw_game_glyph(ui: &AppUi, cx: f32, cy: f32) {
    if ui.frame_ptr.is_null() {
        return;
    }
    let pad = 14;
    let min_x = (cx as i32 - pad).max(0);
    let max_x = (cx as i32 + pad).min(ui.width);
    let min_y = (cy as i32 - pad).max(0);
    let max_y = (cy as i32 + pad).min(ui.height);
    let stride = ui.width as usize * 4;

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        let row_ptr = ui.frame_ptr.add(y as usize * stride);
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let dx = px - cx;
            let dy = py - cy;
            let dist = dx.hypot(dy);
            let dst = row_ptr.add(x as usize * 4);

            let ring_d = (dist - 7.5).abs();
            if ring_d < 1.5 {
                let cov = (1.2 - ring_d).clamp(0.0, 1.0);
                blend_pixel_bgra(dst, 253.0, 164.0, 175.0, cov * 0.94);
            }
            let tick_h = dy.abs() < 1.1 && dx.abs() >= 5.0 && dx.abs() <= 11.2;
            let tick_v = dx.abs() < 1.1 && dy.abs() >= 5.0 && dy.abs() <= 11.2;
            if tick_h || tick_v {
                let ef = if tick_h { (1.1 - dy.abs()).clamp(0.0, 1.0) } else { (1.1 - dx.abs()).clamp(0.0, 1.0) };
                blend_pixel_bgra(dst, 255.0, 232.0, 236.0, ef * 0.95);
            }
            if dist < 2.2 {
                let cov = (2.1 - dist).clamp(0.0, 1.0);
                blend_pixel_bgra(dst, 251.0, 113.0, 133.0, cov);
            }
        }
    }
}

unsafe fn draw_shadow_text(
    hdc: isize,
    text: &[u16],
    rc: RECT,
    flags: u32,
    color: u32,
    shadow_offset: i32,
) {
    let mut sh = RECT {
        left: rc.left + 1,
        top: rc.top + shadow_offset,
        right: rc.right + 1,
        bottom: rc.bottom + shadow_offset,
    };
    SetTextColor(hdc, make_rgb(6, 10, 20));
    DrawTextW(hdc, text.as_ptr(), -1, &mut sh, flags);

    let mut fg = rc;
    SetTextColor(hdc, color);
    DrawTextW(hdc, text.as_ptr(), -1, &mut fg, flags);
}

unsafe fn draw_sonoma_pill(
    ui: &mut AppUi,
    hdc: isize,
    rc: RECT,
    keycap: &str,
    title: &str,
    sub: &str,
    tint: (u8, u8, u8),
    rim_accent: (u8, u8, u8),
    is_work: bool,
    active: bool,
) {
    draw_sonoma_glass(
        ui,
        rc,
        29.0,
        if active { tint } else { (15, 22, 38) },
        if active { 0.42 } else { 0.50 },
        Some(rim_accent),
        active,
        20.0,
        11,
    );

    let icx = rc.left as f32 + 31.0;
    let icy = (rc.top + rc.bottom) as f32 * 0.5;
    if is_work {
        draw_work_glyph(ui, icx, icy);
    } else {
        draw_game_glyph(ui, icx, icy);
    }

    // Small Apple keycap on right side of pill
    let key_rc = RECT {
        left: rc.right - 44,
        top: rc.top + 16,
        right: rc.right - 18,
        bottom: rc.bottom - 16,
    };
    draw_sonoma_glass(
        ui,
        key_rc,
        8.0,
        if active { rim_accent } else { (42, 52, 74) },
        if active { 0.36 } else { 0.52 },
        Some((255, 255, 255)),
        false,
        0.0,
        0,
    );
    SelectObject(hdc, ui.font_keycap);
    SetTextColor(hdc, make_rgb(248, 252, 255));
    let mut kr = key_rc;
    let w_hk = to_wide(keycap);
    DrawTextW(hdc, w_hk.as_ptr(), -1, &mut kr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    // Pill title + compact inline muted subtext
    SelectObject(hdc, ui.font_pill_title);
    let w_title = to_wide(title);
    let mut calc_t = RECT::default();
    DrawTextW(hdc, w_title.as_ptr(), -1, &mut calc_t, DT_SINGLELINE | DT_CALCRECT);
    let title_w = calc_t.right - calc_t.left;

    let title_rc = RECT {
        left: rc.left + 54,
        top: rc.top,
        right: rc.left + 54 + title_w + 4,
        bottom: rc.bottom,
    };
    SetTextColor(hdc, make_rgb(255, 255, 255));
    let mut tr = title_rc;
    DrawTextW(hdc, w_title.as_ptr(), -1, &mut tr, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    SelectObject(hdc, ui.font_pill_sub);
    SetTextColor(
        hdc,
        if active { make_rgb(220, 232, 248) } else { make_rgb(186, 200, 224) },
    );
    let mut sub_rc = RECT {
        left: title_rc.right + 8,
        top: rc.top + 1,
        right: key_rc.left - 10,
        bottom: rc.bottom,
    };
    let w_sub = to_wide(sub);
    DrawTextW(hdc, w_sub.as_ptr(), -1, &mut sub_rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
}

unsafe fn copy_bg_with_vignette(ui: &mut AppUi) {
    if ui.frame_ptr.is_null() {
        return;
    }
    let w = ui.width as usize;
    let h = ui.height as usize;
    let dst_slice = std::slice::from_raw_parts_mut(ui.frame_ptr, w * h * 4);
    for y in 0..h {
        let m = ui.vignette_lut[y] as u32;
        let row_off = y * w * 4;
        let src_row = &ui.bg_pixels[row_off..row_off + w * 4];
        let dst_row = &mut dst_slice[row_off..row_off + w * 4];
        if m >= 256 {
            dst_row.copy_from_slice(src_row);
        } else {
            for px in 0..w {
                let i = px * 4;
                dst_row[i] = ((src_row[i] as u32 * m) >> 8) as u8;
                dst_row[i + 1] = ((src_row[i + 1] as u32 * m) >> 8) as u8;
                dst_row[i + 2] = ((src_row[i + 2] as u32 * m) >> 8) as u8;
                dst_row[i + 3] = 255;
            }
        }
    }
}

fn sha256_hex(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (input.len() as u64) * 8;
    let mut msg = input.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write;
        let _ = write!(&mut out, "{word:08x}");
    }
    out
}

fn load_lock_config() -> (bool, String, usize, String) {
    let dir = boot_dir();
    let enabled_raw = fs::read_to_string(dir.join("boot_pin_enabled.txt")).unwrap_or_default();
    let hash_raw = fs::read_to_string(dir.join("pin_hash.txt"))
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let pin_len = fs::read_to_string(dir.join("pin_len.txt"))
        .ok()
        .and_then(|s| s.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let username = fs::read_to_string(dir.join("username.txt"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Vương".to_string());
    let enabled = enabled_raw.trim() == "1" && hash_raw.len() == 64;
    (enabled, hash_raw, pin_len, username)
}

fn load_avatar_bgra(size: usize) -> Vec<u8> {
    let dir = boot_dir();
    let img = fs::read(dir.join("avatar.jpg"))
        .ok()
        .and_then(|b| image::load_from_memory(&b).ok())
        .or_else(|| fs::read(dir.join("welcome_bg.jpg")).ok().and_then(|b| image::load_from_memory(&b).ok()))
        .or_else(|| image::load_from_memory(FALLBACK_POSTER).ok());

    let mut out = vec![0u8; size * size * 4];
    let Some(img) = img else {
        for px in out.chunks_exact_mut(4) {
            px[0] = 248;
            px[1] = 189;
            px[2] = 56;
            px[3] = 255;
        }
        return out;
    };

    let (iw, ih) = img.dimensions();
    let side = iw.min(ih);
    let ox = (iw - side) / 2;
    let oy = (ih - side) / 2;
    let cropped = img.crop_imm(ox, oy, side, side);
    let resized = cropped.resize_exact(size as u32, size as u32, image::imageops::FilterType::CatmullRom);
    let rgba = resized.to_rgba8();
    let src = rgba.as_raw();
    for i in 0..(size * size) {
        let s = i * 4;
        out[s] = src[s + 2];
        out[s + 1] = src[s + 1];
        out[s + 2] = src[s];
        out[s + 3] = 255;
    }
    out
}

unsafe fn draw_circular_avatar(ui: &mut AppUi, cx: f32, cy: f32, radius: f32, av_size: i32) {
    if ui.frame_ptr.is_null() || ui.avatar_pixels.len() < (av_size as usize * av_size as usize * 4) {
        return;
    }
    let shadow_pad = 22_i32;
    let ir = radius.ceil() as i32;
    let min_x = (cx as i32 - ir - shadow_pad).max(0);
    let max_x = (cx as i32 + ir + shadow_pad).min(ui.width);
    let min_y = (cy as i32 - ir - shadow_pad).max(0);
    let max_y = (cy as i32 + ir + shadow_pad + 10).min(ui.height);
    let stride = ui.width as usize * 4;
    let half = av_size as f32 * 0.5;
    let rim_w = 2.0_f32;

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        let row_ptr = ui.frame_ptr.add(y as usize * stride);
        let dy = py - cy;
        let sy = ((dy / radius) * half + half).clamp(0.0, av_size as f32 - 1.001);
        let iy = sy as usize;
        let fy = sy - iy as f32;
        let iy1 = (iy + 1).min(av_size as usize - 1);

        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let dx = px - cx;
            let dist = dx.hypot(dy);
            let dst = row_ptr.add(x as usize * 4);

            // Drop shadow below circular avatar
            if dist > radius - 1.0 {
                let sd = dx.hypot(dy - 8.0) - radius;
                if sd > -2.0 && sd < 20.0 {
                    let t = (1.0 - (sd.max(0.0) / 20.0)).clamp(0.0, 1.0);
                    let outside = (dist - radius + 0.5).clamp(0.0, 1.0);
                    let sa = t * t * t * 0.44 * outside;
                    if sa > 0.002 {
                        blend_pixel_bgra(dst, 2.0, 4.0, 12.0, sa);
                    }
                }
            }

            if dist < radius + 0.5 {
                let cov = (radius + 0.5 - dist).clamp(0.0, 1.0);
                let sx = ((dx / radius) * half + half).clamp(0.0, av_size as f32 - 1.001);
                let ix = sx as usize;
                let fx = sx - ix as f32;
                let ix1 = (ix + 1).min(av_size as usize - 1);

                let i00 = (iy * av_size as usize + ix) * 4;
                let i10 = (iy * av_size as usize + ix1) * 4;
                let i01 = (iy1 * av_size as usize + ix) * 4;
                let i11 = (iy1 * av_size as usize + ix1) * 4;
                let w00 = (1.0 - fx) * (1.0 - fy);
                let w10 = fx * (1.0 - fy);
                let w01 = (1.0 - fx) * fy;
                let w11 = fx * fy;

                let b = ui.avatar_pixels[i00] as f32 * w00
                    + ui.avatar_pixels[i10] as f32 * w10
                    + ui.avatar_pixels[i01] as f32 * w01
                    + ui.avatar_pixels[i11] as f32 * w11;
                let g = ui.avatar_pixels[i00 + 1] as f32 * w00
                    + ui.avatar_pixels[i10 + 1] as f32 * w10
                    + ui.avatar_pixels[i01 + 1] as f32 * w01
                    + ui.avatar_pixels[i11 + 1] as f32 * w11;
                let r = ui.avatar_pixels[i00 + 2] as f32 * w00
                    + ui.avatar_pixels[i10 + 2] as f32 * w10
                    + ui.avatar_pixels[i01 + 2] as f32 * w01
                    + ui.avatar_pixels[i11 + 2] as f32 * w11;

                blend_pixel_bgra(dst, r, g, b, cov);

                // Luminous Apple frosted white rim ring around avatar
                let d_edge = dist - radius;
                if d_edge > -(rim_w + 0.5) {
                    let b_cov = cov * (d_edge + rim_w + 0.5).clamp(0.0, 1.0);
                    let spec = (1.0 - ((dy / radius) + 1.0) * 0.25).clamp(0.45, 0.92);
                    blend_pixel_bgra(dst, 240.0, 248.0, 255.0, b_cov * spec);
                }
            }
        }
    }
}

unsafe fn draw_pin_dots(ui: &mut AppUi, cx: f32, cy: f32, count: usize) {
    if ui.frame_ptr.is_null() || count == 0 {
        return;
    }
    let shown = count.min(12);
    let spacing = if shown <= 6 { 18.0_f32 } else { 14.0_f32 };
    let r = if shown <= 6 { 4.6_f32 } else { 3.8_f32 };
    let start_x = cx - ((shown - 1) as f32 * spacing) * 0.5;
    let stride = ui.width as usize * 4;

    for idx in 0..shown {
        let dcx = start_x + idx as f32 * spacing;
        let min_x = (dcx as i32 - 8).max(0);
        let max_x = (dcx as i32 + 8).min(ui.width);
        let min_y = (cy as i32 - 8).max(0);
        let max_y = (cy as i32 + 8).min(ui.height);
        for y in min_y..max_y {
            let py = y as f32 + 0.5;
            let row_ptr = ui.frame_ptr.add(y as usize * stride);
            for x in min_x..max_x {
                let px = x as f32 + 0.5;
                let dist = (px - dcx).hypot(py - cy);
                if dist < r + 4.0 {
                    let dst = row_ptr.add(x as usize * 4);
                    if dist < r + 0.6 {
                        let cov = (r + 0.5 - dist).clamp(0.0, 1.0);
                        blend_pixel_bgra(dst, 255.0, 255.0, 255.0, cov);
                    } else {
                        let ha = (1.0 - (dist - r) / 4.0).powi(2) * 0.35;
                        blend_pixel_bgra(dst, 140.0, 220.0, 255.0, ha);
                    }
                }
            }
        }
    }
}

unsafe fn draw_arrow_glyph(ui: &mut AppUi, cx: f32, cy: f32) {
    if ui.frame_ptr.is_null() {
        return;
    }
    let min_x = (cx as i32 - 10).max(0);
    let max_x = (cx as i32 + 10).min(ui.width);
    let min_y = (cy as i32 - 10).max(0);
    let max_y = (cy as i32 + 10).min(ui.height);
    let stride = ui.width as usize * 4;

    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        let row_ptr = ui.frame_ptr.add(y as usize * stride);
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let dx = px - cx;
            let dy = py - cy;
            let shaft = dy.abs() < 1.1 && dx >= -5.5 && dx <= 4.5;
            let head = dx >= -0.5 && dx <= 5.5 && (dy.abs() - (5.0 - dx)).abs() < 1.25;
            if shaft || head {
                blend_pixel_bgra(row_ptr.add(x as usize * 4), 245.0, 250.0, 255.0, 0.94);
            }
        }
    }
}

unsafe fn render_ui(ui: &mut AppUi, hdc_win: isize) {
    GdiFlush();
    copy_bg_with_vignette(ui);

    let hdc = ui.frame_dc;
    SetBkMode(hdc, TRANSPARENT_BK);

    // 1. Top-left macOS Sonoma Lock Screen Date & Clock (shared on both Locked & Unlocked)
    let (date_str, time_str, _) = format_sonoma_datetime();
    SelectObject(hdc, ui.font_date);
    let w_date = to_wide(&date_str);
    draw_shadow_text(
        hdc,
        &w_date,
        RECT {
            left: 72,
            top: 48,
            right: 520,
            bottom: 80,
        },
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        make_rgb(242, 246, 255),
        2,
    );

    SelectObject(hdc, ui.font_clock);
    let w_time = to_wide(&time_str);
    draw_shadow_text(
        hdc,
        &w_time,
        RECT {
            left: 66,
            top: 76,
            right: 520,
            bottom: 186,
        },
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        make_rgb(252, 254, 255),
        4,
    );

    if ui.stage == UiStage::Locked {
        // Sonoma Lock Screen: Circular Anime Avatar + Display Name + Frosted PIN Pill
        let av_cx = ui.width as f32 * 0.5;
        let av_cy = ui.pin_rect.top as f32 - 84.0;
        draw_circular_avatar(ui, av_cx, av_cy, 48.0, 96);

        SelectObject(hdc, ui.font_greeting);
        let w_user = to_wide(&ui.username);
        draw_shadow_text(
            hdc,
            &w_user,
            RECT {
                left: 60,
                top: ui.pin_rect.top - 36,
                right: ui.width - 60,
                bottom: ui.pin_rect.top - 6,
            },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            make_rgb(252, 254, 255),
            2,
        );

        let err = ui.wrong_flash > 0;
        let pin_rc = ui.pin_rect;
        draw_sonoma_glass(
            ui,
            pin_rc,
            23.0,
            if err { (86, 22, 34) } else { (16, 24, 42) },
            if err { 0.58 } else { 0.48 },
            Some(if err { (251, 113, 133) } else { (180, 220, 255) }),
            true,
            22.0,
            11,
        );

        let sub_active = ui.hover == HoverTarget::Submit;
        let sub_rc = ui.submit_rect;
        draw_sonoma_glass(
            ui,
            sub_rc,
            15.0,
            if sub_active { (56, 189, 248) } else { (255, 255, 255) },
            if sub_active { 0.38 } else { 0.16 },
            Some((255, 255, 255)),
            sub_active,
            0.0,
            0,
        );
        draw_arrow_glyph(
            ui,
            (sub_rc.left + sub_rc.right) as f32 * 0.5,
            (sub_rc.top + sub_rc.bottom) as f32 * 0.5,
        );

        if ui.typed_pin.is_empty() {
            SelectObject(hdc, ui.font_pill_sub);
            let ph = to_wide("Nhập mã PIN...");
            let mut ph_rc = RECT {
                left: pin_rc.left + 20,
                top: pin_rc.top,
                right: sub_rc.left - 8,
                bottom: pin_rc.bottom,
            };
            SetTextColor(hdc, make_rgb(200, 214, 236));
            DrawTextW(hdc, ph.as_ptr(), -1, &mut ph_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        } else {
            let dots_cx = (pin_rc.left + 16 + sub_rc.left) as f32 * 0.5;
            let dots_cy = (pin_rc.top + pin_rc.bottom) as f32 * 0.5;
            draw_pin_dots(ui, dots_cx, dots_cy, ui.typed_pin.len());
        }

        SelectObject(hdc, ui.font_esc);
        let hint = if err {
            to_wide("Sai mã PIN, thử lại")
        } else {
            to_wide("Nhập mã PIN để mở khóa")
        };
        draw_shadow_text(
            hdc,
            &hint,
            RECT {
                left: 60,
                top: pin_rc.bottom + 12,
                right: ui.width - 60,
                bottom: pin_rc.bottom + 36,
            },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            if err { make_rgb(253, 164, 175) } else { make_rgb(210, 224, 244) },
            2,
        );
    } else {
        // Unlocked Stage: Floating Greeting + [1] Làm việc / [2] Chơi game + ESC Hint
        SelectObject(hdc, ui.font_greeting);
        let w_greet = to_wide(&ui.greeting);
        draw_shadow_text(
            hdc,
            &w_greet,
            RECT {
                left: 60,
                top: ui.work_rect.top - 54,
                right: ui.width - 60,
                bottom: ui.work_rect.top - 14,
            },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            make_rgb(252, 254, 255),
            3,
        );

        let work_active = ui.hover == HoverTarget::Work || (ui.hover == HoverTarget::None && ui.selected_idx == 0);
        let game_active = ui.hover == HoverTarget::Game || (ui.hover == HoverTarget::None && ui.selected_idx == 1);

        draw_sonoma_pill(
            ui,
            hdc,
            ui.work_rect,
            "1",
            "Làm việc",
            "Antigravity · Chrome",
            (20, 62, 92),
            (125, 211, 252),
            true,
            work_active,
        );

        draw_sonoma_pill(
            ui,
            hdc,
            ui.game_rect,
            "2",
            "Chơi game",
            "FPS Boost · Game",
            (78, 28, 44),
            (253, 164, 175),
            false,
            game_active,
        );

        let skip_active = ui.hover == HoverTarget::Skip;
        SelectObject(hdc, ui.font_esc);
        let w_esc = to_wide("ESC  ·  Về Desktop     |     ← → + Enter");
        draw_shadow_text(
            hdc,
            &w_esc,
            ui.skip_rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            if skip_active { make_rgb(255, 255, 255) } else { make_rgb(212, 224, 245) },
            2,
        );
    }

    BitBlt(hdc_win, 0, 0, ui.width, ui.height, hdc, 0, 0, SRCCOPY);
}

fn find_random_voice() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    for dir in [
        boot_dir().join("voice"),
        PathBuf::from(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod\themes\assets\voice"),
    ] {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    let lower = name.to_ascii_lowercase();
                    if lower.ends_with(".mp3") && lower.contains("tawa") {
                        candidates.push(path);
                    }
                }
            }
        }
        if !candidates.is_empty() {
            break;
        }
    }
    if candidates.is_empty() {
        return None;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or(0);
    Some(candidates.swap_remove(nanos % candidates.len()))
}

fn spawn_voice_thread() {
    let Some(path) = find_random_voice() else {
        return;
    };
    std::thread::spawn(move || {
        let p = path.to_string_lossy().replace('"', "");
        let open_cmd = to_wide(&format!(r#"open "{p}" type mpegvideo alias bootvoice"#));
        let play_cmd = to_wide("play bootvoice wait");
        let close_cmd = to_wide("close bootvoice");
        unsafe {
            let rc = mciSendStringW(open_cmd.as_ptr(), null_mut(), 0, 0);
            if rc == 0 {
                mciSendStringW(play_cmd.as_ptr(), null_mut(), 0, 0);
                mciSendStringW(close_cmd.as_ptr(), null_mut(), 0, 0);
            }
        }
    });
}

fn kill_pid_file(pid_path: &str) {
    if let Ok(raw) = fs::read_to_string(pid_path) {
        let pid = raw.trim();
        if !pid.is_empty() && pid.chars().all(|c| c.is_ascii_digit()) {
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", pid])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }
}

fn is_process_running(exe_name: &str) -> bool {
    let filter = format!("IMAGENAME eq {exe_name}");
    Command::new("tasklist")
        .args(["/FI", &filter, "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .to_ascii_lowercase()
                .contains(&exe_name.to_ascii_lowercase())
        })
        .unwrap_or(false)
}

fn launch_work_mode() {
    let gov_py = boot_dir().join("pc_optimizer").join("pc_game_governor.py");
    if gov_py.exists() {
        let _ = Command::new("pythonw.exe")
            .args([gov_py.to_string_lossy().as_ref(), "--restore"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    kill_pid_file(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\pc_valo_tiktok_optimizer\governor.pid");
    let _ = Command::new("wscript.exe")
        .arg(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod\antigravity_launcher.vbs")
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();

    let autoedu_vbs = Path::new(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\start_autoedu_monitor.vbs");
    if autoedu_vbs.exists() {
        let _ = Command::new("wscript.exe")
            .arg(autoedu_vbs)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    let chrome = Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe");
    if chrome.exists() && !is_process_running("chrome.exe") {
        let _ = Command::new(chrome)
            .creation_flags(DETACHED_PROCESS)
            .spawn();
    }
}

fn launch_game_mode() {
    kill_pid_file(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\logs\autoedu_worker.pid");
    kill_pid_file(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod\daemon.pid");

    // Silent zero-terminal activation: run pre-registered elevated task if present, else fallback silent PowerShell
    let task_ok = Command::new("schtasks.exe")
        .args(["/Run", "/TN", "Antigravity_Game_Boost"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !task_ok {
        let opt_ps1 = boot_dir().join("pc_optimizer").join("pc_optimizer.ps1");
        if opt_ps1.exists() {
            let _ = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    opt_ps1.to_string_lossy().as_ref(),
                    "-Mode",
                    "All",
                    "-Silent",
                    "-NoLaunch",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        } else {
            let gov_py = boot_dir().join("pc_optimizer").join("pc_game_governor.py");
            if gov_py.exists() {
                let _ = Command::new("pythonw.exe")
                    .args([gov_py.to_string_lossy().as_ref(), "--daemon"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
            }
        }
    }

    let riot = Path::new(r"C:\Riot Games\Riot Client\RiotClientServices.exe");
    if riot.exists() {
        let _ = Command::new(riot)
            .args(["--launch-product=valorant", "--launch-patchline=live"])
            .creation_flags(DETACHED_PROCESS)
            .spawn();
    }
}

unsafe fn try_unlock_pin(hwnd: isize, ui: &mut AppUi) {
    if ui.typed_pin.is_empty() {
        return;
    }
    if sha256_hex(ui.typed_pin.as_bytes()) == ui.pin_hash {
        ui.typed_pin.clear();
        ui.wrong_flash = 0;
        ui.stage = UiStage::Unlocked;
        ui.hover = HoverTarget::None;
        spawn_voice_thread();
        InvalidateRect(hwnd, null(), 0);
    } else {
        ui.typed_pin.clear();
        ui.wrong_flash = 4;
        InvalidateRect(hwnd, null(), 0);
    }
}

unsafe fn choose_and_exit(hwnd: isize, ui: &mut AppUi, choice: LaunchChoice) {
    ui.choice = choice;
    kill_ffmpeg_child(&ui.video);
    KillTimer(hwnd, TIMER_TICK);
    PostQuitMessage(0);
}

unsafe extern "system" fn wnd_proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppUi;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let ui = &mut *ptr;

    match msg {
        WM_ERASEBKGND => 1,
        WM_APP_VIDEO_FRAME => {
            if ui.video.frame_ready.swap(false, Ordering::AcqRel) {
                if let Ok(mut shared) = ui.video.shared_frame.lock() {
                    if shared.len() == ui.bg_pixels.len() {
                        std::mem::swap(&mut ui.bg_pixels, &mut *shared);
                    }
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            render_ui(ui, hdc);
            EndPaint(hwnd, &ps);
            0
        }
        WM_TIMER => {
            if wparam == TIMER_TICK {
                ui.timer_ticks = ui.timer_ticks.saturating_add(1);
                if ui.timer_ticks <= 4 {
                    SetForegroundWindow(hwnd);
                    SetFocus(hwnd);
                }
                let mut need_redraw = false;
                if ui.wrong_flash > 0 {
                    ui.wrong_flash -= 1;
                    need_redraw = true;
                }
                let (_, _, cur_min) = format_sonoma_datetime();
                if cur_min != ui.last_minute {
                    ui.last_minute = cur_min;
                    need_redraw = true;
                }
                if need_redraw {
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if !ui.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dw_flags: TME_LEAVE,
                    hwnd_track: hwnd,
                    dw_hover_time: 0,
                };
                TrackMouseEvent(&mut tme);
                ui.tracking_mouse = true;
            }
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let new_hover = if ui.stage == UiStage::Locked {
                if pt_in_rect(ui.submit_rect, x, y) {
                    HoverTarget::Submit
                } else {
                    HoverTarget::None
                }
            } else if pt_in_rect(ui.work_rect, x, y) {
                HoverTarget::Work
            } else if pt_in_rect(ui.game_rect, x, y) {
                HoverTarget::Game
            } else if pt_in_rect(ui.skip_rect, x, y) {
                HoverTarget::Skip
            } else {
                HoverTarget::None
            };
            SetCursor(if new_hover != HoverTarget::None {
                ui.cursor_hand
            } else {
                ui.cursor_arrow
            });
            if new_hover != ui.hover {
                ui.hover = new_hover;
                if new_hover == HoverTarget::Work {
                    ui.selected_idx = 0;
                } else if new_hover == HoverTarget::Game {
                    ui.selected_idx = 1;
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            ui.tracking_mouse = false;
            if ui.hover != HoverTarget::None {
                ui.hover = HoverTarget::None;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP => {
            if msg == WM_LBUTTONUP {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                if ui.stage == UiStage::Locked {
                    if pt_in_rect(ui.submit_rect, x, y) {
                        try_unlock_pin(hwnd, ui);
                    }
                } else if pt_in_rect(ui.work_rect, x, y) {
                    choose_and_exit(hwnd, ui, LaunchChoice::Work);
                } else if pt_in_rect(ui.game_rect, x, y) {
                    choose_and_exit(hwnd, ui, LaunchChoice::Game);
                } else if pt_in_rect(ui.skip_rect, x, y) {
                    choose_and_exit(hwnd, ui, LaunchChoice::None);
                }
            }
            0
        }
        WM_CHAR => {
            if ui.stage == UiStage::Locked {
                if let Some(ch) = char::from_u32(wparam as u32) {
                    if ch.is_ascii() && !ch.is_ascii_control() && ui.typed_pin.len() < 16 {
                        ui.typed_pin.push(ch);
                        ui.wrong_flash = 0;
                        if ui.pin_expected_len > 0 && ui.typed_pin.len() == ui.pin_expected_len {
                            try_unlock_pin(hwnd, ui);
                        } else {
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                }
            }
            0
        }
        WM_KEYDOWN => {
            if ui.stage == UiStage::Locked {
                match wparam {
                    VK_BACK => {
                        if ui.typed_pin.pop().is_some() {
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    VK_RETURN => try_unlock_pin(hwnd, ui),
                    VK_ESCAPE => {
                        if !ui.typed_pin.is_empty() {
                            ui.typed_pin.clear();
                            InvalidateRect(hwnd, null(), 0);
                        }
                    }
                    VK_F12 if GetKeyState(VK_SHIFT) < 0 => {
                        ui.typed_pin.clear();
                        ui.wrong_flash = 0;
                        ui.stage = UiStage::Unlocked;
                        spawn_voice_thread();
                        InvalidateRect(hwnd, null(), 0);
                    }
                    _ => {}
                }
                return 0;
            }
            match wparam {
                VK_1 | VK_NUMPAD1 => choose_and_exit(hwnd, ui, LaunchChoice::Work),
                VK_2 | VK_NUMPAD2 => choose_and_exit(hwnd, ui, LaunchChoice::Game),
                VK_ESCAPE => choose_and_exit(hwnd, ui, LaunchChoice::None),
                VK_LEFT => {
                    ui.selected_idx = 0;
                    InvalidateRect(hwnd, null(), 0);
                }
                VK_RIGHT => {
                    ui.selected_idx = 1;
                    InvalidateRect(hwnd, null(), 0);
                }
                VK_RETURN => {
                    let choice = if ui.selected_idx == 1 {
                        LaunchChoice::Game
                    } else {
                        LaunchChoice::Work
                    };
                    choose_and_exit(hwnd, ui, choice);
                }
                _ => {}
            }
            0
        }
        WM_CLOSE | WM_DESTROY => {
            kill_ffmpeg_child(&ui.video);
            KillTimer(hwnd, TIMER_TICK);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        let sw = GetSystemMetrics(SM_CXSCREEN).max(1280);
        let sh = GetSystemMetrics(SM_CYSCREEN).max(720);

        let bg_pixels = load_background_bgra(sw, sh);
        let avatar_pixels = load_avatar_bgra(96);
        let vignette_lut = build_vignette_lut(sh);
        let greeting = load_greeting();
        let (pin_enabled, pin_hash, pin_expected_len, username) = load_lock_config();
        let stage = if pin_enabled {
            UiStage::Locked
        } else {
            UiStage::Unlocked
        };
        let (_, _, cur_min) = format_sonoma_datetime();

        let video = Arc::new(VideoStreamState {
            shared_frame: Mutex::new(vec![0u8; bg_pixels.len()]),
            frame_ready: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            ffmpeg_pid: Mutex::new(None),
        });

        let h_inst = GetModuleHandleW(null());
        let screen_dc = GetDC(0);

        let frame_dc = CreateCompatibleDC(screen_dc);
        let (frame_dib, frame_ptr) = create_dib_32(screen_dc, sw, sh);
        let old_frame = SelectObject(frame_dc, frame_dib);

        let font_display = to_wide("Segoe UI Variable Display");
        let font_light = to_wide("Segoe UI Variable Display Light");
        let font_text = to_wide("Segoe UI Variable Text");
        let make_font = |family: &[u16], height: i32, weight: i32| -> isize {
            CreateFontW(
                -height,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                family.as_ptr(),
            )
        };

        let pin_w = 272;
        let pin_h = 46;
        let pin_x = (sw - pin_w) / 2;
        let pin_y = sh - 122;
        let pin_rect = RECT {
            left: pin_x,
            top: pin_y,
            right: pin_x + pin_w,
            bottom: pin_y + pin_h,
        };
        let submit_rect = RECT {
            left: pin_rect.right - 38,
            top: pin_rect.top + 8,
            right: pin_rect.right - 8,
            bottom: pin_rect.bottom - 8,
        };

        let pill_w = 316.min((sw - 100) / 2);
        let pill_h = 58;
        let gap = 18;
        let total_w = pill_w * 2 + gap;
        let start_x = (sw - total_w) / 2;
        let pill_y = sh - 116;

        let skip_w = 360.min(sw - 80);
        let skip_rect = RECT {
            left: (sw - skip_w) / 2,
            top: pill_y + pill_h + 14,
            right: (sw + skip_w) / 2,
            bottom: pill_y + pill_h + 40,
        };

        let mut ui = Box::new(AppUi {
            width: sw,
            height: sh,
            bg_pixels,
            avatar_pixels,
            vignette_lut,
            blur_tmp1: Vec::with_capacity(340 * 70 * 4),
            blur_tmp2: Vec::with_capacity(340 * 70 * 4),
            video: Arc::clone(&video),
            frame_dc,
            frame_ptr,
            font_clock: make_font(&font_light, 102, FW_THIN),
            font_date: make_font(&font_text, 20, FW_MEDIUM),
            font_greeting: make_font(&font_display, 27, FW_SEMIBOLD),
            font_pill_title: make_font(&font_display, 17, FW_BOLD),
            font_pill_sub: make_font(&font_text, 12, FW_NORMAL),
            font_keycap: make_font(&font_text, 13, FW_SEMIBOLD),
            font_esc: make_font(&font_text, 13, FW_MEDIUM),
            greeting,
            username,
            stage,
            pin_hash,
            pin_expected_len,
            typed_pin: String::new(),
            wrong_flash: 0,
            pin_rect,
            submit_rect,
            work_rect: RECT {
                left: start_x,
                top: pill_y,
                right: start_x + pill_w,
                bottom: pill_y + pill_h,
            },
            game_rect: RECT {
                left: start_x + pill_w + gap,
                top: pill_y,
                right: start_x + pill_w * 2 + gap,
                bottom: pill_y + pill_h,
            },
            skip_rect,
            hover: HoverTarget::None,
            selected_idx: 0,
            last_minute: cur_min,
            timer_ticks: 0,
            cursor_arrow: LoadCursorW(0, IDC_ARROW as *const u16),
            cursor_hand: LoadCursorW(0, IDC_HAND as *const u16),
            tracking_mouse: false,
            choice: LaunchChoice::None,
        });

        let class_name = to_wide("AntigravityBootWelcomeWin32");
        let title_name = to_wide("Antigravity Boot Welcome");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: h_inst,
            h_icon: LoadIconW(h_inst, 1usize as *const u16),
            h_cursor: ui.cursor_arrow,
            hbr_background: 0,
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title_name.as_ptr(),
            WS_POPUP,
            0,
            0,
            sw,
            sh,
            0,
            0,
            h_inst,
            null_mut(),
        );

        let ui_ptr = &mut *ui as *mut AppUi as isize;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, ui_ptr);

        ShowWindow(hwnd, SW_SHOW);
        InvalidateRect(hwnd, null(), 0);
        UpdateWindow(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        SetTimer(hwnd, TIMER_TICK, 500, 0);

        if ui.stage == UiStage::Unlocked {
            spawn_voice_thread();
        }
        spawn_video_decoder(hwnd, sw, sh, Arc::clone(&video));

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        kill_ffmpeg_child(&video);
        let choice = ui.choice;

        SelectObject(frame_dc, old_frame);
        DeleteObject(frame_dib);
        DeleteDC(frame_dc);
        ReleaseDC(0, screen_dc);
        DeleteObject(ui.font_clock);
        DeleteObject(ui.font_date);
        DeleteObject(ui.font_greeting);
        DeleteObject(ui.font_pill_title);
        DeleteObject(ui.font_pill_sub);
        DeleteObject(ui.font_keycap);
        DeleteObject(ui.font_esc);

        match choice {
            LaunchChoice::Work => launch_work_mode(),
            LaunchChoice::Game => launch_game_mode(),
            LaunchChoice::None => {}
        }
    }
}
