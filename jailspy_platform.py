"""OS-specific pieces of JailSpy: app folders, Roblox process control, client launch.

Everything that differs between Linux and Windows lives here, so tracker.py stays portable.
The Windows branches are written from documentation and covered by unit tests on sample
output, but they have not been run on a real Windows machine yet.
"""
from __future__ import annotations

import contextlib
import csv
import io
import logging
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path
from typing import Any, Callable, Iterator, Mapping

log = logging.getLogger("jailspy.platform")

IS_WINDOWS = sys.platform == "win32"
LAUNCHER = "Windows.bat" if IS_WINDOWS else "./Linux.sh"

LINUX_CLIENT_NAMES = frozenset({"sober", "robloxplayerbeta", "robloxplayer", "roblox"})
WINDOWS_CLIENT_NAMES = frozenset({"robloxplayerbeta.exe"})
WINDOWS_START_GRACE_SECONDS = 55.0
WINDOWS_MISSING_GRACE_SECONDS = 6.0
WINDOWS_POLL_INTERVAL_SECONDS = 2.0


def app_dirs(system: str | None = None, env: Mapping[str, str] | None = None, home: Path | None = None) -> tuple[Path, Path]:
    """Return (data_dir, config_dir). Both are the same folder on Windows."""
    system = system or sys.platform
    env = os.environ if env is None else env
    home = home or Path.home()
    if system == "win32":
        base = Path(env.get("APPDATA") or home / "AppData" / "Roaming") / "JailSpy"
        return base, base
    return home / ".local" / "share" / "jailspy", home / ".config" / "jailspy"


def restrict_permissions(path: Path) -> None:
    """Make a secrets file private. On Windows the user profile ACL already limits access."""
    if not IS_WINDOWS:
        path.chmod(0o600)


