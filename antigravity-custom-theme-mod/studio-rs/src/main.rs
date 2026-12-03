#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path as AxumPath, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{delete, get, post},
    Router,
};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::{
    fs,
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder},
    window::{Fullscreen, Icon, WindowBuilder},
};
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio_util::io::ReaderStream;
use tower_http::cors::CorsLayer;
use wry::WebViewBuilder;

const STUDIO_HTML: &str = include_str!("studio.html");
const WELCOME_HTML: &str = include_str!("welcome.html");
const STUDIO_ICON_PNG: &[u8] = include_bytes!("../../themes/assets/anime_studio_icon.png");

#[derive(Clone)]
struct AppState {
    user_media_dir: PathBuf,
    assets_dir: PathBuf,
    downloads_video_dir: PathBuf,
    thumb_dir: PathBuf,
    config_file: PathBuf,
    pid_file: PathBuf,
    payload_file: PathBuf,
}

#[derive(Serialize)]
struct MediaItem {
    name: String,
    kind: String,
    bucket: String,
    source_label: String,
    url: String,
    size_mb: f64,
    mtime: u64,
    is_preset: bool,
}

fn boot_dir_path() -> PathBuf {
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| r"C:\Users\vuong".into());
    PathBuf::from(home).join(".antigravity_boot")
}

fn find_repo_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        let mut cur = exe.parent().map(|p| p.to_path_buf());
        while let Some(dir) = cur {
            if dir.join("themes").is_dir() && dir.join("daemon").is_dir() {
                return dir;
            }
            cur = dir.parent().map(|p| p.to_path_buf());
        }
    }
    PathBuf::from(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod")
}

fn is_port_open(port: u16) -> bool {
    let addr: SocketAddr = format!("127.0.0.1:{}", port).parse().unwrap();
    TcpStream::connect_timeout(&addr, Duration::from_millis(90)).is_ok()
}

fn is_pid_alive(pid: u32) -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Ok(out) = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let txt = String::from_utf8_lossy(&out.stdout);
            return txt.contains(&pid.to_string());
        }
    }
    false
}

fn default_config() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("themeName".into(), json!("Gemini-chan Live"));
    m.insert("bubbleName".into(), json!("Gemini-chan Live"));
    m.insert("inputStyle".into(), json!("sync"));
    m.insert("dimming".into(), json!(69));
    m.insert("wpEnabled".into(), json!(true));
    m.insert("wpMode".into(), json!("video"));
    m.insert("customWp".into(), json!(""));
    m.insert("customVideo".into(), json!("assets/wallpapergeminichan.mp4"));
    m.insert("taskVoiceEnabled".into(), json!(true));
    m.insert("taskVoiceVol".into(), json!(85));
    m.insert(
        "customGreetings".into(),
        json!(["Chào chủ nhân, chủ nhân muốn hỏi gì nào"]),
    );
    m.insert("userAvatar".into(), json!(""));
    m.insert("agentAvatar".into(), json!(""));
    m.insert("glassBlur".into(), json!(3));
    m.insert("avatarSize".into(), json!(32));
    m.insert("avatarRadius".into(), json!(50));
    m.insert("bootIntro".into(), json!(true));
    m.insert("sketchReveal".into(), json!(true));
    m.insert("tawaGreeting".into(), json!(true));
    m.insert("cuteFontEnabled".into(), json!(true));
    m.insert("cuteFont".into(), json!("Quicksand"));
    m.insert("cuteFontSize".into(), json!(14));
    m.insert("bootWpUrl".into(), json!(""));
    m.insert("bootWpKind".into(), json!(""));
    m.insert("bootAvatarUrl".into(), json!(""));
    m.insert("discordThemeEnabled".into(), json!(true));
    m.insert("zaloThemeEnabled".into(), json!(true));
    m.insert("discordLiveVideo".into(), json!(true));
    m.insert("zaloLiveVideo".into(), json!(true));
    m.insert("discordCustomBg".into(), json!(""));
    m.insert("zaloCustomBg".into(), json!(""));
    m.insert("discordDimming".into(), json!(24));
    m.insert("zaloDimming".into(), json!(24));
    m.insert("discordGlassOpacity".into(), json!(36));
    m.insert("zaloGlassOpacity".into(), json!(36));
    m.insert("discordBgBrightness".into(), json!(108));
    m.insert("zaloBgBrightness".into(), json!(108));
    m.insert("chatTextColor".into(), json!("#ffffff"));
    m.insert("chatBubbleOpacity".into(), json!(58));
    m.insert("_studioSyncTs".into(), json!(0));
    m
}

