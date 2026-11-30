# Python 3.10+ / FastAPI / Uvicorn
# file: c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod\web_studio.py
"""Antigravity Anime Theme Web Studio - Localhost media manager & theme customizer."""

import hashlib
import json
import os
import re
import socket
import sys
import time
from pathlib import Path
from typing import Dict, Any, List

import uvicorn
from fastapi import FastAPI, UploadFile, File, HTTPException, Request, Response
from fastapi.responses import HTMLResponse, StreamingResponse
from fastapi.middleware.cors import CORSMiddleware

REPO_ROOT = Path(__file__).resolve().parent
THEMES_DIR = REPO_ROOT / "themes"
USER_MEDIA_DIR = THEMES_DIR / "user_media"
ASSETS_DIR = THEMES_DIR / "assets"
DOWNLOADS_VIDEO_DIR = Path(os.environ.get("AGY_DOWNLOADS_VIDEO_DIR", str(Path.home() / "Downloads" / "Video")))
CONFIG_FILE = REPO_ROOT / "theme_config.json"
PID_FILE = REPO_ROOT / "daemon.pid"
PAYLOAD_FILE = REPO_ROOT / "dist" / "theme_payload.js"

USER_MEDIA_DIR.mkdir(parents=True, exist_ok=True)
ASSETS_DIR.mkdir(parents=True, exist_ok=True)

DEFAULT_CONFIG: Dict[str, Any] = {
    "themeName": "Gemini-chan Live",
    "bubbleName": "Gemini-chan Live",
    "inputStyle": "sync",
    "dimming": 69,
    "wpEnabled": True,
    "wpMode": "video",
    "customWp": "",
    "customVideo": "assets/wallpapergeminichan.mp4",
    "taskVoiceEnabled": True,
    "taskVoiceVol": 85,
    "customGreetings": [
        "Chào chủ nhân, chủ nhân muốn hỏi gì nào",
    ],
    "userAvatar": "",
    "agentAvatar": "",
    "glassBlur": 3,
    "avatarSize": 32,
    "avatarRadius": 50,
    "bootIntro": True,
    "sketchReveal": True,
    "tawaGreeting": True,
    "cuteFontEnabled": True,
    "cuteFont": "Quicksand",
    "cuteFontSize": 14,
    "_studioSyncTs": 0,
}

app = FastAPI(title="Antigravity Anime Theme Studio")
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)


def load_config() -> Dict[str, Any]:
    if CONFIG_FILE.exists():
        try:
            with open(CONFIG_FILE, "r", encoding="utf-8") as f:
                saved = json.load(f)
                cfg = dict(DEFAULT_CONFIG)
                cfg.update(saved)
                return cfg
        except Exception:
            pass
    return dict(DEFAULT_CONFIG)


def save_config(cfg: Dict[str, Any]) -> None:
    cfg["_studioSyncTs"] = int(time.time() * 1000)
    with open(CONFIG_FILE, "w", encoding="utf-8") as f:
        json.dump(cfg, f, indent=2, ensure_ascii=False)
    if PAYLOAD_FILE.exists():
        try:
            os.utime(str(PAYLOAD_FILE), None)
        except Exception:
            pass


def is_port_open(port: int, host: str = "127.0.0.1") -> bool:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.settimeout(0.1)
        return s.connect_ex((host, port)) == 0


def get_daemon_status() -> Dict[str, Any]:
    daemon_pid = None
    daemon_alive = False
    if PID_FILE.exists():
        try:
            with open(PID_FILE, "r", encoding="utf-8") as f:
                daemon_pid = int(f.read().strip())
            if sys.platform == "win32":
                import ctypes
                kernel32 = ctypes.windll.kernel32
                SYNCHRONIZE = 0x00100000
                process = kernel32.OpenProcess(SYNCHRONIZE, False, daemon_pid)
                if process:
                    kernel32.CloseHandle(process)
                    daemon_alive = True
            else:
                os.kill(daemon_pid, 0)
                daemon_alive = True
        except Exception:
            daemon_alive = False

    cdp_9222 = is_port_open(9222)
    appdata = os.environ.get("APPDATA", "")
    port_files = [
        Path(appdata) / "antigravity" / "DevToolsActivePort",
        Path(appdata) / "Antigravity" / "DevToolsActivePort",
    ]
    devtools_port = None
    for pf in port_files:
        if pf.exists():
            try:
                first_line = pf.read_text(encoding="utf-8").splitlines()[0].strip()
                devtools_port = int(first_line)
                break
            except Exception:
                pass

    return {
        "daemon_running": daemon_alive,
        "daemon_pid": daemon_pid,
        "cdp_port_9222_open": cdp_9222,
        "devtools_active_port": devtools_port,
        "antigravity_attached": cdp_9222 or (devtools_port is not None and is_port_open(devtools_port)),
    }