def write_private(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(".tmp")
    temporary.write_text(content, encoding="utf-8")
    restrict_permissions(temporary)
    temporary.replace(path)


def parse_ps(output: str, own_pid: int = -1) -> list[tuple[int, str]]:
    """Parse `ps -eo pid=,comm=` output into (pid, name) rows for Roblox clients."""
    rows: list[tuple[int, str]] = []
    for line in output.splitlines():
        parts = line.strip().split(None, 1)
        if len(parts) == 2 and parts[1].casefold() in LINUX_CLIENT_NAMES:
            try:
                pid = int(parts[0])
            except ValueError:
                continue
            if pid != own_pid:
                rows.append((pid, parts[1]))
    return rows


def parse_tasklist(output: str, own_pid: int = -1) -> list[tuple[int, str]]:
    """Parse `tasklist /FO CSV /NH` output into (pid, name) rows for Roblox clients."""
    rows: list[tuple[int, str]] = []
    for record in csv.reader(io.StringIO(output)):
        if len(record) >= 2 and record[0].casefold() in WINDOWS_CLIENT_NAMES:
            try:
                pid = int(record[1])
            except ValueError:
                continue
            if pid != own_pid:
                rows.append((pid, record[0]))
    return rows


def _run_quiet(command: list[str]) -> str | None:
    kwargs: dict[str, Any] = {}
    if IS_WINDOWS:
        kwargs["creationflags"] = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    try:
        result = subprocess.run(command, capture_output=True, text=True, errors="replace", timeout=10, check=False, **kwargs)
    except (OSError, subprocess.SubprocessError):
        return None
    return result.stdout


def _query_roblox_processes() -> list[tuple[int, str]] | None:
    if IS_WINDOWS:
        output = _run_quiet(["tasklist", "/FO", "CSV", "/NH", "/FI", "IMAGENAME eq RobloxPlayerBeta.exe"])
        return None if output is None else parse_tasklist(output, os.getpid())
    output = _run_quiet(["ps", "-eo", "pid=,comm="])
    return None if output is None else parse_ps(output, os.getpid())


def list_roblox_processes() -> list[tuple[int, str]]:
    return _query_roblox_processes() or []


def visible_roblox_pids() -> set[int]:
    """Return PIDs owning a visible top-level window (with a title). Windows only."""
    if not IS_WINDOWS:
        return set()
    import ctypes  # noqa: PLC0415
    from ctypes import wintypes  # noqa: PLC0415

    user32 = ctypes.windll.user32  # type: ignore[attr-defined]
    wnd_enum_proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    user32.EnumWindows.argtypes = [wnd_enum_proc, wintypes.LPARAM]
    user32.EnumWindows.restype = wintypes.BOOL
    user32.IsWindowVisible.argtypes = [wintypes.HWND]
    user32.IsWindowVisible.restype = wintypes.BOOL
    user32.GetWindowTextLengthW.argtypes = [wintypes.HWND]
    user32.GetWindowTextLengthW.restype = ctypes.c_int
    user32.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.GetWindowTextW.restype = ctypes.c_int
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD

    pids: set[int] = set()
    ignored_titles = {"msctfime ui", "default ime"}

    def callback(hwnd: int, _lparam: int) -> bool:
        if not user32.IsWindowVisible(hwnd):
            return True
        length = user32.GetWindowTextLengthW(hwnd)
        if length <= 0:
            return True
        buf = ctypes.create_unicode_buffer(length + 1)
        user32.GetWindowTextW(hwnd, buf, length + 1)
        title = buf.value.strip().casefold()
        if title and title not in ignored_titles:
            pid = wintypes.DWORD()
            user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
            if pid.value:
                pids.add(int(pid.value))
        return True

    try:
        user32.EnumWindows(wnd_enum_proc(callback), 0)
    except OSError:
        return set()
    return pids


def list_active_roblox_processes(
    lister: Callable[[], list[tuple[int, str]] | None] = _query_roblox_processes,
    visible_pids_fn: Callable[[], set[int]] = visible_roblox_pids,
) -> list[tuple[int, str]] | None:
    """Return Roblox client processes that have an active game window (excludes Windows tray/background).

    Returns None if the process query itself failed/timed out.
    """
    processes = lister()
    if processes is None or not IS_WINDOWS or not processes:
        return processes
    visible = visible_pids_fn()
    return [(pid, name) for pid, name in processes if pid in visible]


def describe_roblox_windows(target_pids: set[int]) -> list[str]:
    """Return diagnostic strings for all top-level windows owned by target_pids. Windows only."""
    if not IS_WINDOWS or not target_pids:
        return []
    import ctypes  # noqa: PLC0415
    from ctypes import wintypes  # noqa: PLC0415

    user32 = ctypes.windll.user32  # type: ignore[attr-defined]
    wnd_enum_proc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    user32.EnumWindows.argtypes = [wnd_enum_proc, wintypes.LPARAM]
    user32.EnumWindows.restype = wintypes.BOOL
    user32.IsWindowVisible.argtypes = [wintypes.HWND]
    user32.IsWindowVisible.restype = wintypes.BOOL
    user32.IsIconic.argtypes = [wintypes.HWND]
    user32.IsIconic.restype = wintypes.BOOL
    user32.GetWindowTextLengthW.argtypes = [wintypes.HWND]
    user32.GetWindowTextLengthW.restype = ctypes.c_int
    user32.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
    user32.GetWindowTextW.restype = ctypes.c_int
    user32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
    user32.GetWindowThreadProcessId.restype = wintypes.DWORD
    user32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
    user32.GetWindowRect.restype = wintypes.BOOL

    details: list[str] = []

    def callback(hwnd: int, _lparam: int) -> bool:
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if int(pid.value) not in target_pids:
            return True
        vis = bool(user32.IsWindowVisible(hwnd))
        iconic = bool(user32.IsIconic(hwnd))
        length = user32.GetWindowTextLengthW(hwnd)
        title = ""
        if length > 0:
            buf = ctypes.create_unicode_buffer(length + 1)
            user32.GetWindowTextW(hwnd, buf, length + 1)
            title = buf.value
        rect = wintypes.RECT()
        user32.GetWindowRect(hwnd, ctypes.byref(rect))
        w = rect.right - rect.left
        h = rect.bottom - rect.top
        details.append(f"pid={pid.value} vis={int(vis)} iconic={int(iconic)} size={w}x{h} title={title!r}")
        return True

    try:
        user32.EnumWindows(wnd_enum_proc(callback), 0)
    except OSError:
        return []
    return details


def snapshot_windows_state() -> str:
    """Compact diagnostic line of all Roblox/bootstrapper processes and their windows (Windows only)."""
    if not IS_WINDOWS:
        return ""
    raw = _run_quiet(["tasklist", "/FO", "CSV", "/NH"]) or ""
    found = parse_tasklist_names(raw)
    pids = {pid for pid, _ in found}
    proc_str = ", ".join(f"{name}({pid})" for pid, name in found) if found else "none"
    win_str = "; ".join(describe_roblox_windows(pids)) if pids else "none"
    return f"procs=[{proc_str}] windows=[{win_str}]"


def roblox_client_running() -> bool:
    return bool(list_active_roblox_processes())


def close_roblox_clients() -> int:
    """Ask running Roblox clients to exit, then force-kill the ones that stay. Returns how many were found."""
    processes = list_roblox_processes()
    if IS_WINDOWS:
        if processes:
            log.info("close_roblox_clients(win): killing %s", processes)
        for pid, _ in processes:
            out = _run_quiet(["taskkill", "/F", "/T", "/PID", str(pid)])
            log.info("taskkill pid=%s out=%r", pid, (out or "").strip())
        if processes:
            deadline = time.monotonic() + 2.0
            while time.monotonic() < deadline and list_roblox_processes():
                time.sleep(0.1)
            remaining = list_roblox_processes()
            log.info("close_roblox_clients(win): remaining=%s %s", remaining, snapshot_windows_state())
        return len(processes)
    for pid, _ in processes:
        try:
            os.kill(pid, signal.SIGTERM)
        except OSError:
            continue
    deadline = time.monotonic() + 2.0
    while time.monotonic() < deadline and list_roblox_processes():
        time.sleep(0.1)
    for pid, _ in list_roblox_processes():
        try:
            os.kill(pid, signal.SIGKILL)
        except OSError:
            pass
    return len(processes)


class WindowsClientWatcher:
    """Popen-like handle for Windows.

    os.startfile() returns no process, and the Roblox launcher exits right after it hands
    over to RobloxPlayerBeta.exe. So the handle watches for the game process instead:
    poll() is None while the client is starting or running, and an exit code once it is
    gone (or never appeared within the start grace period).
    """

    def __init__(
        self,
        lister: Callable[[], list[tuple[int, str]] | None] = list_active_roblox_processes,
        clock: Callable[[], float] = time.monotonic,
        ignore_pids: frozenset[int] = frozenset(),
        on_exit: Callable[[], Any] | None = None,
        missing_grace: float = WINDOWS_MISSING_GRACE_SECONDS,
    ):
        self._lister = lister
        self._clock = clock
        self._ignore_pids = ignore_pids
        self._on_exit = on_exit
        self._missing_grace = missing_grace
        self._started = clock()
        self._last_check = float("-inf")
        self._seen = False
        self._missing_since: float | None = None
        self._last_snapshot: tuple[int, ...] | None = None
        self._returncode: int | None = None

    @property
    def returncode(self) -> int | None:
        return self._returncode

    def poll(self) -> int | None:
        if self._returncode is not None:
            return self._returncode
        now = self._clock()
        if now - self._last_check < WINDOWS_POLL_INTERVAL_SECONDS:
            return None
        self._last_check = now
        procs = self._lister()
        if procs is None:
            log.warning("watcher: process query returned None (timeout/error)")
            return None
        active_pids = tuple(sorted(pid for pid, _ in procs if pid not in self._ignore_pids))
        if active_pids != self._last_snapshot:
            self._last_snapshot = active_pids
            log.info("watcher: active_pids=%s seen=%s %s", list(active_pids), self._seen, snapshot_windows_state())
        if active_pids:
            if not self._seen:
                log.info("watcher: client appeared after %.1fs pids=%s", now - self._started, list(active_pids))
            elif self._missing_since is not None:
                log.info("watcher: client reappeared after %.1fs absence", now - self._missing_since)
            self._seen = True
            self._missing_since = None
            return None
        if self._seen:
            if self._missing_since is None:
                self._missing_since = now
                log.info("watcher: active window disappeared, starting %.1fs grace %s", self._missing_grace, snapshot_windows_state())
                return None
            if now - self._missing_since < self._missing_grace:
                return None
            log.info("watcher: exit confirmed after %.1fs grace, running cleanup", now - self._missing_since)
            if self._on_exit is not None:
                self._on_exit()
            self._returncode = 0
        elif now - self._started > WINDOWS_START_GRACE_SECONDS:
            log.warning("watcher: start grace (%.0fs) expired without active window %s", WINDOWS_START_GRACE_SECONDS, snapshot_windows_state())
            self._returncode = 1
        return self._returncode

    def terminate(self) -> None:
        close_roblox_clients()
        self._returncode = 0 if self._returncode is None else self._returncode


def sober_available() -> bool:
    if IS_WINDOWS or not shutil.which("flatpak"):
        return False
    return subprocess.run(["flatpak", "info", "org.vinegarhq.Sober"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False).returncode == 0


def launch_client(uri: str, require_sober: bool = False) -> Any:
    """Close running clients and open a roblox:// link. Returns an object with poll() and terminate().

    Linux: Sober through flatpak (required for auto-join), or xdg-open for a manual join.
    Windows: the registered roblox:// protocol handler (official client or Bloxstrap).
    """
    if IS_WINDOWS:
        close_roblox_clients()
        lingering = frozenset(pid for pid, _ in list_roblox_processes())
        log.info("launch_client(win): starting uri (lingering=%s)", sorted(lingering))
        try:
            os.startfile(uri)  # type: ignore[attr-defined]  # Windows only
        except OSError as exc:
            log.error("launch_client(win): os.startfile failed: %s", exc)
            raise RuntimeError("no_roblox_handler") from exc
        return WindowsClientWatcher(ignore_pids=lingering, on_exit=close_roblox_clients)
    if sober_available():
        command = ["flatpak", "run", "org.vinegarhq.Sober", uri]
    elif require_sober:
        raise RuntimeError("sober_missing")
    else:
        opener = shutil.which("xdg-open")
        if not opener:
            raise RuntimeError("no_opener")
        command = [opener, uri]
    close_roblox_clients()
    return subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


@contextlib.contextmanager
def configure_console() -> Iterator[None]:
    """Disable Windows QuickEdit and console mouse input so clicking/holding LMB never freezes or closes the TUI."""
    if not IS_WINDOWS:
        yield
        return
    import ctypes  # noqa: PLC0415
    from ctypes import wintypes  # noqa: PLC0415

    STD_INPUT_HANDLE = -10
    ENABLE_MOUSE_INPUT = 0x0010
    ENABLE_QUICK_EDIT_MODE = 0x0040
    ENABLE_EXTENDED_FLAGS = 0x0080

    kernel32 = ctypes.windll.kernel32  # type: ignore[attr-defined]
    kernel32.GetStdHandle.argtypes = [wintypes.DWORD]
    kernel32.GetStdHandle.restype = wintypes.HANDLE
    kernel32.GetConsoleMode.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel32.GetConsoleMode.restype = wintypes.BOOL
    kernel32.SetConsoleMode.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel32.SetConsoleMode.restype = wintypes.BOOL

    handle = kernel32.GetStdHandle(STD_INPUT_HANDLE)
    old_mode = wintypes.DWORD()
    saved = bool(handle) and bool(kernel32.GetConsoleMode(handle, ctypes.byref(old_mode)))
    if saved:
        new_mode = (old_mode.value & ~(ENABLE_QUICK_EDIT_MODE | ENABLE_MOUSE_INPUT)) | ENABLE_EXTENDED_FLAGS
        kernel32.SetConsoleMode(handle, new_mode)
    try:
        yield
    finally:
        if saved:
            kernel32.SetConsoleMode(handle, old_mode.value)


PROTOCOL_SCHEMES = ("roblox", "roblox-player")
DIAGNOSE_NAME_HINTS = ("roblox", "bloxstrap", "fishstrap", "voidstrap")


def classify_handler(command: str | None) -> str:
    """Name the client that owns a protocol handler command line."""
    if not command:
        return "not registered"
    lowered = command.casefold()
    for name in ("bloxstrap", "fishstrap", "voidstrap"):
        if name in lowered:
            return name
    return "roblox" if "roblox" in lowered else "unknown"


def registry_handler(scheme: str) -> str | None:
    """Read the `shell\\open\\command` of a URL protocol. Windows only."""
    if not IS_WINDOWS:
        return None
    import winreg  # noqa: PLC0415  (Windows only)

    subkey = rf"Software\Classes\{scheme}\shell\open\command"
    for hive in (winreg.HKEY_CURRENT_USER, winreg.HKEY_CLASSES_ROOT):
        try:
            with winreg.OpenKey(hive, subkey if hive == winreg.HKEY_CURRENT_USER else rf"{scheme}\shell\open\command") as key:
                value, _ = winreg.QueryValueEx(key, "")
                return str(value)
        except OSError:
            continue
    return None


def parse_tasklist_names(output: str, hints: tuple[str, ...] = DIAGNOSE_NAME_HINTS) -> list[tuple[int, str]]:
    """Every process from `tasklist /FO CSV /NH` whose image name contains one of the hints."""
    rows: list[tuple[int, str]] = []
    for record in csv.reader(io.StringIO(output)):
        if len(record) >= 2 and any(hint in record[0].casefold() for hint in hints):
            try:
                rows.append((int(record[1]), record[0]))
            except ValueError:
                continue
    return rows


def diagnose(version: str, handler_reader: Callable[[str], str | None] = registry_handler, tasklist_output: str | None = None) -> list[str]:
    """Human-readable report for bug reports: OS, link handlers, Roblox/Bloxstrap processes."""
    lines = [f"JailSpy {version}", f"platform: {sys.platform}, python {sys.version.split()[0]}"]
    if not IS_WINDOWS:
        lines.append("Link handlers and process names are only inspected on Windows.")
        return lines
    for scheme in PROTOCOL_SCHEMES:
        command = handler_reader(scheme)
        lines.append(f"{scheme}://  ->  {classify_handler(command)}")
        lines.append(f"    {command or '-'}")
    output = tasklist_output if tasklist_output is not None else (_run_quiet(["tasklist", "/FO", "CSV", "/NH"]) or "")
    found = parse_tasklist_names(output)
    lines.append("running processes: " + (", ".join(f"{name} ({pid})" for pid, name in found) if found else "none"))
    lines.append("Start a Roblox game, run this again while it is open, and send both outputs.")
    return lines