fn load_config(state: &AppState) -> Value {
    let mut cfg = default_config();
    if let Ok(raw) = fs::read_to_string(&state.config_file) {
        if let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(&raw) {
            for (k, v) in saved {
                cfg.insert(k, v);
            }
        }
    }
    Value::Object(cfg)
}

fn resolve_theme_media_path(state: &AppState, rel: &str) -> Option<PathBuf> {
    let norm = rel.trim().replace('\\', "/");
    if norm.is_empty() {
        return None;
    }
    let p = if let Some(rest) = norm.strip_prefix("assets/") {
        state.assets_dir.join(rest)
    } else if let Some(rest) = norm.strip_prefix("downloads_video/") {
        state.downloads_video_dir.join(rest)
    } else if let Some(rest) = norm.strip_prefix("user_media/") {
        state.user_media_dir.join(rest)
    } else if let Some(rest) = norm.strip_prefix("thumbnails/") {
        state.thumb_dir.join(rest)
    } else {
        PathBuf::from(&norm)
    };
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

fn resolve_studio_ffmpeg_exe() -> String {
    let hint = boot_dir_path().join("ffmpeg_path.txt");
    if let Ok(raw) = fs::read_to_string(hint) {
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

fn run_ffmpeg_hidden(ffmpeg: &str, args: &[&str]) -> bool {
    let mut cmd = std::process::Command::new(ffmpeg);
    cmd.args(args);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

fn sync_boot_welcome_cache(state: &AppState, cfg: &Value) {
    let state = state.clone();
    let cfg = cfg.clone();
    std::thread::spawn(move || {
        let boot_dir = boot_dir_path();
        let _ = fs::create_dir_all(&boot_dir);

        let ffmpeg = resolve_studio_ffmpeg_exe();
        let _ = fs::write(boot_dir.join("ffmpeg_path.txt"), &ffmpeg);

        let greeting = cfg
            .get("customGreetings")
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.iter().find_map(|g| g.as_str().map(str::trim).filter(|s| !s.is_empty())))
            .unwrap_or("Chào chủ nhân, chủ nhân muốn hỏi gì nào");
        let _ = fs::write(boot_dir.join("greeting.txt"), greeting);

        let boot_url = cfg.get("bootWpUrl").and_then(|v| v.as_str()).unwrap_or("").trim();
        let boot_kind = cfg.get("bootWpKind").and_then(|v| v.as_str()).unwrap_or("").trim();
        let wp_mode = cfg.get("wpMode").and_then(|v| v.as_str()).unwrap_or("video");
        let vid_rel = cfg.get("customVideo").and_then(|v| v.as_str()).unwrap_or("");
        let img_rel = cfg.get("customWp").and_then(|v| v.as_str()).unwrap_or("");

        let primary = if !boot_url.is_empty() {
            resolve_theme_media_path(&state, boot_url)
        } else {
            None
        }
        .or_else(|| {
            if wp_mode == "video" {
                resolve_theme_media_path(&state, vid_rel).or_else(|| resolve_theme_media_path(&state, img_rel))
            } else {
                resolve_theme_media_path(&state, img_rel).or_else(|| resolve_theme_media_path(&state, vid_rel))
            }
        });

        let Some(src) = primary else {
            return;
        };
        let src_str = src.to_string_lossy().into_owned();
        let ext = src
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        let is_video = boot_kind == "video"
            || matches!(ext.as_str(), "mp4" | "webm" | "mov" | "mkv" | "m4v" | "gif");

        let jpg_tmp = boot_dir.join("welcome_bg.tmp.jpg");
        let jpg_dst = boot_dir.join("welcome_bg.jpg");
        let jpg_tmp_s = jpg_tmp.to_string_lossy().into_owned();

        if matches!(ext.as_str(), "jpg" | "jpeg") {
            let _ = fs::copy(&src, &jpg_dst);
        } else if is_video {
            let ss = if ext == "gif" { "0.0" } else { "0.5" };
            if run_ffmpeg_hidden(
                &ffmpeg,
                &["-y", "-ss", ss, "-i", &src_str, "-frames:v", "1", "-vf", "scale=1920:-1", "-q:v", "3", &jpg_tmp_s],
            ) {
                let _ = fs::rename(&jpg_tmp, &jpg_dst);
            }
        } else if run_ffmpeg_hidden(
            &ffmpeg,
            &["-y", "-i", &src_str, "-frames:v", "1", "-vf", "scale=1920:-1", "-q:v", "3", &jpg_tmp_s],
        ) {
            let _ = fs::rename(&jpg_tmp, &jpg_dst);
        }

        if is_video {
            let mp4_tmp = boot_dir.join("welcome_bg.tmp.mp4");
            let mp4_dst = boot_dir.join("welcome_bg.mp4");
            let mp4_tmp_s = mp4_tmp.to_string_lossy().into_owned();
            if run_ffmpeg_hidden(
                &ffmpeg,
                &[
                    "-y",
                    "-i",
                    &src_str,
                    "-vf",
                    "scale=min(1920\\,iw):-2,fps=24",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "veryfast",
                    "-crf",
                    "22",
                    "-pix_fmt",
                    "yuv420p",
                    "-an",
                    "-movflags",
                    "+faststart",
                    &mp4_tmp_s,
                ],
            ) {
                let _ = fs::rename(&mp4_tmp, &mp4_dst);
                let _ = fs::write(boot_dir.join("boot_mode.txt"), "video");
            }
        } else {
            let _ = fs::write(boot_dir.join("boot_mode.txt"), "image");
        }
    });
}

fn save_config(state: &AppState, incoming: Map<String, Value>) -> Result<Value, String> {
    let mut cfg = match load_config(state) {
        Value::Object(m) => m,
        _ => default_config(),
    };
    for (k, v) in incoming {
        cfg.insert(k, v);
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    cfg.insert("_studioSyncTs".into(), json!(ts));

    let out = Value::Object(cfg);
    let pretty = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?;
    fs::write(&state.config_file, pretty).map_err(|e| e.to_string())?;

    if state.payload_file.exists() {
        if let Ok(f) = fs::OpenOptions::new().write(true).open(&state.payload_file) {
            let _ = f.set_modified(SystemTime::now());
        }
    }
    sync_boot_welcome_cache(state, &out);
    Ok(out)
}

async fn api_index() -> Html<&'static str> {
    Html(STUDIO_HTML)
}

async fn api_welcome() -> Html<&'static str> {
    Html(WELCOME_HTML)
}

async fn api_favicon(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    stream_file_range(state.assets_dir.join("anime_studio_icon.ico"), &headers).await
}

async fn api_status(State(state): State<Arc<AppState>>) -> Json<Value> {
    let mut daemon_pid: Option<u32> = None;
    let mut daemon_alive = false;
    if let Ok(pid_txt) = fs::read_to_string(&state.pid_file) {
        if let Ok(pid) = pid_txt.trim().parse::<u32>() {
            daemon_pid = Some(pid);
            daemon_alive = is_pid_alive(pid);
        }
    }
    let cdp_9222 = is_port_open(9222);
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let mut devtools_port: Option<u16> = None;
    for sub in ["antigravity", "Antigravity"] {
        let pf = Path::new(&appdata).join(sub).join("DevToolsActivePort");
        if let Ok(txt) = fs::read_to_string(&pf) {
            if let Some(first) = txt.lines().next() {
                if let Ok(p) = first.trim().parse::<u16>() {
                    devtools_port = Some(p);
                    break;
                }
            }
        }
    }
    let attached = cdp_9222 || devtools_port.map(is_port_open).unwrap_or(false);
    let discord_attached = is_port_open(9223);
    let zalo_attached = is_port_open(9224);
    Json(json!({
        "daemon_running": daemon_alive,
        "daemon_pid": daemon_pid,
        "cdp_port_9222_open": cdp_9222,
        "devtools_active_port": devtools_port,
        "antigravity_attached": attached,
        "discord_attached": discord_attached,
        "zalo_attached": zalo_attached,
    }))
}

async fn api_get_config(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(load_config(&state))
}

async fn api_save_config(
    State(state): State<Arc<AppState>>,
    Json(incoming): Json<Map<String, Value>>,
) -> Response {
    match save_config(&state, incoming) {
        Ok(cfg) => Json(json!({ "status": "ok", "config": cfg })).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn api_set_boot_wallpaper(
    State(state): State<Arc<AppState>>,
    Json(incoming): Json<Map<String, Value>>,
) -> Response {
    let mut patch = Map::new();
    let url = incoming
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let kind = incoming
        .get("kind")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    patch.insert("bootWpUrl".into(), json!(url));
    patch.insert("bootWpKind".into(), json!(kind));
    match save_config(&state, patch) {
        Ok(cfg) => Json(json!({ "status": "ok", "config": cfg })).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn api_boot_preview() -> Json<Value> {
    let exe = boot_dir_path().join("antigravity-boot-welcome.exe");
    let mut ok = false;
    if exe.exists() {
        let mut cmd = std::process::Command::new(exe);
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0000_0008);
        }
        ok = cmd.spawn().is_ok();
    }
    Json(json!({ "ok": ok }))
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

async fn api_get_boot_security(State(state): State<Arc<AppState>>) -> Json<Value> {
    let boot_dir = boot_dir_path();
    let pin_enabled = fs::read_to_string(boot_dir.join("boot_pin_enabled.txt"))
        .map(|s| s.trim() == "1")
        .unwrap_or(false);
    let has_pin = fs::read_to_string(boot_dir.join("pin_hash.txt"))
        .map(|s| s.trim().len() == 64)
        .unwrap_or(false);
    let username = fs::read_to_string(boot_dir.join("username.txt"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Vương".to_string());
    let cfg = load_config(&state);
    let avatar_url = cfg.get("bootAvatarUrl").and_then(|v| v.as_str()).unwrap_or("");
    Json(json!({
        "pinEnabled": pin_enabled,
        "hasPin": has_pin,
        "username": username,
        "avatarUrl": avatar_url,
    }))
}

async fn api_set_boot_security(
    State(state): State<Arc<AppState>>,
    Json(incoming): Json<Map<String, Value>>,
) -> Response {
    let boot_dir = boot_dir_path();
    let _ = fs::create_dir_all(&boot_dir);

    if let Some(en) = incoming.get("pinEnabled").and_then(|v| v.as_bool()) {
        let _ = fs::write(boot_dir.join("boot_pin_enabled.txt"), if en { "1" } else { "0" });
    }
    if let Some(name) = incoming.get("username").and_then(|v| v.as_str()) {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            let _ = fs::write(boot_dir.join("username.txt"), trimmed);
        }
    }
    if let Some(pin) = incoming.get("pin").and_then(|v| v.as_str()) {
        let trimmed = pin.trim();
        if !trimmed.is_empty() {
            let hash = sha256_hex(trimmed.as_bytes());
            let _ = fs::write(boot_dir.join("pin_hash.txt"), hash);
            let _ = fs::write(boot_dir.join("pin_len.txt"), trimmed.len().to_string());
        }
    }
    if let Some(av_url) = incoming.get("avatarUrl").and_then(|v| v.as_str()) {
        let trimmed = av_url.trim().to_string();
        if !trimmed.is_empty() {
            if let Some(src) = resolve_theme_media_path(&state, &trimmed) {
                let ffmpeg = resolve_studio_ffmpeg_exe();
                let dst = boot_dir.join("avatar.jpg");
                let tmp = boot_dir.join("avatar.tmp.jpg");
                let src_s = src.to_string_lossy().into_owned();
                let tmp_s = tmp.to_string_lossy().into_owned();
                if run_ffmpeg_hidden(
                    &ffmpeg,
                    &[
                        "-y",
                        "-i",
                        &src_s,
                        "-frames:v",
                        "1",
                        "-vf",
                        "crop=min(iw\\,ih):min(iw\\,ih),scale=256:256",
                        "-q:v",
                        "2",
                        &tmp_s,
                    ],
                ) {
                    let _ = fs::rename(&tmp, &dst);
                }
            }
        }
        let mut patch = Map::new();
        patch.insert("bootAvatarUrl".into(), json!(trimmed));
        let _ = save_config(&state, patch);
    }

    api_get_boot_security(State(state)).await.into_response()
}

fn classify_kind(ext: &str) -> &'static str {
    match ext {
        "mp4" | "webm" | "mov" | "m4v" => "video",
        "png" | "jpg" | "jpeg" | "webp" | "gif" => "image",
        "mp3" | "wav" | "ogg" | "m4a" => "audio",
        _ => "other",
    }
}

fn scan_dir(dir: &Path, bucket: &str, is_preset: bool, source_label: &str) -> Vec<MediaItem> {
    let skip = [
        "agy-icon-color.png",
        "starfield-boot-bg.jpg",
        "anime_studio_icon.ico",
        "anime_studio_icon.png",
    ];
    let mut items = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return items,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if skip.contains(&name.as_str()) {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let kind = classify_kind(&ext).to_string();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let size_mb = ((meta.len() as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0;
        items.push(MediaItem {
            url: format!("{}/{}", bucket, name),
            name,
            kind,
            bucket: bucket.to_string(),
            source_label: source_label.to_string(),
            size_mb,
            mtime,
            is_preset,
        });
    }
    items.sort_by(|a, b| b.mtime.cmp(&a.mtime));
    items
}

async fn api_list_media(State(state): State<Arc<AppState>>) -> Json<Value> {
    let mut items = Vec::new();
    items.extend(scan_dir(
        &state.downloads_video_dir,
        "downloads_video",
        true,
        r"Downloads\Video",
    ));
    items.extend(scan_dir(
        &state.user_media_dir,
        "user_media",
        false,
        "Đã tải lên",
    ));
    items.extend(scan_dir(&state.assets_dir, "assets", true, "Bản gốc"));
    Json(json!({ "media": items }))
}

async fn api_upload(State(state): State<Arc<AppState>>, mut multipart: Multipart) -> Response {
    while let Ok(Some(field)) = multipart.next_field().await {
        let filename = field.file_name().unwrap_or("upload.bin").to_string();
        let data = match field.bytes().await {
            Ok(b) if !b.is_empty() => b,
            _ => return (StatusCode::BAD_REQUEST, "Empty upload").into_response(),
        };
        let digest = format!("{:x}", md5::compute(&data));
        let clean: String = filename
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let target_name = format!("{}_{}", &digest[..8], clean);
        let target_path = state.user_media_dir.join(&target_name);
        if let Err(e) = fs::write(&target_path, &data) {
            return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
        }
        let ext = target_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let kind = classify_kind(&ext);
        let size_mb = ((data.len() as f64 / (1024.0 * 1024.0)) * 100.0).round() / 100.0;
        let mtime = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        return Json(json!({
            "status": "ok",
            "media": {
                "name": target_name,
                "kind": kind,
                "bucket": "user_media",
                "source_label": "Đã tải lên",
                "url": format!("user_media/{}", target_name),
                "size_mb": size_mb,
                "mtime": mtime,
                "is_preset": false
            }
        }))
        .into_response();
    }
    (StatusCode::BAD_REQUEST, "No file field").into_response()
}

async fn api_delete_media(
    State(state): State<Arc<AppState>>,
    AxumPath(filename): AxumPath<String>,
) -> Response {
    let clean = match Path::new(&filename).file_name().and_then(|s| s.to_str()) {
        Some(n) => n,
        None => return (StatusCode::BAD_REQUEST, "Invalid filename").into_response(),
    };
    let target = state.user_media_dir.join(clean);
    if !target.exists() {
        return (StatusCode::NOT_FOUND, "File not found").into_response();
    }
    match fs::remove_file(&target) {
        Ok(_) => Json(json!({ "status": "ok", "deleted": clean })).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

fn mime_for_ext(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "webp" => "image/webp",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        _ => "application/octet-stream",
    }
}

async fn stream_file_range(file_path: PathBuf, headers: &HeaderMap) -> Response {
    let meta = match tokio::fs::metadata(&file_path).await {
        Ok(m) if m.is_file() => m,
        _ => return (StatusCode::NOT_FOUND, "Not found").into_response(),
    };
    let file_size = meta.len();
    let content_type = mime_for_ext(&file_path);

    let range_str = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim());

    if let Some(range) = range_str {
        if let Some(spec) = range.strip_prefix("bytes=") {
            let parts: Vec<&str> = spec.split('-').collect();
            if parts.len() == 2 {
                if let Ok(start) = parts[0].parse::<u64>() {
                    let end = if parts[1].is_empty() {
                        file_size.saturating_sub(1)
                    } else {
                        parts[1].parse::<u64>().unwrap_or(file_size.saturating_sub(1))
                    };
                    if start >= file_size || end >= file_size || start > end {
                        return Response::builder()
                            .status(StatusCode::RANGE_NOT_SATISFIABLE)
                            .header(header::CONTENT_RANGE, format!("bytes */{}", file_size))
                            .body(Body::empty())
                            .unwrap();
                    }
                    let len = end - start + 1;
                    let mut file = match tokio::fs::File::open(&file_path).await {
                        Ok(f) => f,
                        Err(_) => return (StatusCode::NOT_FOUND, "Not found").into_response(),
                    };
                    if file.seek(SeekFrom::Start(start)).await.is_err() {
                        return (StatusCode::INTERNAL_SERVER_ERROR, "Seek failed").into_response();
                    }
                    let stream = ReaderStream::with_capacity(file.take(len), 64 * 1024);
                    return Response::builder()
                        .status(StatusCode::PARTIAL_CONTENT)
                        .header(header::CONTENT_TYPE, content_type)
                        .header(header::ACCEPT_RANGES, "bytes")
                        .header(
                            header::CONTENT_RANGE,
                            format!("bytes {}-{}/{}", start, end, file_size),
                        )
                        .header(header::CONTENT_LENGTH, len.to_string())
                        .body(Body::from_stream(stream))
                        .unwrap();
                }
            }
        }
    }

    let file = match tokio::fs::File::open(&file_path).await {
        Ok(f) => f,
        Err(_) => return (StatusCode::NOT_FOUND, "Not found").into_response(),
    };
    let stream = ReaderStream::with_capacity(file, 64 * 1024);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, file_size.to_string())
        .body(Body::from_stream(stream))
        .unwrap()
}

async fn serve_media(
    State(state): State<Arc<AppState>>,
    AxumPath((bucket, filename)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let clean = match Path::new(&filename).file_name().and_then(|s| s.to_str()) {
        Some(n) => n,
        None => return (StatusCode::BAD_REQUEST, "Invalid filename").into_response(),
    };
    let base = match bucket.as_str() {
        "user_media" => &state.user_media_dir,
        "assets" => &state.assets_dir,
        "downloads_video" => &state.downloads_video_dir,
        _ => return (StatusCode::BAD_REQUEST, "Invalid bucket").into_response(),
    };
    stream_file_range(base.join(clean), &headers).await
}

async fn serve_thumb(
    State(state): State<Arc<AppState>>,
    AxumPath((bucket, filename)): AxumPath<(String, String)>,
) -> Response {
    let clean = match Path::new(&filename).file_name().and_then(|s| s.to_str()) {
        Some(n) => n,
        None => return (StatusCode::BAD_REQUEST, "Invalid filename").into_response(),
    };
    if !matches!(bucket.as_str(), "user_media" | "assets" | "downloads_video") {
        return (StatusCode::BAD_REQUEST, "Invalid bucket").into_response();
    }
    let thumb_path = state.thumb_dir.join(format!("{}__{}.jpg", bucket, clean));
    match tokio::fs::read(&thumb_path).await {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "public, max-age=86400")
            .body(Body::from(bytes))
            .unwrap(),
        Err(_) => (StatusCode::NOT_FOUND, "No thumb").into_response(),
    }
}

fn ensure_daemon_started(repo_root: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let vbs = repo_root.join("silent-start.vbs");
        if vbs.exists() {
            let _ = std::process::Command::new("wscript.exe")
                .arg(vbs)
                .current_dir(repo_root)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }
}

fn play_boot_voice_mp3(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        if !path.exists() {
            return;
        }
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "winmm")]
        extern "system" {
            fn mciSendStringW(
                lpszCommand: *const u16,
                lpszReturnString: *mut u16,
                cchReturn: u32,
                hwndCallback: usize,
            ) -> u32;
        }

        let send = |cmd: &str| {
            let wide: Vec<u16> = OsStr::new(cmd).encode_wide().chain(Some(0)).collect();
            unsafe { mciSendStringW(wide.as_ptr(), std::ptr::null_mut(), 0, 0) };
        };
        send("close agywelcome");
        let open_cmd = format!("open \"{}\" type mpegvideo alias agywelcome", path.display());
        send(&open_cmd);
        send("play agywelcome");
    }
}

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(STUDIO_ICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(api_index))
        .route("/welcome", get(api_welcome))
        .route("/favicon.ico", get(api_favicon))
        .route("/api/status", get(api_status))
        .route("/api/config", get(api_get_config).post(api_save_config))
        .route("/api/boot-wallpaper", post(api_set_boot_wallpaper))
        .route("/api/boot-preview", post(api_boot_preview))
        .route("/api/boot-security", get(api_get_boot_security).post(api_set_boot_security))
        .route("/api/media", get(api_list_media))
        .route("/api/upload", post(api_upload))
        .route("/api/media/:filename", delete(api_delete_media))
        .route("/media/:bucket/:filename", get(serve_media))
        .route("/thumb/:bucket/:filename", get(serve_thumb))
        .layer(DefaultBodyLimit::max(512 * 1024 * 1024))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

fn run_http_server(state: Arc<AppState>) {
    let app = build_router(state);
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(async move {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:8765")
            .await
            .expect("bind 127.0.0.1:8765");
        axum::serve(listener, app).await.expect("serve axum");
    });
}

fn start_ephemeral_server(state: Arc<AppState>) -> u16 {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind 127.0.0.1:0");
    let port = std_listener.local_addr().unwrap().port();
    std_listener.set_nonblocking(true).expect("set_nonblocking");
    std::thread::spawn(move || {
        let app = build_router(state);
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let listener =
                tokio::net::TcpListener::from_std(std_listener).expect("from_std listener");
            let _ = axum::serve(listener, app).await;
        });
    });
    port
}

fn stop_pid_file(pid_path: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Ok(txt) = fs::read_to_string(pid_path) {
            if let Ok(pid) = txt.trim().parse::<u32>() {
                let _ = std::process::Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/F"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
            }
        }
    }
}

