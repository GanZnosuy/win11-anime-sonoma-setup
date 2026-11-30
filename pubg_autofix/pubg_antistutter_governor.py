#!/usr/bin/env python3
r"""
c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\pubg_autofix\pubg_antistutter_governor.py
Python 3.12 · Intel Core i5-14400F (6P+4E) & Standby-RAM Anti-Stutter Governor for PUBG.
- Locks Windows timer resolution to 0.5ms (timeBeginPeriod(1) + NtSetTimerResolution(5000)).
- Isolates background apps/browsers onto E-Cores [12..15], keeping all 6 P-Cores (0..11) clear for PUBG.
- Periodically trims non-game background working sets & purges Windows Standby List (if elevated)
  when free RAM drops below 6 GB (60s cooldown).
- STRICTLY NEVER opens/modifies any PUBG, BattlEye, Zakynthos, Vanguard, or Antigravity handles.
"""

import argparse
import ctypes
from ctypes import wintypes
import json
import os
import signal
import sys
import time
import psutil

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
PID_FILE = os.path.join(BASE_DIR, "pubg_governor.pid")
STATUS_FILE = os.path.join(BASE_DIR, "pubg_governor_status.json")

E_CORES = [12, 13, 14, 15]
MIN_AVAIL_BYTES = 6 * 1024 * 1024 * 1024
PURGE_COOLDOWN_SEC = 60.0

STREAM_PROCESSES = {
    "obs64.exe",
    "obs-ffmpeg-mux.exe",
    "tiktok live studio.exe",
    "tiktoklivestudio.exe",
}

BACKGROUND_HELPER_PROCESSES = {
    "discord.exe",
    "chrome.exe",
    "msedge.exe",
    "msedgewebview2.exe",
    "steamwebhelper.exe",
    "riotclientservices.exe",
    "riot client.exe",
    "riotclientux.exe",
    "nvidia app.exe",
    "nvcontainer.exe",
    "fluentflyout.exe",
    "epicwebhelper.exe",
}

# Strictly excluded from any handle open, trim, priority, or affinity changes
NEVER_TOUCH = {
    "tslgame.exe",
    "tslgame_be.exe",
    "tslgame_uc.exe",
    "tslgame_zk.exe",
    "beservice.exe",
    "zksvc.exe",
    "ucldr_battlegrounds_gl.exe",
    "execpubg.exe",
    "valorant.exe",
    "valorant-win64-shipping.exe",
    "vgc.exe",
    "vgtray.exe",
    "antigravity.exe",
    "language_server_windows_x64.exe",
    "language_server.exe",
}

RUNNING = True


def _stop_handler(signum, frame):
    global RUNNING
    RUNNING = False


def enable_high_res_timer():
    applied = {"timeBeginPeriod": False, "NtSetTimerResolution_0_5ms": None}
    try:
        winmm = ctypes.WinDLL("winmm")
        applied["timeBeginPeriod"] = winmm.timeBeginPeriod(1) == 0
    except Exception:
        pass
    try:
        ntdll = ctypes.WinDLL("ntdll")
        current = ctypes.c_ulong()
        status = ntdll.NtSetTimerResolution(5000, True, ctypes.byref(current))
        if status == 0:
            applied["NtSetTimerResolution_0_5ms"] = current.value / 10000.0
    except Exception:
        pass
    return applied


def disable_high_res_timer():
    try:
        ctypes.WinDLL("winmm").timeEndPeriod(1)
    except Exception:
        pass
    try:
        current = ctypes.c_ulong()
        ctypes.WinDLL("ntdll").NtSetTimerResolution(5000, False, ctypes.byref(current))
    except Exception:
        pass


class LUID(ctypes.Structure):
    _fields_ = [("LowPart", wintypes.DWORD), ("HighPart", wintypes.LONG)]


class LUID_AND_ATTRIBUTES(ctypes.Structure):
    _fields_ = [("Luid", LUID), ("Attributes", wintypes.DWORD)]


class TOKEN_PRIVILEGES(ctypes.Structure):
    _fields_ = [("PrivilegeCount", wintypes.DWORD), ("Privileges", LUID_AND_ATTRIBUTES * 1)]


def _enable_privilege(priv_name: str) -> bool:
    TOKEN_ADJUST_PRIVILEGES = 0x0020
    TOKEN_QUERY = 0x0008
    SE_PRIVILEGE_ENABLED = 0x00000002
    advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

    token = wintypes.HANDLE()
    if not advapi32.OpenProcessToken(
        kernel32.GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, ctypes.byref(token)
    ):
        return False
    try:
        luid = LUID()
        if not advapi32.LookupPrivilegeValueW(None, priv_name, ctypes.byref(luid)):
            return False
        tp = TOKEN_PRIVILEGES()
        tp.PrivilegeCount = 1
        tp.Privileges[0].Luid = luid
        tp.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED
        ok = advapi32.AdjustTokenPrivileges(token, False, ctypes.byref(tp), 0, None, None)
        err = ctypes.get_last_error()
        return bool(ok) and err == 0
    finally:
        kernel32.CloseHandle(token)


