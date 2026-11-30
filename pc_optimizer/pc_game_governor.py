#!/usr/bin/env python3
r"""
Unified PC & Game Anti-Stutter Governor.
- Locks Windows timer resolution to 0.5ms (timeBeginPeriod(1) + NtSetTimerResolution(5000)).
- Isolates background apps/stream encoders onto E-Cores on hybrid CPUs (>= 12 logical threads),
  keeping P-Cores unobstructed for games.
- Trims non-game helper working sets & purges Windows Standby List when free RAM < 6 GB (60s cooldown).
- Cleanly restores all affinity/priority on `--restore`.
- STRICTLY NEVER touches PUBG, BattlEye, Zakynthos, Valorant, Vanguard, or Antigravity handles.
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
PID_FILE = os.path.join(BASE_DIR, "pc_governor.pid")
STATUS_FILE = os.path.join(BASE_DIR, "pc_governor_status.json")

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
    "nvidia app.exe",
    "nvcontainer.exe",
    "fluentflyout.exe",
    "epicwebhelper.exe",
}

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


def get_target_ecores():
    total = psutil.cpu_count(logical=True) or 8
    if total >= 16:
        return list(range(12, total))
    if total >= 12:
        return list(range(total - 4, total))
    return []


def enable_high_res_timer():
    applied = {"timeBeginPeriod": False, "NtSetTimerResolution_0_5ms": None}
    try:
        applied["timeBeginPeriod"] = ctypes.WinDLL("winmm").timeBeginPeriod(1) == 0
    except Exception:
        pass
    try:
        current = ctypes.c_ulong()
        status = ctypes.WinDLL("ntdll").NtSetTimerResolution(5000, True, ctypes.byref(current))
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
    advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    token = wintypes.HANDLE()
    if not advapi32.OpenProcessToken(kernel32.GetCurrentProcess(), 0x0028, ctypes.byref(token)):
        return False
    try:
        luid = LUID()
        if not advapi32.LookupPrivilegeValueW(None, priv_name, ctypes.byref(luid)):
            return False
        tp = TOKEN_PRIVILEGES()
        tp.PrivilegeCount = 1
        tp.Privileges[0].Luid = luid
        tp.Privileges[0].Attributes = 0x00000002
        ok = advapi32.AdjustTokenPrivileges(token, False, ctypes.byref(tp), 0, None, None)
        return bool(ok) and ctypes.get_last_error() == 0
    finally:
        kernel32.CloseHandle(token)


def purge_standby_ram():
    trimmed = 0
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    for proc in psutil.process_iter(["pid", "name"]):
        try:
            pname = (proc.info["name"] or "").lower()
            if not pname or pname in NEVER_TOUCH or pname not in BACKGROUND_HELPER_PROCESSES:
                continue
            h = kernel32.OpenProcess(0x0500, False, int(proc.info["pid"]))
            if h:
                try:
                    if psapi.EmptyWorkingSet(h):
                        trimmed += 1
                finally:
                    kernel32.CloseHandle(h)
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            pass

    standby_purged = False
    try:
        _enable_privilege("SeIncreaseQuotaPrivilege")
        if _enable_privilege("SeProfileSingleProcessPrivilege"):
            cmd = ctypes.c_int(4)
            standby_purged = ctypes.WinDLL("ntdll").NtSetSystemInformation(80, ctypes.byref(cmd), ctypes.sizeof(cmd)) == 0
    except Exception:
        pass

    return {
        "trimmed_helpers": trimmed,
        "standby_purged": standby_purged,
        "available_mb": round(psutil.virtual_memory().available / (1024 * 1024), 1),
    }


def governor_pass():
    target_ecores = get_target_ecores()
    if not target_ecores:
        return {"target_ecores": [], "isolated_stream": [], "isolated_helpers": []}

    isolated_stream, isolated_helpers = [], []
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


def get_ancestor_pids():
    anc = {os.getpid()}
    try:
        for parent in psutil.Process(os.getpid()).parents():
            anc.add(parent.pid)
    except Exception:
        pass
    return anc


def stop_running_governor():
    skip_pids = get_ancestor_pids()
    if os.path.exists(PID_FILE):
        try:
            old_pid = int(open(PID_FILE, "r", encoding="utf-8").read().strip())
            if old_pid not in skip_pids and psutil.pid_exists(old_pid):
                p = psutil.Process(old_pid)
                if "python" in p.name().lower():
                    p.terminate()
                    p.wait(timeout=2)
        except Exception:
            pass
    for p in psutil.process_iter(["pid", "name", "cmdline"]):
        try:
            pid = p.info["pid"]
            pname = (p.info["name"] or "").lower()
            if pid not in skip_pids and "python" in pname:
                cmd = " ".join(p.info["cmdline"] or []).lower()
                if "pc_game_governor.py" in cmd:
                    p.terminate()
        except Exception:
            pass


def restore_all():
    stop_running_governor()
    all_cpus = list(range(psutil.cpu_count(logical=True) or 8))
    restored = 0
    for proc in psutil.process_iter(["pid", "name"]):
        try:
            pname = (proc.info["name"] or "").lower()
            if pname in STREAM_PROCESSES or pname in BACKGROUND_HELPER_PROCESSES:
                proc.cpu_affinity(all_cpus)
                proc.nice(psutil.NORMAL_PRIORITY_CLASS)
                restored += 1
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            pass
    disable_high_res_timer()
    print(json.dumps({"restored_processes": restored}, ensure_ascii=False, indent=2))


def write_status(payload: dict):
    try:
        with open(STATUS_FILE, "w", encoding="utf-8") as sf:
            json.dump(payload, sf, indent=2, ensure_ascii=False)
    except Exception:
        pass


def main():
    parser = argparse.ArgumentParser(description="Unified PC & Game Anti-Stutter Governor")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--once", action="store_true")
    group.add_argument("--purge-now", action="store_true")
    group.add_argument("--daemon", action="store_true")
    group.add_argument("--restore", action="store_true")
    args = parser.parse_args()

    if args.restore:
        restore_all()
        return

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

    stop_running_governor()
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
        if os.path.exists(PID_FILE):
            try:
                os.remove(PID_FILE)
            except Exception:
                pass


if __name__ == "__main__":
    main()
