#!/usr/bin/env python3
r"""
Surgical PUBG GameUserSettings.ini & Engine.ini optimizer.
Auto-creates .pre_autofix_backup files before patching.
"""

import json
import os
import shutil
import stat
import sys

CFG_DIR = os.path.join(
    os.environ.get("LOCALAPPDATA", ""),
    "TslGame",
    "Saved",
    "Config",
    "WindowsNoEditor",
)
GUS_PATH = os.path.join(CFG_DIR, "GameUserSettings.ini")
ENG_PATH = os.path.join(CFG_DIR, "Engine.ini")

SCALABILITY_UPDATES = {
    "sg.ShadowQuality": "0",
    "sg.PostProcessQuality": "0",
    "sg.EffectsQuality": "0",
    "sg.TextureQuality": "2",
    "sg.ResolutionQuality": "100.000000",
    "sg.FoliageQuality": "0",
    "sg.AntiAliasingQuality": "2",
    "sg.ViewDistanceQuality": "1",
}

TSL_SETTINGS_UPDATES = {
    "ScreenScale": "100.000000",
    "FullscreenMode": "0",
    "LastConfirmedFullscreenMode": "0",
    "PreferredFullscreenMode": "0",
    "bUseClientReplay": "False",
    "bUseKillCam": "False",
    "bUseInGameSmoothedFrameRate": "False",
    "InGameFrameRateLimitType": "Unlimited",
    "LobbyFrameRateLimitType": "Fixed_60",
    "bSharpen": "True",
    "GraphicsAPI": "DX11E",
}


def detect_encoding_and_read(path: str):
    raw = open(path, "rb").read()
    if raw.startswith(b"\xff\xfe"):
        return raw.decode("utf-16-le").lstrip("\ufeff"), "utf-16-le", True
    if raw.startswith(b"\xfe\xff"):
        return raw.decode("utf-16-be").lstrip("\ufeff"), "utf-16-be", True
    if raw.startswith(b"\xef\xbb\xbf"):
        return raw[3:].decode("utf-8"), "utf-8-sig", False
    try:
        return raw.decode("utf-8"), "utf-8", False
    except UnicodeDecodeError:
        return raw.decode("cp1252", errors="replace"), "cp1252", False


def write_preserving_encoding(path: str, text: str, encoding: str, add_utf16_bom: bool):
    os.chmod(path, stat.S_IWRITE | stat.S_IREAD)
    if add_utf16_bom:
        with open(path, "wb") as f:
            f.write(b"\xff\xfe" + text.encode("utf-16-le"))
    else:
        with open(path, "w", encoding=encoding, newline="") as f:
            f.write(text)


def ensure_backup(path: str):
    bak = path + ".pre_autofix_backup"
    if not os.path.exists(bak) and os.path.exists(path):
        shutil.copy2(path, bak)
    return bak


def patch_section_keys(lines: list[str], section_header: str, updates: dict[str, str], changed: dict):
    out = []
    in_section = False
    section_found = False
    seen_keys = set()

    def flush_missing():
        for k, v in updates.items():
            if k not in seen_keys:
                out.append(f"{k}={v}\r\n")
                changed[f"{section_header}.{k}"] = f"<added> -> {v}"

    for line in lines:
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            if in_section:
                flush_missing()
                in_section = False
            if stripped == section_header:
                in_section = True
                section_found = True
            out.append(line)
            continue
        if in_section and "=" in stripped and not stripped.startswith(";"):
            key, val = stripped.split("=", 1)
            key = key.strip()
            if key in updates:
                new_val = updates[key]
                seen_keys.add(key)
                if val.strip() != new_val:
                    changed[f"{section_header}.{key}"] = f"{val.strip()} -> {new_val}"
                eol = "\r\n" if line.endswith("\r\n") else ("\n" if line.endswith("\n") else "")
                out.append(f"{key}={new_val}{eol}")
                continue
        out.append(line)

    if in_section:
        flush_missing()
    elif not section_found:
        if out and not out[-1].endswith(("\n", "\r\n")):
            out[-1] += "\r\n"
        out.append(f"\r\n{section_header}\r\n")
        for k, v in updates.items():
            out.append(f"{k}={v}\r\n")
            changed[f"{section_header}.{k}"] = f"<created> -> {v}"
    return out


def main():
    if not os.path.isdir(CFG_DIR):
        print(json.dumps({"skipped": f"PUBG config not found: {CFG_DIR}"}))
        return
    res = {}
    if os.path.exists(GUS_PATH):
        bak = ensure_backup(GUS_PATH)
        text, enc, utf16 = detect_encoding_and_read(GUS_PATH)
        lines = text.splitlines(keepends=True)
        changed = {}
        lines = patch_section_keys(lines, "[TslHighlight]", {"Provider": "None"}, changed)
        lines = patch_section_keys(lines, "[ScalabilityGroups]", SCALABILITY_UPDATES, changed)
        lines = patch_section_keys(lines, "[/Script/TslGame.TslGameUserSettings]", TSL_SETTINGS_UPDATES, changed)
        new_lines = []
        for line in lines:
            if line.startswith("TslPersistantData=") and "bUseKillCam=True" in line:
                line = line.replace("bUseKillCam=True", "bUseKillCam=False")
                changed["TslPersistantData.bUseKillCam"] = "True -> False"
            new_lines.append(line)
        write_preserving_encoding(GUS_PATH, "".join(new_lines), enc, utf16)
        res["game_user_settings"] = {"backup": bak, "changes": len(changed)}
    if os.path.exists(ENG_PATH):
        bak = ensure_backup(ENG_PATH)
        text, enc, utf16 = detect_encoding_and_read(ENG_PATH)
        lines = [l for l in text.splitlines(keepends=True) if l.strip().lower() != "r.setres=1280x720f"]
        write_preserving_encoding(ENG_PATH, "".join(lines), enc, utf16)
        res["engine_ini"] = {"backup": bak}
    print(json.dumps(res, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