def purge_standby_ram():
    """Trim background helper working sets safely, plus kernel Standby purge if elevated."""
    trimmed_count = 0
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    PROCESS_SET_QUOTA = 0x0100
    PROCESS_QUERY_INFORMATION = 0x0400

    for proc in psutil.process_iter(["pid", "name"]):
        try:
            pname = (proc.info["name"] or "").lower()
            if not pname or pname in NEVER_TOUCH or pname not in BACKGROUND_HELPER_PROCESSES:
                continue
            h = kernel32.OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION, False, int(proc.info["pid"]))
            if h:
                try:
                    if psapi.EmptyWorkingSet(h):
                        trimmed_count += 1
                finally:
                    kernel32.CloseHandle(h)
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            pass

    standby_purged = False
    ntstatus = None
    try:
        _enable_privilege("SeIncreaseQuotaPrivilege")
        has_prof = _enable_privilege("SeProfileSingleProcessPrivilege")
        if has_prof:
            cmd = ctypes.c_int(4)  # MemoryPurgeStandbyList = 4
            status = ctypes.WinDLL("ntdll").NtSetSystemInformation(80, ctypes.byref(cmd), ctypes.sizeof(cmd))
            ntstatus = int(status)
            standby_purged = status == 0
    except Exception:
        pass

    avail_mb = round(psutil.virtual_memory().available / (1024 * 1024), 1)
    return {
        "trimmed_helpers": trimmed_count,
        "standby_purged": standby_purged,
        "ntstatus": ntstatus,
        "available_mb": avail_mb,
    }


def governor_pass():
    cpu_count = psutil.cpu_count(logical=True) or 16
    target_ecores = [c for c in E_CORES if c < cpu_count]
    if not target_ecores:
        return {"isolated_stream": [], "isolated_helpers": []}

    isolated_stream = []
    isolated_helpers = []

    for proc in psutil.process_iter(["pid", "name"]):
        try:
            pname = (proc.info["name"] or "").lower()
            if not pname or pname in NEVER_TOUCH:
                continue

            if pname in STREAM_PROCESSES:
                if proc.cpu_affinity() != target_ecores:
                    proc.cpu_affinity(target_ecores)
                if proc.nice() != psutil.ABOVE_NORMAL_PRIORITY_CLASS:
                    proc.nice(psutil.ABOVE_NORMAL_PRIORITY_CLASS)
                isolated_stream.append(f"{proc.info['name']} ({proc.info['pid']})")
            elif pname in BACKGROUND_HELPER_PROCESSES:
                if proc.cpu_affinity() != target_ecores:
                    proc.cpu_affinity(target_ecores)
                if proc.nice() != psutil.BELOW_NORMAL_PRIORITY_CLASS:
                    proc.nice(psutil.BELOW_NORMAL_PRIORITY_CLASS)
                isolated_helpers.append(f"{proc.info['name']} ({proc.info['pid']})")
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            pass

    return {
        "target_ecores": target_ecores,
        "isolated_stream": isolated_stream,
        "isolated_helpers": isolated_helpers,
    }


def kill_previous_governor():
    if os.path.exists(PID_FILE):
        try:
            old_pid = int(open(PID_FILE, "r", encoding="utf-8").read().strip())
            if old_pid != os.getpid() and psutil.pid_exists(old_pid):
                p = psutil.Process(old_pid)
                if "python" in p.name().lower():
                    p.terminate()
                    p.wait(timeout=2)
        except Exception:
            pass


def write_status(payload: dict):
    try:
        with open(STATUS_FILE, "w", encoding="utf-8") as sf:
            json.dump(payload, sf, indent=2, ensure_ascii=False)
    except Exception:
        pass


def main():
    parser = argparse.ArgumentParser(description="PUBG E-Core & Standby RAM Anti-Stutter Governor")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--once", action="store_true", help="Apply one pass and exit")
    group.add_argument("--purge-now", action="store_true", help="Purge standby/helper RAM + isolate E-Cores and exit")
    group.add_argument("--daemon", action="store_true", help="Run continuously in background")
    args = parser.parse_args()

    if args.once or args.purge_now:
        res = governor_pass()
        res["timer"] = enable_high_res_timer()
        if args.purge_now:
            res["ram_purge"] = purge_standby_ram()
        res["pid"] = os.getpid()
        res["timestamp"] = time.time()
        write_status(res)
        print(json.dumps(res, indent=2, ensure_ascii=False))
        return

    kill_previous_governor()
    signal.signal(signal.SIGINT, _stop_handler)
    signal.signal(signal.SIGTERM, _stop_handler)

    with open(PID_FILE, "w", encoding="utf-8") as f:
        f.write(str(os.getpid()))

    timer_info = enable_high_res_timer()
    last_purge_ts = 0.0
    last_ram_purge = None

    try:
        while RUNNING:
            pass_info = governor_pass()
            vm = psutil.virtual_memory()
            now = time.time()
            if vm.available < MIN_AVAIL_BYTES and (now - last_purge_ts) >= PURGE_COOLDOWN_SEC:
                last_ram_purge = purge_standby_ram()
                last_purge_ts = now

            pass_info["pid"] = os.getpid()
            pass_info["timer"] = timer_info
            pass_info["available_mb"] = round(psutil.virtual_memory().available / (1024 * 1024), 1)
            pass_info["last_ram_purge"] = last_ram_purge
            pass_info["timestamp"] = now
            write_status(pass_info)

            for _ in range(10):
                if not RUNNING:
                    break
                time.sleep(0.5)
    finally:
        disable_high_res_timer()
        try:
            if os.path.exists(PID_FILE):
                os.remove(PID_FILE)
        except Exception:
            pass


if __name__ == "__main__":
    main()