def stream_file_range(file_path: Path, request: Request) -> Response:
    if not file_path.exists() or not file_path.is_file():
        raise HTTPException(status_code=404, detail="File not found")

    file_size = file_path.stat().st_size
    content_type = "application/octet-stream"
    ext = file_path.suffix.lower()
    if ext in [".mp4", ".m4v"]:
        content_type = "video/mp4"
    elif ext in [".webm"]:
        content_type = "video/webm"
    elif ext in [".webp"]:
        content_type = "image/webp"
    elif ext in [".png"]:
        content_type = "image/png"
    elif ext in [".jpg", ".jpeg"]:
        content_type = "image/jpeg"
    elif ext in [".gif"]:
        content_type = "image/gif"
    elif ext in [".mp3"]:
        content_type = "audio/mpeg"
    elif ext in [".wav"]:
        content_type = "audio/wav"
    elif ext in [".ogg"]:
        content_type = "audio/ogg"

    range_header = request.headers.get("Range")
    if not range_header:
        def full_iter():
            with open(file_path, "rb") as f:
                while chunk := f.read(1024 * 64):
                    yield chunk
        return StreamingResponse(
            full_iter(),
            media_type=content_type,
            headers={"Accept-Ranges": "bytes", "Content-Length": str(file_size)},
        )

    range_match = re.match(r"^bytes=(\d+)-(\d*)$", range_header.strip())
    if not range_match:
        raise HTTPException(status_code=416, detail="Requested range not satisfiable")

    start = int(range_match.group(1))
    end_str = range_match.group(2)
    end = int(end_str) if end_str else file_size - 1
    if start >= file_size or end >= file_size or start > end:
        return Response(status_code=416, headers={"Content-Range": f"bytes */{file_size}"})

    chunk_length = end - start + 1

    def range_iter():
        with open(file_path, "rb") as f:
            f.seek(start)
            remaining = chunk_length
            while remaining > 0:
                chunk = f.read(min(1024 * 64, remaining))
                if not chunk:
                    break
                remaining -= len(chunk)
                yield chunk

    return StreamingResponse(
        range_iter(),
        status_code=206,
        media_type=content_type,
        headers={
            "Content-Range": f"bytes {start}-{end}/{file_size}",
            "Accept-Ranges": "bytes",
            "Content-Length": str(chunk_length),
        },
    )


@app.get("/api/status")
async def api_status():
    return get_daemon_status()


@app.get("/api/config")
async def api_get_config():
    return load_config()


@app.post("/api/config")
async def api_save_config(cfg: Dict[str, Any]):
    current = load_config()
    current.update(cfg)
    save_config(current)
    return {"status": "ok", "config": current}


def _scan_dir(directory: Path, bucket: str, is_preset: bool, source_label: str) -> List[Dict[str, Any]]:
    items: List[Dict[str, Any]] = []
    if not directory.exists():
        return items
    skip_names = {"agy-icon-color.png", "starfield-boot-bg.jpg", "anime_studio_icon.ico", "anime_studio_icon.png"}
    for f in sorted(directory.glob("*"), key=lambda p: p.stat().st_mtime, reverse=True):
        if not f.is_file() or f.name in skip_names:
            continue
        ext = f.suffix.lower()
        kind = "other"
        if ext in [".mp4", ".webm", ".mov", ".m4v"]:
            kind = "video"
        elif ext in [".png", ".jpg", ".jpeg", ".webp", ".gif"]:
            kind = "image"
        elif ext in [".mp3", ".wav", ".ogg", ".m4a"]:
            kind = "audio"
        items.append({
            "name": f.name,
            "kind": kind,
            "bucket": bucket,
            "source_label": source_label,
            "url": f"{bucket}/{f.name}",
            "size_mb": round(f.stat().st_size / (1024 * 1024), 2),
            "mtime": int(f.stat().st_mtime * 1000),
            "is_preset": is_preset,
        })
    return items


@app.get("/api/media")
async def api_list_media():
    items = (
        _scan_dir(DOWNLOADS_VIDEO_DIR, "downloads_video", True, "Downloads\\Video")
        + _scan_dir(USER_MEDIA_DIR, "user_media", False, "Đã tải lên")
        + _scan_dir(ASSETS_DIR, "assets", True, "Bản gốc")
    )
    return {"media": items}


@app.post("/api/upload")
async def api_upload_media(file: UploadFile = File(...)):
    filename = file.filename or "upload.bin"
    content = await file.read()
    if not content:
        raise HTTPException(status_code=400, detail="Empty upload")

    md5_hash = hashlib.md5(content).hexdigest()[:8]
    clean_name = re.sub(r"[^\w\.-]", "_", filename)
    target_name = f"{md5_hash}_{clean_name}"
    target_path = USER_MEDIA_DIR / target_name

    with open(target_path, "wb") as f:
        f.write(content)

    ext = target_path.suffix.lower()
    kind = "other"
    if ext in [".mp4", ".webm", ".mov", ".m4v"]:
        kind = "video"
    elif ext in [".png", ".jpg", ".jpeg", ".webp", ".gif"]:
        kind = "image"
    elif ext in [".mp3", ".wav", ".ogg", ".m4a"]:
        kind = "audio"

    return {
        "status": "ok",
        "media": {
            "name": target_name,
            "kind": kind,
            "url": f"user_media/{target_name}",
            "size_mb": round(len(content) / (1024 * 1024), 2),
            "mtime": int(time.time() * 1000),
            "is_preset": False,
        },
    }