fn launch_work_mode(repo_root: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let caidat_root = Path::new(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG");

        // 1. Stop Valorant/PC governor daemon silently
        let gov_py = boot_dir_path().join("pc_optimizer").join("pc_game_governor.py");
        if gov_py.exists() {
            let _ = std::process::Command::new("pythonw.exe")
                .args([gov_py.to_string_lossy().as_ref(), "--restore"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        stop_pid_file(&caidat_root.join(r"pc_valo_tiktok_optimizer\governor.pid"));

        // 2. Start Antigravity (Theme Daemon + Studio + CDP 9222)
        let agy_launcher = repo_root.join("antigravity_launcher.vbs");
        if agy_launcher.exists() {
            let _ = std::process::Command::new("wscript.exe")
                .arg(agy_launcher)
                .current_dir(repo_root)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }

        // 3. Start Antigravity Tools (:8045) + Hydrogen Dispatcher + AutoEdu Monitor
        let autoedu_vbs = caidat_root.join("start_autoedu_monitor.vbs");
        if autoedu_vbs.exists() {
            let _ = std::process::Command::new("wscript.exe")
                .arg(autoedu_vbs)
                .current_dir(caidat_root)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }

        // 4. Open Chrome if not already running
        let chrome_exe = Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe");
        if chrome_exe.exists() {
            let already = std::process::Command::new("tasklist")
                .args(["/FI", "IMAGENAME eq chrome.exe", "/NH"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("chrome.exe"))
                .unwrap_or(false);
            if !already {
                let _ = std::process::Command::new(chrome_exe).spawn();
            }
        }
    }
}

fn launch_game_mode(repo_root: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let caidat_root = Path::new(r"c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG");

        // 1. Cleanly stop background work daemons to free CPU/RAM (never touch Antigravity.exe)
        stop_pid_file(&caidat_root.join(r"logs\autoedu_worker.pid"));
        stop_pid_file(&repo_root.join("daemon.pid"));

        // 2. Activate PC & Game Boost completely silently (zero terminal window)
        let task_ok = std::process::Command::new("schtasks.exe")
            .args(["/Run", "/TN", "Antigravity_Game_Boost"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if !task_ok {
            let opt_ps1 = boot_dir_path().join("pc_optimizer").join("pc_optimizer.ps1");
            if opt_ps1.exists() {
                let _ = std::process::Command::new("powershell.exe")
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
            }
        }

        // 3. Launch Riot Client / Valorant
        let riot_exe = Path::new(r"C:\Riot Games\Riot Client\RiotClientServices.exe");
        if riot_exe.exists() {
            let _ = std::process::Command::new(riot_exe)
                .args(["--launch-product=valorant", "--launch-patchline=live"])
                .spawn();
        }
    }
}

fn main() {
    let repo_root = find_repo_root();
    let user_media_dir = repo_root.join("themes").join("user_media");
    let assets_dir = repo_root.join("themes").join("assets");
    let thumb_dir = repo_root.join("themes").join(".thumb_cache");
    let _ = fs::create_dir_all(&user_media_dir);
    let _ = fs::create_dir_all(&assets_dir);
    let _ = fs::create_dir_all(&thumb_dir);

    let downloads_video_dir = std::env::var("AGY_DOWNLOADS_VIDEO_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| r"C:\Users\vuong".into());
            PathBuf::from(home).join("Downloads").join("Video")
        });

    let state = Arc::new(AppState {
        config_file: repo_root.join("theme_config.json"),
        pid_file: repo_root.join("daemon.pid"),
        payload_file: repo_root.join("dist").join("theme_payload.js"),
        user_media_dir,
        assets_dir,
        downloads_video_dir,
        thumb_dir,
    });

    let is_welcome = std::env::args().any(|a| a == "--welcome");
    if is_welcome {
        let eph_port = start_ephemeral_server(Arc::clone(&state));

        let assets_voice = state.assets_dir.join("voice");
        let user_media_voice = state.user_media_dir.clone();
        std::thread::spawn(move || {
            let mut voices: Vec<PathBuf> = Vec::new();
            for dir in [assets_voice, user_media_voice] {
                if let Ok(entries) = fs::read_dir(&dir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.is_file() {
                            let name = e.file_name().to_string_lossy().to_lowercase();
                            if name.ends_with(".mp3") && name.contains("tawa") {
                                voices.push(p);
                            }
                        }
                    }
                }
            }
            if !voices.is_empty() {
                let idx = (SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .subsec_nanos() as usize)
                    % voices.len();
                play_boot_voice_mp3(&voices[idx]);
            }
        });

        let event_loop = EventLoopBuilder::<()>::with_user_event().build();
        let proxy_ipc = event_loop.create_proxy();
        let repo_ipc = repo_root.clone();

        let mut builder = WindowBuilder::new()
            .with_title("Antigravity Welcome")
            .with_decorations(false)
            .with_always_on_top(true)
            .with_fullscreen(Some(Fullscreen::Borderless(None)));
        if let Some(icon) = load_window_icon() {
            builder = builder.with_window_icon(Some(icon));
        }
        let window = builder.build(&event_loop).expect("build welcome window");

        let welcome_url = format!("http://127.0.0.1:{}/welcome", eph_port);
        let _webview = WebViewBuilder::new()
            .with_url(&welcome_url)
            .with_ipc_handler(move |req| {
                match req.body().as_str() {
                    "close" => {
                        let _ = proxy_ipc.send_event(());
                    }
                    "mode:work" => {
                        launch_work_mode(&repo_ipc);
                        let _ = proxy_ipc.send_event(());
                    }
                    "mode:game" => {
                        launch_game_mode(&repo_ipc);
                        let _ = proxy_ipc.send_event(());
                    }
                    _ => {}
                }
            })
            .build(&window)
            .expect("build welcome webview2");

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::UserEvent(()) => *control_flow = ControlFlow::Exit,
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => *control_flow = ControlFlow::Exit,
                _ => {}
            }
        });
    }

    ensure_daemon_started(&repo_root);

    let headless = std::env::args().any(|a| a == "--headless");
    if headless {
        if is_port_open(8765) {
            return;
        }
        run_http_server(state);
        return;
    }

    if !is_port_open(8765) {
        let srv_state = Arc::clone(&state);
        std::thread::spawn(move || run_http_server(srv_state));
        for _ in 0..40 {
            if is_port_open(8765) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    let event_loop = EventLoop::new();
    let mut builder = WindowBuilder::new()
        .with_title("Antigravity Anime Theme Studio")
        .with_inner_size(tao::dpi::LogicalSize::new(1420.0, 900.0));
    if let Some(icon) = load_window_icon() {
        builder = builder.with_window_icon(Some(icon));
    }
    let window = builder.build(&event_loop).expect("build window");

    let _webview = WebViewBuilder::new()
        .with_url("http://127.0.0.1:8765")
        .build(&window)
        .expect("build webview2");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