@app.delete("/api/media/{filename}")
async def api_delete_media(filename: str):
    clean_name = os.path.basename(filename)
    target = USER_MEDIA_DIR / clean_name
    if not target.exists():
        raise HTTPException(status_code=404, detail="File not found")
    target.unlink()
    return {"status": "ok", "deleted": clean_name}


@app.get("/media/{bucket}/{filename}")
async def serve_media(bucket: str, filename: str, request: Request):
    clean_name = os.path.basename(filename)
    if bucket == "user_media":
        fpath = USER_MEDIA_DIR / clean_name
    elif bucket == "assets":
        fpath = ASSETS_DIR / clean_name
    elif bucket == "downloads_video":
        fpath = DOWNLOADS_VIDEO_DIR / clean_name
    else:
        raise HTTPException(status_code=400, detail="Invalid bucket")
    return stream_file_range(fpath, request)


HTML_TEMPLATE = r"""<!DOCTYPE html>
<html lang="vi">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Antigravity Anime Theme Studio</title>
  <link rel="icon" type="image/png" href="/media/assets/anime_studio_icon.png">
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link href="https://fonts.googleapis.com/css2?family=Baloo+2:wght@500;600;700&family=Comfortaa:wght@500;600;700&family=Fredoka:wght@500;600&family=M+PLUS+Rounded+1c:wght@500;700&family=Mali:wght@500;600;700&family=Nunito:wght@500;600;700&family=Quicksand:wght@500;600;700&display=swap" rel="stylesheet">
  <style>
    :root {
      --bg: #090a10;
      --card-bg: rgba(18, 20, 32, 0.72);
      --card-border: rgba(168, 85, 247, 0.28);
      --primary: #c084fc;
      --primary-glow: rgba(192, 132, 252, 0.35);
      --secondary: #38bdf8;
      --text: #f3f4f6;
      --text-muted: #9ca3af;
      --font-main: 'Quicksand', 'Nunito', system-ui, sans-serif;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background: radial-gradient(circle at 15% 15%, #1e1338 0%, #090a10 65%, #050608 100%);
      color: var(--text);
      font-family: var(--font-main);
      min-height: 100vh;
      display: flex;
      flex-direction: column;
      overflow-x: hidden;
    }
    header {
      background: rgba(13, 15, 24, 0.85);
      backdrop-filter: blur(14px);
      border-bottom: 1px solid var(--card-border);
      padding: 14px 28px;
      display: flex;
      justify-content: space-between;
      align-items: center;
      position: sticky;
      top: 0;
      z-index: 50;
    }
    .logo-box { display: flex; align-items: center; gap: 12px; }
    .logo-badge {
      background: linear-gradient(135deg, #a855f7, #38bdf8);
      color: #fff;
      font-weight: 700;
      padding: 4px 10px;
      border-radius: 9px;
      font-size: 13px;
      box-shadow: 0 0 16px var(--primary-glow);
    }
    .status-pill {
      display: inline-flex;
      align-items: center;
      gap: 8px;
      padding: 6px 14px;
      background: rgba(255, 255, 255, 0.06);
      border: 1px solid rgba(255, 255, 255, 0.12);
      border-radius: 9999px;
      font-size: 12.5px;
    }
    .dot { width: 9px; height: 9px; border-radius: 50%; background: #ef4444; box-shadow: 0 0 8px #ef4444; }
    .dot.online { background: #10b981; box-shadow: 0 0 10px #10b981; }
    .btn-apply {
      background: linear-gradient(135deg, #c084fc, #38bdf8);
      color: #0b0f19;
      font-weight: 700;
      font-size: 13.5px;
      border: none;
      border-radius: 10px;
      padding: 9px 20px;
      cursor: pointer;
      box-shadow: 0 4px 16px var(--primary-glow);
      transition: all 0.2s ease;
      display: flex;
      align-items: center;
      gap: 8px;
    }
    .btn-apply:hover { transform: translateY(-1px); box-shadow: 0 6px 22px rgba(192, 132, 252, 0.55); }
    main {
      flex: 1;
      max-width: 1400px;
      width: 100%;
      margin: 0 auto;
      padding: 24px;
      display: grid;
      grid-template-columns: 360px 1fr;
      gap: 24px;
    }
    @media (max-width: 1024px) { main { grid-template-columns: 1fr; } }
    .panel {
      background: var(--card-bg);
      border: 1px solid var(--card-border);
      border-radius: 18px;
      backdrop-filter: blur(18px);
      padding: 20px;
      box-shadow: 0 12px 36px rgba(0, 0, 0, 0.45);
      display: flex;
      flex-direction: column;
      gap: 18px;
    }
    .panel-title {
      font-size: 16px;
      font-weight: 700;
      color: #fff;
      display: flex;
      align-items: center;
      gap: 8px;
      border-bottom: 1px solid rgba(255, 255, 255, 0.08);
      padding-bottom: 12px;
    }
    .ctrl-group { display: flex; flex-direction: column; gap: 8px; }
    label { font-size: 13px; color: var(--text-muted); font-weight: 600; display: flex; justify-content: space-between; align-items: center; }
    select, input[type="text"] {
      background: rgba(0, 0, 0, 0.45);
      border: 1px solid rgba(255, 255, 255, 0.14);
      color: #fff;
      padding: 9px 12px;
      border-radius: 9px;
      font-family: inherit;
      font-size: 13.5px;
      outline: none;
    }
    select:focus, input[type="text"]:focus { border-color: var(--primary); }
    .range-slider { display: flex; align-items: center; gap: 12px; }
    input[type="range"] { flex: 1; accent-color: var(--primary); height: 6px; border-radius: 3px; cursor: pointer; }
    .switch-row { display: flex; justify-content: space-between; align-items: center; padding: 6px 0; }
    .switch { position: relative; display: inline-block; width: 44px; height: 24px; }
    .switch input { opacity: 0; width: 0; height: 0; }
    .slider { position: absolute; cursor: pointer; inset: 0; background-color: rgba(255, 255, 255, 0.18); border-radius: 24px; transition: .25s; }
    .slider:before { position: absolute; content: ""; height: 18px; width: 18px; left: 3px; bottom: 3px; background-color: white; border-radius: 50%; transition: .25s; }
    input:checked + .slider { background-color: var(--primary); }
    input:checked + .slider:before { transform: translateX(20px); }
    .dropzone {
      border: 2px dashed rgba(192, 132, 252, 0.45);
      border-radius: 16px;
      background: rgba(192, 132, 252, 0.04);
      padding: 30px 20px;
      text-align: center;
      cursor: pointer;
      transition: all 0.2s ease;
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 8px;
    }
    .dropzone:hover, .dropzone.dragover { background: rgba(192, 132, 252, 0.12); border-color: var(--primary); transform: scale(1.01); }
    .dropzone svg { width: 38px; height: 38px; color: var(--primary); }
    .tabs { display: flex; gap: 8px; border-bottom: 1px solid rgba(255, 255, 255, 0.08); padding-bottom: 10px; }
    .tab-btn { padding: 6px 14px; border-radius: 8px; border: 1px solid transparent; background: transparent; color: var(--text-muted); cursor: pointer; font-size: 13px; font-weight: 600; }
    .tab-btn.active { background: rgba(192, 132, 252, 0.18); border-color: var(--card-border); color: #fff; }
    .media-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(235px, 1fr)); grid-auto-rows: max-content; align-content: start; gap: 16px; max-height: 760px; overflow-y: auto; padding: 4px 6px 8px 2px; }
    .media-card { background: rgba(13, 16, 26, 0.85); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 12px; overflow: hidden; display: flex; flex-direction: column; flex-shrink: 0; min-height: 225px; transition: all 0.2s ease; }
    .media-card:hover { border-color: var(--primary); transform: translateY(-2px); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6); }
    .media-card.active-selected { border: 2px solid var(--primary); box-shadow: 0 0 16px var(--primary-glow); }
    .media-thumb { width: 100%; aspect-ratio: 16 / 9; height: 145px; object-fit: cover; display: block; background: #000; }
    .media-meta { padding: 10px 12px; display: flex; flex-direction: column; gap: 6px; }
    .media-title { font-size: 12.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: #fff; }
    .media-sub { font-size: 11px; color: var(--text-muted); display: flex; justify-content: space-between; }
    .media-actions { display: flex; gap: 6px; margin-top: 4px; }
    .media-btn { flex: 1; padding: 5px; font-size: 11.5px; font-weight: 600; border-radius: 6px; border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.08); color: #fff; cursor: pointer; text-align: center; }
    .media-btn:hover { background: var(--primary); color: #0b0f19; border-color: var(--primary); }
    .media-btn.danger:hover { background: #ef4444; color: #fff; border-color: #ef4444; }
    .preview-box { border-radius: 14px; overflow: hidden; border: 1px solid var(--card-border); position: relative; height: 230px; background: #000; }
    .preview-video { width: 100%; height: 100%; object-fit: cover; }
    .preview-overlay { position: absolute; inset: 0; display: flex; flex-direction: column; justify-content: flex-end; padding: 16px; background: linear-gradient(to top, rgba(0,0,0,0.85) 0%, transparent 60%); pointer-events: none; }
    .font-sample-card { background: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 10px; padding: 12px; margin-top: 8px; }
    #toast { position: fixed; bottom: 24px; right: 24px; background: rgba(19, 23, 38, 0.95); border: 1px solid var(--primary); color: #fff; padding: 12px 20px; border-radius: 10px; box-shadow: 0 8px 30px rgba(0, 0, 0, 0.6); font-size: 13.5px; opacity: 0; transform: translateY(12px); transition: all 0.25s ease; pointer-events: none; z-index: 100; }
    #toast.show { opacity: 1; transform: translateY(0); }
  </style>
</head>
<body>
  <header>
    <div class="logo-box">
      <span class="logo-badge">ANIME MOD</span>
      <h2 style="font-size: 17px; font-weight: 700;">Antigravity Theme Studio</h2>
    </div>
    <div style="display: flex; align-items: center; gap: 16px;">
      <div id="statusPill" class="status-pill">
        <span id="statusDot" class="dot"></span>
        <span id="statusText">Checking Daemon...</span>
      </div>
      <button class="btn-apply" onclick="applySettings()">Áp dụng vào Antigravity</button>
    </div>
  </header>

  <main>
    <div class="panel">
      <div class="panel-title">Tùy chỉnh Giao diện &amp; Font</div>
      <div class="ctrl-group">
        <label>Màu Chat &amp; Theme theo Nhân vật</label>
        <select id="selTheme">
          <option value="Gemini-chan Live">Gemini-chan Live (Tím Neon Cosmic)</option>
          <option value="Furina Live">Furina Live (Xanh Thủy Thần Hydro)</option>
          <option value="Sakura Marin Pink">Sakura Marin Pink (Hồng San Hô / Marin / Arona)</option>
          <option value="Rei Ice Cyan">Rei Ice Cyan (Xanh Băng / Ayanami Rei)</option>
          <option value="Crimson Blossom">Crimson Blossom (Đỏ Anh Đào / Blossom &amp; Blade)</option>
          <option value="Twilight Violet">Twilight Violet (Tím Mộng Mơ / Aria)</option>
          <option value="WLOP Cosmic">WLOP Cosmic (Vàng Huyền Ảo / WLOP)</option>
          <option value="Midnight Obsidian">Midnight Obsidian (Đêm Tối Tối Giản)</option>
        </select>
      </div>
      <div class="ctrl-group">
        <label>Chế độ nền</label>
        <select id="selWpMode" onchange="currentConfig.wpMode = this.value; updateActivePreview(); renderMedia();">
          <option value="video">Video động 4K (Live Wallpaper)</option>
          <option value="image">Ảnh tĩnh / GIF</option>
        </select>
      </div>
      <div class="ctrl-group">
        <label>Cute Rounded Font (Tiếng Việt) <span id="fontBadge" style="color: var(--primary); font-size: 11px;">Quicksand</span></label>
        <select id="selFont" onchange="updateFontSample()">
          <option value="Quicksand">Quicksand (Bo tròn hiện đại, chuẩn tiếng Việt)</option>
          <option value="Nunito">Nunito (Mềm mại, dễ thương)</option>
          <option value="Mali">Mali (Chữ viết tay Anime Chibi)</option>
          <option value="Fredoka">Fredoka (Nét to tròn ngộ nghĩnh)</option>
          <option value="M PLUS Rounded 1c">M PLUS Rounded 1c (Anime Nhật Bản)</option>
          <option value="Comfortaa">Comfortaa (Geometric tròn trịa)</option>
          <option value="Baloo 2">Baloo 2 (Béo lùn phúng phính)</option>
          <option value="Default">Default (Mặc định Antigravity)</option>
        </select>
        <div class="font-sample-card" id="fontSample">
          <div style="font-weight: 700; font-size: 14px; margin-bottom: 2px;">Xin chào! Antigravity Anime Theme Mod</div>
          <div style="font-size: 12.5px; opacity: 0.85;">Hỗ trợ gõ tiếng Việt đầy đủ dấu: ắ, ế, ộ, ử, ỹ.</div>
        </div>
      </div>
      <div class="ctrl-group">
        <label>Cỡ chữ Font UI <span id="valFontSize" style="color: var(--secondary);">14px</span></label>
        <div class="range-slider"><input type="range" id="rngFontSize" min="12" max="19" value="14" oninput="document.getElementById('valFontSize').textContent = this.value + 'px'; updateFontSample();"></div>
      </div>
      <div class="ctrl-group">
        <label>Độ tối nền (Dimming) <span id="valDim" style="color: var(--secondary);">69%</span></label>
        <div class="range-slider"><input type="range" id="rngDim" min="15" max="92" value="69" oninput="document.getElementById('valDim').textContent = this.value + '%'; updatePreviewOverlay();"></div>
      </div>
      <div class="ctrl-group">
        <label>Độ mờ kính (Glass Blur) <span id="valBlur" style="color: var(--secondary);">3px</span></label>
        <div class="range-slider"><input type="range" id="rngBlur" min="0" max="16" value="3" oninput="document.getElementById('valBlur').textContent = this.value + 'px';"></div>
      </div>
      <div class="switch-row"><span>Bật hình / video nền động</span><label class="switch"><input type="checkbox" id="chkBackdrop" checked><span class="slider"></span></label></div>
      <div class="switch-row"><span>Hiệu ứng Khởi động Boot Intro</span><label class="switch"><input type="checkbox" id="chkBoot" checked><span class="slider"></span></label></div>
      <div class="switch-row"><span>Hiệu ứng vẽ nét Sketch Reveal</span><label class="switch"><input type="checkbox" id="chkSketch" checked><span class="slider"></span></label></div>
      <div class="switch-row"><span>Âm thanh Voice khi hoàn thành Task</span><label class="switch"><input type="checkbox" id="chkVoice" checked><span class="slider"></span></label></div>
      <div class="ctrl-group">
        <label>Lời chào màn hình chờ (mỗi dòng 1 câu)</label>
        <textarea id="txtGreetings" rows="2" style="background: rgba(0, 0, 0, 0.45); border: 1px solid rgba(255, 255, 255, 0.14); color: #fff; padding: 8px 10px; border-radius: 9px; font-family: inherit; font-size: 13px; resize: vertical; outline: none;">Chào chủ nhân, chủ nhân muốn hỏi gì nào</textarea>
      </div>
    </div>

    <div class="panel">
      <div class="panel-title">Live Wallpaper &amp; Media Hub (4K Video / Ảnh / GIF)</div>
      <div class="preview-box" id="previewBox">
        <video id="previewVid" class="preview-video" autoplay loop muted playsinline></video>
        <img id="previewImg" class="preview-video" style="display: none;" />
        <div class="preview-overlay" id="previewOverlay">
          <div id="previewTitle" style="font-size: 14px; font-weight: 700; color: #fff;">Chưa chọn phương tiện</div>
          <div id="previewSub" style="font-size: 11.5px; color: var(--text-muted);">Kích thước &amp; định dạng sẵn sàng</div>
        </div>
      </div>
      <div class="dropzone" id="dropzone" onclick="document.getElementById('fileInput').click()">
        <svg fill="none" stroke="currentColor" stroke-width="1.8" viewBox="0 0 24 24"><path d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"/></svg>
        <div style="font-size: 14px; font-weight: 700; color: #fff;">Kéo thả ảnh, GIF hoặc Video 4K Anime vào đây</div>
        <div style="font-size: 12px; color: var(--text-muted);">Hoặc click để chọn file (MP4, WebM, PNG, JPG, WebP, GIF, MP3)</div>
        <input type="file" id="fileInput" style="display: none;" onchange="handleFileUpload(this.files)" multiple accept="video/*,image/*,audio/*">
      </div>
      <div class="tabs">
        <button class="tab-btn active" onclick="setTab('all', this)">Tất cả</button>
        <button class="tab-btn" onclick="setTab('downloads_video', this)">Downloads/Video</button>
        <button class="tab-btn" onclick="setTab('video', this)">Live Video (MP4)</button>
        <button class="tab-btn" onclick="setTab('image', this)">Hình ảnh / GIF</button>
        <button class="tab-btn" onclick="setTab('audio', this)">Âm thanh Voice</button>
      </div>
      <div class="media-grid" id="mediaGrid"><div style="color: var(--text-muted); font-size: 13px; padding: 20px;">Đang tải danh sách media...</div></div>
    </div>
  </main>

  <div id="toast">Thông báo</div>

  <script>
    let currentConfig = {};
    let allMedia = [];
    let currentTab = 'all';

    function showToast(msg) {
      const t = document.getElementById('toast');
      t.textContent = msg;
      t.classList.add('show');
      setTimeout(() => t.classList.remove('show'), 2800);
    }

    async function loadStatus() {
      try {
        const res = await fetch('/api/status');
        const st = await res.json();
        const dot = document.getElementById('statusDot');
        const txt = document.getElementById('statusText');
        if (st.daemon_running) {
          dot.classList.add('online');
          txt.textContent = st.antigravity_attached ? 'Daemon Online & Đã gắn Antigravity' : 'Daemon Online (Đang chờ mở Antigravity)';
        } else {
          dot.classList.remove('online');
          txt.textContent = 'Daemon chưa chạy';
        }
      } catch (e) {
        document.getElementById('statusText').textContent = 'Lỗi kết nối API';
      }
    }

    async function loadConfig() {
      try {
        const res = await fetch('/api/config');
        currentConfig = await res.json();
        document.getElementById('selTheme').value = currentConfig.themeName || 'Gemini-chan Live';
        document.getElementById('selWpMode').value = currentConfig.wpMode || 'video';
        document.getElementById('selFont').value = currentConfig.cuteFont || 'Quicksand';
        document.getElementById('rngFontSize').value = currentConfig.cuteFontSize || 14;
        document.getElementById('valFontSize').textContent = (currentConfig.cuteFontSize || 14) + 'px';
        document.getElementById('rngDim').value = currentConfig.dimming || 69;
        document.getElementById('valDim').textContent = (currentConfig.dimming || 69) + '%';
        document.getElementById('rngBlur').value = currentConfig.glassBlur || 3;
        document.getElementById('valBlur').textContent = (currentConfig.glassBlur || 3) + 'px';
        document.getElementById('chkBackdrop').checked = currentConfig.wpEnabled !== false;
        document.getElementById('chkBoot').checked = currentConfig.bootIntro !== false;
        document.getElementById('chkSketch').checked = currentConfig.sketchReveal !== false;
        document.getElementById('chkVoice').checked = currentConfig.taskVoiceEnabled !== false;
        document.getElementById('txtGreetings').value = (currentConfig.customGreetings || ['Chào chủ nhân, chủ nhân muốn hỏi gì nào']).join('\n');
        updateFontSample();
        updateActivePreview();
      } catch (e) { showToast('Lỗi khi tải cấu hình'); }
    }

    function updateFontSample() {
      const font = document.getElementById('selFont').value;
      const size = document.getElementById('rngFontSize').value;
      const sample = document.getElementById('fontSample');
      document.getElementById('fontBadge').textContent = font;
      sample.style.fontFamily = font === 'Default' ? 'inherit' : `'${font}', system-ui, sans-serif`;
      sample.style.fontSize = size + 'px';
    }

    function updatePreviewOverlay() {
      const dim = document.getElementById('rngDim').value;
      document.getElementById('previewOverlay').style.background = `linear-gradient(to top, rgba(0,0,0,${dim / 100}) 0%, transparent 80%)`;
    }

    function updateActivePreview() {
      const vid = document.getElementById('previewVid');
      const img = document.getElementById('previewImg');
      const title = document.getElementById('previewTitle');
      const sub = document.getElementById('previewSub');
      if (currentConfig.wpMode === 'video' && currentConfig.customVideo) {
        vid.style.display = 'block'; img.style.display = 'none';
        vid.muted = true;
        vid.src = '/media/' + currentConfig.customVideo;
        vid.load();
        vid.play().catch(() => {});
        title.textContent = 'Live Wallpaper: ' + currentConfig.customVideo.split('/').pop();
        sub.textContent = 'Chế độ: Video Động 4K';
      } else if (currentConfig.customWp) {
        vid.style.display = 'none'; img.style.display = 'block';
        img.src = '/media/' + currentConfig.customWp;
        title.textContent = 'Static Wallpaper: ' + currentConfig.customWp.split('/').pop();
        sub.textContent = 'Chế độ: Ảnh tĩnh / GIF';
      }
      updatePreviewOverlay();
    }

    async function loadMedia() {
      try {
        const res = await fetch('/api/media');
        allMedia = (await res.json()).media || [];
        renderMedia();
      } catch (e) {
        document.getElementById('mediaGrid').innerHTML = '<div style="color: #ef4444; padding: 20px;">Không thể tải danh sách media.</div>';
      }
    }

    function setTab(tab, btn) {
      currentTab = tab;
      document.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
      renderMedia();
    }

    function renderMedia() {
      const grid = document.getElementById('mediaGrid');
      const filtered = allMedia.filter(m => currentTab === 'all' || (currentTab === 'downloads_video' ? m.bucket === 'downloads_video' : m.kind === currentTab));
      if (!filtered.length) {
        grid.innerHTML = '<div style="color: var(--text-muted); padding: 30px; text-align: center; grid-column: 1/-1;">Chưa có file nào.</div>';
        return;
      }
      grid.innerHTML = filtered.map(item => {
        const isLive = currentConfig.customVideo === item.url || currentConfig.customWp === item.url;
        const mediaSrc = '/media/' + item.url;
        let thumbHtml = item.kind === 'video'
          ? `<div style="position:relative;"><video class="media-thumb" muted loop playsinline preload="metadata" src="${mediaSrc}#t=0.5" onmouseenter="this.play().catch(()=>{})" onmouseleave="this.pause()"></video><span style="position:absolute;top:8px;left:8px;background:rgba(168,85,247,0.88);color:#fff;font-size:10px;font-weight:700;padding:2px 7px;border-radius:6px;pointer-events:none;">▶ LIVE</span></div>`
          : (item.kind === 'image' ? `<img class="media-thumb" src="${mediaSrc}" alt="${item.name}" loading="lazy"/>` : `<div class="media-thumb" style="display:flex;align-items:center;justify-content:center;color:var(--primary);font-size:32px;">Audio</div>`);
        return `
          <div class="media-card ${isLive ? 'active-selected' : ''}" style="cursor: pointer;" onclick="selectMedia('${item.url}', '${item.kind}')">
            ${thumbHtml}
            <div class="media-meta">
              <div class="media-title" title="${item.name}">${item.name}</div>
              <div class="media-sub"><span>${item.kind.toUpperCase()} • ${item.size_mb} MB</span><span>${item.source_label || (item.is_preset ? 'Bản gốc' : 'Đã tải lên')}</span></div>
              <div class="media-actions">
                <button class="media-btn" onclick="event.stopPropagation(); selectMedia('${item.url}', '${item.kind}')">${isLive ? '✓ Đang dùng' : 'Đặt làm Nền'}</button>
                ${!item.is_preset ? `<button class="media-btn danger" style="flex:0 0 38px;" onclick="event.stopPropagation(); deleteMedia('${item.name}')">Xóa</button>` : ''}
              </div>
            </div>
          </div>`;
      }).join('');
    }

    function matchThemeForMedia(url) {
      const s = (url || '').toLowerCase();
      if (s.includes('marin') || s.includes('arona') || s.includes('pastel') || s.includes('rose')) return 'Sakura Marin Pink';
      if (s.includes('ayanami') || s.includes('rei')) return 'Rei Ice Cyan';
      if (s.includes('furina') || s.includes('ocean') || s.includes('deepseek')) return 'Furina Live';
      if (s.includes('blossom') || s.includes('blade')) return 'Crimson Blossom';
      if (s.includes('dysphoria') || s.includes('aria') || s.includes('tayama')) return 'Twilight Violet';
      if (s.includes('wlop')) return 'WLOP Cosmic';
      if (s.includes('gemini')) return 'Gemini-chan Live';
      return null;
    }

    async function selectMedia(url, kind) {
      if (kind === 'video') { currentConfig.customVideo = url; currentConfig.wpMode = 'video'; }
      else if (kind === 'image') { currentConfig.customWp = url; currentConfig.wpMode = 'image'; }
      document.getElementById('selWpMode').value = currentConfig.wpMode || 'video';
      const matched = matchThemeForMedia(url);
      if (matched) {
        document.getElementById('selTheme').value = matched;
        currentConfig.themeName = matched;
        currentConfig.bubbleName = matched;
      }
      updateActivePreview(); renderMedia();
      await applySettings(matched ? ('✓ Đã đổi nền + màu chat: ' + matched) : ('✓ Đã đổi nền: ' + url.split('/').pop()));
    }

    async function deleteMedia(name) {
      if (!confirm('Xóa ' + name + '?')) return;
      const res = await fetch('/api/media/' + encodeURIComponent(name), { method: 'DELETE' });
      if (res.ok) { showToast('Đã xóa ' + name); loadMedia(); }
    }

    async function applySettings(customToast) {
      const chosenTheme = document.getElementById('selTheme').value;
      const payload = {
        themeName: chosenTheme,
        bubbleName: chosenTheme,
        inputStyle: 'sync',
        cuteFont: document.getElementById('selFont').value,
        cuteFontSize: parseInt(document.getElementById('rngFontSize').value, 10),
        dimming: parseInt(document.getElementById('rngDim').value, 10),
        glassBlur: parseInt(document.getElementById('rngBlur').value, 10),
        wpEnabled: document.getElementById('chkBackdrop').checked,
        bootIntro: document.getElementById('chkBoot').checked,
        sketchReveal: document.getElementById('chkSketch').checked,
        taskVoiceEnabled: document.getElementById('chkVoice').checked,
        wpMode: document.getElementById('selWpMode').value || currentConfig.wpMode || 'video',
        customVideo: currentConfig.customVideo || '',
        customWp: currentConfig.customWp || '',
        customGreetings: document.getElementById('txtGreetings').value.split(/\r?\n/).map(s => s.trim()).filter(Boolean),
      };
      const res = await fetch('/api/config', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
      if (res.ok) { showToast(customToast || '✓ Đã cập nhật vào Antigravity!'); currentConfig = Object.assign(currentConfig, payload); renderMedia(); }
    }

    async function handleFileUpload(files) {
      if (!files || !files.length) return;
      for (const file of files) {
        const form = new FormData(); form.append('file', file);
        showToast('Đang tải lên ' + file.name + '...');
        const res = await fetch('/api/upload', { method: 'POST', body: form });
        if (res.ok) { const data = await res.json(); showToast('✓ Xong ' + file.name); selectMedia(data.media.url, data.media.kind); }
      }
      await loadMedia();
    }

    const dz = document.getElementById('dropzone');
    ['dragenter', 'dragover'].forEach(n => dz.addEventListener(n, e => { e.preventDefault(); dz.classList.add('dragover'); }));
    ['dragleave', 'drop'].forEach(n => dz.addEventListener(n, e => { e.preventDefault(); dz.classList.remove('dragover'); }));
    dz.addEventListener('drop', e => { if (e.dataTransfer && e.dataTransfer.files) handleFileUpload(e.dataTransfer.files); });

    document.addEventListener('DOMContentLoaded', () => { loadStatus(); loadConfig(); loadMedia(); setInterval(loadStatus, 4000); });
  </script>
</body>
</html>
"""


@app.get("/favicon.ico")
async def serve_favicon(request: Request):
    return stream_file_range(ASSETS_DIR / "anime_studio_icon.ico", request)


@app.get("/", response_class=HTMLResponse)
async def serve_index():
    return HTMLResponse(content=HTML_TEMPLATE, status_code=200)


if __name__ == "__main__":
    if is_port_open(8765):
        sys.exit(0)
    if sys.stdout is None or sys.stderr is None:
        log_f = open(REPO_ROOT / "studio.log", "a", encoding="utf-8")
        if sys.stdout is None:
            sys.stdout = log_f
        if sys.stderr is None:
            sys.stderr = log_f
    print("Starting Antigravity Anime Theme Web Studio on http://127.0.0.1:8765 ...")
    uvicorn.run(app, host="127.0.0.1", port=8765, log_level="info", use_colors=False)
