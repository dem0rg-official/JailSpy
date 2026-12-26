#!/usr/bin/env python3
"""JailSpy — server tracker for Roblox Jailbreak."""
from __future__ import annotations

import argparse
import asyncio
import contextlib
import http.client
import json
import locale
import logging
import os
import re
import subprocess
import sys
import textwrap
import time
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path
from typing import Any
import urllib.error
import urllib.request
from urllib.parse import quote, urlencode

import jailspy_platform as plat

try:
    import curses
except ImportError:  # Windows without the windows-curses package
    curses = None  # type: ignore[assignment]

DATA_DIR, CONFIG_DIR = plat.app_dirs()
LOG_PATH = DATA_DIR / "jailspy.log"
LATEST_LOG_PATH = Path(__file__).resolve().parent / "latest.log"
log = logging.getLogger("jailspy")


def setup_logging() -> None:
    formatter = logging.Formatter("%(asctime)s %(levelname)s [%(name)s] %(message)s")
    LOG_PATH.parent.mkdir(parents=True, exist_ok=True)
    for path, mode in ((LOG_PATH, "a"), (LATEST_LOG_PATH, "w")):
        try:
            handler = logging.FileHandler(path, mode=mode, encoding="utf-8")
        except OSError:
            continue
        handler.setFormatter(formatter)
        log.addHandler(handler)
    log.setLevel(logging.INFO)


__version__ = "0.3.5b"
ROBLOX_PLACE_ID = "606849621"
MUFFIN_API = "https://api.muffinhook.site"
MUFFIN_TOKEN_PATH = DATA_DIR / "muffinhook-token"
MUFFIN_POLL_SECONDS = 5.0
MUFFIN_ROBBERIES = {
    "1": "Rising Bank", "2": "Jewelry Store", "3": "Museum", "4": "Power Plant",
    "5": "Passenger Train", "6": "Cargo Train", "7": "Cargo Ship", "8": "Cargo Plane",
    "12": "Bank Truck", "14": "Tomb", "15": "Casino", "16": "Mansion", "17": "Oil Rig",
}
CONFIG_PATH = CONFIG_DIR / "config.json"
INPUT_POLL_SECONDS = 0.02
RENDER_INTERVAL_SECONDS = 0.5
MESSAGE_DISPLAY_SECONDS = 4.0
CLIENT_CHECK_SECONDS = 2.0
AUTO_RETRY_SECONDS = 5.0
EARLY_EXIT_SECONDS = 60.0
DEFAULT_PITY_DELAY = 210.0
DEFAULT_MAX_PLAYERS = 25
SERVER_ID_WIDTH = 36
RESTART_EXIT_CODE = 75

# Physical-key mapping so hotkeys work on the Russian (ЙЦУКЕН) layout.
RU_TO_EN = dict(zip("йцукенгшщзхъфывапролджэячсмитьбю.", "qwertyuiop[]asdfghjkl;'zxcvbnm,./"))


def normalize_key(ch: str) -> str:
    low = ch.casefold()
    return RU_TO_EN.get(low, low)

TRANSLATIONS: dict[str, dict[str, str]] = {
    "ru": {
        "app_title": "JAILSPY",
        "tagline": "Трекер серверов для вашего фарма",
        "live": "LIVE",
        "connecting": "ПОДКЛЮЧЕНИЕ…",
        "active": "Активных",
        "updated": "Обновление",
        "filter": "Фильтр",
        "all_robberies": "все ограбления",
        "change": "изменить",
        "clear": "сбросить",
        "error": "Ошибка",
        "robbery": "Ограбление",
        "status": "Статус",
        "time": "Время",
        "server": "Сервер",
        "total": "Всего",
        "criminals": "Крим",
        "cops": "Копы",
        "full": "Полон",
        "yes": "Да",
        "no": "Нет",
        "no_id": "нет ID",
        "auto_off": "АВТО: выключено",
        "auto_running": "АВТО: {marker} · запуск #{launches} · процесс работает {elapsed}с · сервер {job}",
        "auto_state": "АВТО: {marker} · {phase}",
        "auto_error": "Авто-ошибка",
        "select": "выбор",
        "join": "подключиться",
        "auto": "авто",
        "full_filter": "полные",
        "open_filter": "готовые",
        "count_filter": "лимит игроков",
        "max_players": "макс. игроков",
        "pity": "pity",
        "delay": "задержка",
        "language": "язык",
        "on": "ВКЛ",
        "off": "ВЫКЛ",
        "status_open": "Открыто",
        "status_active": "Активно",
        "status_unknown": "Неизвестно",
        "status_closed": "Завершено",
        "set_max_players": "макс. игроков",
        "filter_key": "фильтр",
        "reload": "обновить",
        "quit": "выход",
        "no_rows": "Нет активных ограблений",
        "no_candidate": "жду подходящий активный сервер",
        "refreshing": "обновляю список серверов перед подключением",
        "waiting_process": "Roblox запущен, жду завершения",
        "process_done": "процесс завершён",
        "early_exit": "клиент закрыт раньше минуты, повторный запуск",
        "next_launch": "следующий запуск через",
        "launch_sent": "Подключение к {name} отправлено",
        "auto_enabled": "Автоцикл включён для {marker}",
        "auto_disabled": "Автоподключение остановлено",
        "no_selection": "Нет подходящего ограбления для автоподключения",
        "reconnect": "Переподключение запрошено",
        "no_server_id": "У записи нет server ID",
        "sober_missing": "Sober не найден: установите org.vinegarhq.Sober для автоподключения",
        "no_opener": "Не найден flatpak или xdg-open",
        "no_roblox_handler": "Не удалось открыть ссылку roblox://. Установите и запустите Roblox хотя бы раз",
        "curses_missing": "Не найден модуль curses. Запустите Windows.bat, он установит windows-curses",
        "roblox_running": "запущен",
        "roblox_closed": "закрыт",
        "launches": "Запусков",
        "last_launch": "Последний запуск",
        "client": "Roblox-клиент",
        "never": "никогда",
        "filters": "Фильтры",
        "skip_full": "пропускать полные",
        "only_open": "только открытые",
        "pity_on": "вкл",
        "pity_off": "выкл",
        "pity_status": "Pity cooldown",
        "wizard_title": "JailSpy — первоначальная настройка",
        "choose_language": "Выберите язык / Choose language",
        "russian": "Русский",
        "english": "English",
        "settings": "настройки",
        "token": "Токен",
        "change_token": "Сменить токен",
        "token_keep": "Пустой ввод + Enter оставит текущий токен.",
        "ok": "ОК",
        "back": "назад",
        "edit_value": "изменить",
        "restart_note": "Источник или токен изменён, перезапускаю…",
        "muffin_howto": "1. Войдите через Discord на https://www.muffinhook.site в своём браузере.\n2. Откройте DevTools (F12) → Application/Storage → Local Storage → https://www.muffinhook.site.\n3. Скопируйте значение ключа muffin_auth_token.",
        "muffin_unauthorized": "MuffinHook отклонил токен (401). Запустите {launcher} --setup и вставьте новый.",
        "auth_title": "Авторизация",
        "auth_success": "Сессия сохранена.",
        "auth_paste": "Вставьте токен (ввод скрыт), Enter — отмена: ",
        "auth_invalid": "Токен пустой или содержит пробелы, ничего не сохранено.",
        "auth_migrated": "Найдена сохранённая сессия, использую её.",
        "setup_done": "Настройка завершена. Запускаю dashboard…",
        "browser_unknown": "браузер по умолчанию",
        "login_required": "Нужен токен MuffinHook. Запустите настройку: {launcher} --setup",
        "enter_value": "Введите значение",
        "seconds": "сек",
        "invalid_number": "Некорректное число",
    },
    "en": {
        "app_title": "JAILSPY",
        "tagline": "Server Tracker for Your Grind",
        "live": "LIVE",
        "connecting": "CONNECTING…",
        "active": "Active",
        "updated": "Updated",
        "filter": "Filter",
        "all_robberies": "all robberies",
        "change": "edit",
        "clear": "clear",
        "error": "Error",
        "robbery": "Robbery",
        "status": "Status",
        "time": "Time",
        "server": "Server",
        "total": "Total",
        "criminals": "Crim",
        "cops": "Cops",
        "full": "Full",
        "yes": "Yes",
        "no": "No",
        "no_id": "no ID",
        "auto_off": "AUTO: off",
        "auto_running": "AUTO: {marker} · launch #{launches} · process running {elapsed}s · server {job}",
        "auto_state": "AUTO: {marker} · {phase}",
        "auto_error": "Auto error",
        "select": "select",
        "join": "join",
        "auto": "auto",
        "full_filter": "full",
        "open_filter": "ready",
        "count_filter": "player limit",
        "max_players": "max players",
        "pity": "pity",
        "delay": "delay",
        "language": "language",
        "on": "ON",
        "off": "OFF",
        "status_open": "Open",
        "status_active": "Active",
        "status_unknown": "Unknown",
        "status_closed": "Completed",
        "set_max_players": "max players",
        "filter_key": "filter",
        "reload": "reload",
        "quit": "quit",
        "no_rows": "No active robberies",
        "no_candidate": "waiting for a matching active server",
        "refreshing": "refreshing server list before joining",
        "waiting_process": "Roblox launched, waiting for exit",
        "process_done": "process exited",
        "early_exit": "client closed within a minute, relaunching",
        "next_launch": "next launch in",
        "launch_sent": "Connection to {name} sent",
        "auto_enabled": "Auto cycle enabled for {marker}",
        "auto_disabled": "Auto-join stopped",
        "no_selection": "No matching robbery to auto-join",
        "reconnect": "Reconnect requested",
        "no_server_id": "The record has no server ID",
        "sober_missing": "Sober not found: install org.vinegarhq.Sober for auto-join",
        "no_opener": "Neither flatpak nor xdg-open was found",
        "no_roblox_handler": "Could not open the roblox:// link. Install and start Roblox at least once",
        "curses_missing": "The curses module is missing. Run Windows.bat, it installs windows-curses",
        "roblox_running": "running",
        "roblox_closed": "closed",
        "launches": "Launches",
        "last_launch": "Last launch",
        "client": "Roblox client",
        "never": "never",
        "filters": "Filters",
        "skip_full": "skip full",
        "only_open": "open only",
        "pity_on": "on",
        "pity_off": "off",
        "pity_status": "Pity cooldown",
        "wizard_title": "JailSpy — first-run setup",
        "choose_language": "Choose language / Выберите язык",
        "russian": "Русский",
        "english": "English",
        "settings": "settings",
        "token": "Token",
        "change_token": "Change token",
        "token_keep": "Empty input + Enter keeps the current token.",
        "ok": "OK",
        "back": "back",
        "edit_value": "edit",
        "restart_note": "Source or token changed, restarting…",
        "muffin_howto": "1. Sign in with Discord at https://www.muffinhook.site in your own browser.\n2. Open DevTools (F12) → Application/Storage → Local Storage → https://www.muffinhook.site.\n3. Copy the value of the muffin_auth_token key.",
        "muffin_unauthorized": "MuffinHook rejected the token (401). Run {launcher} --setup and paste a new one.",
        "auth_title": "Authentication",
        "auth_success": "Session saved.",
        "auth_paste": "Paste the token (input hidden), Enter to cancel: ",
        "auth_invalid": "Token is empty or contains spaces, nothing saved.",
        "auth_migrated": "Found a saved session, using it.",
        "setup_done": "Setup complete. Starting dashboard…",
        "browser_unknown": "default browser",
        "login_required": "A MuffinHook token is required. Run setup: {launcher} --setup",
        "enter_value": "Enter value",
        "seconds": "sec",
        "invalid_number": "Invalid number",
    },
}


class Translator:
    def __init__(self, language: str):
        self.language = language if language in TRANSLATIONS else "ru"

    def __call__(self, key: str, **values: Any) -> str:
        text = TRANSLATIONS[self.language].get(key, TRANSLATIONS["en"].get(key, key))
        text = text.replace("{launcher}", plat.LAUNCHER)
        return text.format(**values) if values else text


@dataclass(frozen=True)
class Robbery:
    name: str
    marker: str
    status: str
    status_code: int
    opening_time: str
    job_id: str
    players: str
    total_players: int | None
    criminals: int | None
    cops: int | None
    region: str
    server_full: bool
    timestamp: str
    raw: dict[str, Any]
    source_id: str = ""

    @property
    def joinable(self) -> bool:
        return bool(self.job_id)

    @property
    def join_uri(self) -> str | None:
        if not self.job_id:
            return None
        return f"roblox://experiences/start?placeId={ROBLOX_PLACE_ID}&gameInstanceId={quote(self.job_id, safe='')}"


@dataclass
class JoinFilters:
    skip_full: bool = False
    only_open: bool = False
    player_count: bool = False
    max_players: int = DEFAULT_MAX_PLAYERS


@dataclass
class SessionTelemetry:
    launches: int = 0
    last_launch: float = 0.0


@dataclass
class AutoJoin:
    enabled: bool = False
    marker: str = ""
    process: subprocess.Popen[Any] | None = None
    current_job: str = ""
    last_job: str = ""
    phase: str = "off"
    last_error: str = ""
    retry_at: float = 0.0
    launches: int = 0
    started_at: float = 0.0
    pity_enabled: bool = False
    pity_delay: float = DEFAULT_PITY_DELAY
    filters: JoinFilters = field(default_factory=JoinFilters)

    def stop(self, phase: str = "off") -> None:
        if self.process is not None and self.process.poll() is None:
            try:
                self.process.terminate()
            except OSError:
                pass
        self.process = None
        self.current_job = ""
        self.enabled = False
        self.phase = phase
        self.retry_at = 0.0


def _number(value: Any) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        return max(0, int(value))
    if isinstance(value, str) and value.strip().isdigit():
        return int(value.strip())
    return None


def _localized_status(status_code: int, t: Translator) -> str:
    return {
        1: t("status_open"),
        2: t("status_active"),
        3: t("status_closed"),
    }.get(status_code, t("status_unknown"))


def _timestamp_sort_key(value: str) -> tuple[int, Any]:
    if not value:
        return (0, "")
    try:
        return (2, float(value))
    except ValueError:
        pass
    try:
        parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
        return (2, parsed.timestamp())
    except ValueError:
        return (1, value)


def _format_opening_time(value: Any) -> str:
    if value in (None, ""):
        return "—"
    if isinstance(value, (int, float)):
        try:
            return datetime.fromtimestamp(float(value)).strftime("%H:%M:%S")
        except (OverflowError, OSError, ValueError):
            return "—"
    text = str(value).strip()
    # Keep the clock displayed by the provider. Converting an ISO timestamp to
    # the local timezone would make the table jump between users' time zones.
    time_match = re.search(r"(?:T|\s)(\d{2}:\d{2}:\d{2})", text)
    if time_match:
        return time_match.group(1)
    if len(text) >= 8 and text[2] == ":" and text[5] == ":":
        return text[:8]
    try:
        parsed = datetime.fromisoformat(text.replace("Z", "+00:00"))
        return parsed.strftime("%H:%M:%S")
    except ValueError:
        return "—"


def _is_server_full(criminals: int | None, cops: int | None) -> bool:
    if criminals is None or cops is None:
        return False
    # A criminal slot exists for each cop plus four baseline criminal slots.
    # The global criminal cap is 18.
    maximum_criminals = min(18, 4 * (cops + 1))
    return criminals >= maximum_criminals


def _muffin_status(value: Any) -> tuple[str, int]:
    text = str(value or "").strip().casefold()
    if text.startswith("open"):
        return "Open", 1
    if text in ("in robbery", "robbery in progress"):
        return "Active", 2
    return "Unknown", 0


def normalize_muffin_feed(data: Any) -> list[Robbery]:
    """Turn the /export/servers payload into one row per open or active robbery."""
    if isinstance(data, dict):
        data = data.get("servers")
    if not isinstance(data, list):
        return []
    rows: list[Robbery] = []
    for server in data:
        if not isinstance(server, dict):
            continue
        info = server.get("ServerInfo") if isinstance(server.get("ServerInfo"), dict) else {}
        job_id = str(info.get("JobID") or server.get("jobId") or "")
        robberies = server.get("Robberies") if isinstance(server.get("Robberies"), dict) else server.get("RobberyData")
        if not job_id or not isinstance(robberies, dict):
            continue
        criminals = _number(info.get("CrimCount"))
        cops = _number(info.get("PoliceCount"))
        total = criminals + cops if criminals is not None and cops is not None else None
        updated = server.get("lastUpdated")
        if isinstance(updated, dict):
            updated = updated.get("$date")
        timestamp = str(updated or "")
        geo = server.get("RegionData")
        geo = geo.get("geolocation") if isinstance(geo, dict) else None
        region = ", ".join(str(geo[k]) for k in ("city", "regionName", "country") if isinstance(geo, dict) and geo.get(k)) or "—"
        source_id = str(server.get("_id") or "")
        for robbery_id, entry in robberies.items():
            entry = entry if isinstance(entry, dict) else {}
            descs = entry.get("Descs") if isinstance(entry.get("Descs"), dict) else {}
            raw_status = entry.get("status") if "status" in entry else descs.get("Status")
            status, code = _muffin_status(raw_status)
            if code not in (1, 2):
                continue
            name = str(entry.get("name") or MUFFIN_ROBBERIES.get(str(robbery_id), f"Robbery {robbery_id}"))
            rows.append(Robbery(
                name=name, marker=name, status=status, status_code=code,
                opening_time=_format_opening_time(timestamp), job_id=job_id,
                players=str(total) if total is not None else "—", total_players=total,
                criminals=criminals, cops=cops, region=region,
                server_full=_is_server_full(criminals, cops), timestamp=timestamp,
                raw=server, source_id=source_id,
            ))
    return rows


def muffin_request(token: str, server_id: str | None = None) -> Any:
    url = MUFFIN_API + "/export/servers" + (f"?{urlencode({'id': server_id})}" if server_id else "")
    request = urllib.request.Request(url, headers={"Authorization": f"Bearer {token}", "Accept": "application/json", "User-Agent": "JailSpy"})
    try:
        with urllib.request.urlopen(request, timeout=15) as response:
            return json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as exc:
        raise RuntimeError("muffin_unauthorized" if exc.code in (401, 403) else f"MuffinHook HTTP {exc.code}") from exc
    except http.client.HTTPException as exc:
        raise RuntimeError(f"MuffinHook HTTP error: {exc}") from exc
    except ValueError as exc:
        raise RuntimeError(f"MuffinHook: bad JSON ({exc})") from exc


def resolve_join_uri(row: Robbery, token: str = "") -> str | None:
    """Return the Roblox URI for a row. MuffinHook rows need a second request for the real job ID."""
    if not row.source_id:
        return row.join_uri
    info = muffin_request(token, row.source_id)
    if not isinstance(info, dict):
        return None
    place = quote(str(info.get("placeId") or ROBLOX_PLACE_ID), safe="")
    if info.get("launchData"):
        return f"roblox://experiences/start?placeId={place}&launchData={quote(str(info['launchData']), safe='')}"
    if info.get("private") and info.get("accessCode"):
        return f"roblox://navigation/share_links?code={quote(str(info['accessCode']), safe='')}&type=Server"
    if info.get("jobId"):
        return f"roblox://experiences/start?placeId={place}&gameInstanceId={quote(str(info['jobId']), safe='')}"
    return None


def latest_for_marker(rows: list[Robbery], marker: str, filters: JoinFilters | None = None, exclude_job: str = "") -> Robbery | None:
    candidates = [row for row in rows if row.marker == marker and row.joinable and not (exclude_job and row.job_id == exclude_job)]
    if filters is not None:
        candidates = [
            row for row in candidates
            if not (filters.skip_full and row.server_full)
            and not (filters.only_open and row.status_code != 1)
            and not (filters.player_count and (row.total_players is None or row.total_players > filters.max_players))
        ]
    return max(candidates, key=lambda row: _timestamp_sort_key(row.timestamp)) if candidates else None


def filtered_rows(rows: list[Robbery], filter_text: str) -> list[Robbery]:
    needle = filter_text.strip().casefold()
    if not needle:
        return rows
    return [row for row in rows if needle in row.name.casefold() or needle in row.marker.casefold()]


def _display_width(text: str) -> int:
    return len(text)


def _clip(text: Any, width: int) -> str:
    value = " ".join(str(text).replace("\n", " ").split())
    if width <= 0:
        return ""
    if _display_width(value) > width:
        return "…" if width == 1 else value[: width - 1] + "…"
    return value.ljust(width)


def _safe_add(screen: Any, y: int, x: int, text: str, attr: int = 0, width: int | None = None) -> None:
    try:
        if width is not None:
            text = text[:width]
        screen.addstr(y, x, text, attr)
    except curses.error:
        pass


def _init_colors() -> dict[str, int]:
    dim_fallback = getattr(curses, "A_DIM", curses.A_NORMAL)
    colors = {
        "normal": curses.A_NORMAL,
        "title": curses.A_BOLD,
        "green": curses.A_NORMAL,
        "yellow": curses.A_NORMAL,
        "red": curses.A_NORMAL,
        "cyan": curses.A_NORMAL,
        "dim": dim_fallback,
        "selected": curses.A_REVERSE,
    }
    if not curses.has_colors():
        return colors
    curses.start_color()
    try:
        curses.use_default_colors()
        bg = -1
    except curses.error:
        bg = curses.COLOR_BLACK
    normal_fg = -1 if bg == -1 else curses.COLOR_WHITE

    # Avoid A_BOLD on basic colors: on Windows (PDCurses/cmd) A_BOLD turns
    # standard ANSI colors into harsh neon shades (#00FFFF, #00FF00, #FFFF00).
    if getattr(curses, "COLORS", 0) >= 256:
        pairs = [(1, 73), (2, 114), (3, 179), (4, 167), (5, normal_fg), (6, 244)]
        dim_attr = curses.color_pair(6)
    else:
        pairs = [
            (1, curses.COLOR_CYAN),
            (2, curses.COLOR_GREEN),
            (3, curses.COLOR_YELLOW),
            (4, curses.COLOR_RED),
            (5, normal_fg),
        ]
        dim_attr = dim_fallback

    for pair, color in pairs:
        try:
            curses.init_pair(pair, color, bg)
        except curses.error:
            return colors

    title_attr = curses.color_pair(1) if plat.IS_WINDOWS else (curses.color_pair(1) | curses.A_BOLD)
    colors.update({
        "title": title_attr,
        "cyan": curses.color_pair(1),
        "green": curses.color_pair(2),
        "yellow": curses.color_pair(3),
        "red": curses.color_pair(4),
        "normal": curses.color_pair(5),
        "dim": dim_attr,
    })
    return colors


def _table_columns(t: Translator, width: int) -> list[tuple[str, int]]:
    columns = [
        ("№", 3), (t("robbery"), 20), (t("status"), 10), (t("time"), 8),
        (t("server"), SERVER_ID_WIDTH), (t("total"), 5), (t("criminals"), 5),
        (t("cops"), 5), (t("full"), 5),
    ]
    gap = 2 * (len(columns) - 1)
    # First squeeze everything except the full server ID, then let the ID shrink too.
    for minimums in ([2, 12, 6, 8, SERVER_ID_WIDTH, 3, 3, 3, 3], [2, 8, 6, 8, 8, 3, 3, 3, 3]):
        while sum(size for _, size in columns) + gap > max(1, width):
            candidates = [i for i, (_, size) in enumerate(columns) if size > minimums[i]]
            if not candidates:
                break
            index = max(candidates, key=lambda i: columns[i][1])
            title, size = columns[index]
            columns[index] = (title, size - 1)
    return columns


def _row_cells(t: Translator, row: Robbery) -> list[str]:
    return [
        "", row.name, _localized_status(row.status_code, t), row.opening_time,
        row.job_id or t("no_id"),
        str(row.total_players if row.total_players is not None else "—"),
        str(row.criminals if row.criminals is not None else "—"),
        str(row.cops if row.cops is not None else "—"),
        t("yes") if row.server_full else t("no"),
    ]


def render_ui(screen: Any, colors: dict[str, int], t: Translator, rows: list[Robbery], selected: int, filter_text: str, connected: bool, error: str | None, auto: AutoJoin, telemetry: SessionTelemetry, message: str, client_running: bool, prompt_label: str = "", prompt_buffer: str | None = None, status_note: str = "") -> None:
    height, width = screen.getmaxyx()
    screen.erase()
    visible = filtered_rows(rows, filter_text)
    selected = max(0, min(selected, max(0, len(visible) - 1)))
    state = t("live") if connected else t("connecting")
    state_attr = colors["green"] if connected else colors["yellow"]

    _safe_add(screen, 0, 0, f" {t('app_title')} — {t('tagline')} ", colors["title"], width)
    _safe_add(screen, 1, 1, f"{t('active')}: {len(visible)}/{len(rows)}   {t('updated')}: {time.strftime('%H:%M:%S')}", colors["dim"], width - 2)
    _safe_add(screen, 0, max(0, width - len(state) - 3), f" {state} ", state_attr, len(state) + 2)
    if status_note:
        _safe_add(screen, 0, max(0, width - len(state) - 6 - len(status_note)), f" {status_note} ", colors["yellow"], len(status_note) + 2)
    filter_label = filter_text or t("all_robberies")
    if prompt_buffer is not None:
        _safe_add(screen, 2, 1, f"{prompt_label}: {prompt_buffer}█   [Enter] OK   [Esc]", colors["yellow"], width - 2)
    else:
        _safe_add(screen, 2, 1, f"{t('filter')}: [{filter_label}]   [/] {t('change')}   [C] {t('clear')}", colors["cyan"], width - 2)
    if error:
        _safe_add(screen, 3, 1, f"{t('error')}: {error}", colors["red"], width - 2)

    top = 5
    bottom = max(top + 2, height - 10)
    columns = _table_columns(t, width)
    header = "  ".join(_clip(title, size) for title, size in columns)
    _safe_add(screen, top, 0, header, colors["title"], width)
    _safe_add(screen, top + 1, 0, "─" * min(width, len(header)), colors["dim"])
    max_rows = max(0, bottom - top - 1)
    start = max(0, min(selected - max_rows + 1, max(0, len(visible) - max_rows)))
    for line, row in enumerate(visible[start:start + max_rows], start):
        y = top + 2 + line - start
        attr = colors["selected"] if line == selected else colors["normal"]
        cells = _row_cells(t, row)
        cells[0] = str(line + 1)
        x = 0
        for index, ((_, column_width), cell) in enumerate(zip(columns, cells)):
            cell_attr = attr
            if line != selected and index == 2:
                cell_attr = colors["green"] if row.status_code == 1 else colors["yellow"]
            if line != selected and index == 8 and row.server_full:
                cell_attr = colors["red"]
            _safe_add(screen, y, x, _clip(cell, column_width), cell_attr, column_width)
            x += column_width + 2

    panel_y = max(top + 3, height - 9)
    _safe_add(screen, panel_y, 1, "─" * max(1, width - 2), colors["dim"])
    if auto.enabled:
        if auto.process is not None and auto.process.returncode is None:
            elapsed = int(time.monotonic() - auto.started_at)
            auto_text = t("auto_running", marker=auto.marker, launches=auto.launches, elapsed=elapsed, job=auto.current_job)
        else:
            auto_text = t("auto_state", marker=auto.marker, phase=t(auto.phase))
            remaining = auto.retry_at - time.monotonic()
            if auto.retry_at and remaining > 0:
                auto_text += f" · {t('next_launch')}: {int(remaining) + 1} {t('seconds')}"
        _safe_add(screen, panel_y + 1, 1, auto_text, colors["green"], width - 2)
    else:
        _safe_add(screen, panel_y + 1, 1, t("auto_off"), colors["dim"], width - 2)
    on, off = colors["green"], colors["dim"]
    count_on = auto.filters.player_count
    parts = [
        (f"[F] {t('skip_full')}: {'ON' if auto.filters.skip_full else 'OFF'}", auto.filters.skip_full),
        (f"[O] {t('only_open')}: {'ON' if auto.filters.only_open else 'OFF'}", auto.filters.only_open),
        (f"[N] {t('count_filter')}: {'≤' + str(auto.filters.max_players) if count_on else 'OFF'}", count_on),
    ]
    x = 1
    for text, active in parts:
        _safe_add(screen, panel_y + 2, x, text, on if active else off, max(1, width - x - 1))
        x += len(text) + 3
    if auto.last_error:
        _safe_add(screen, panel_y + 3, 1, f"{t('auto_error')}: {err_text(t, auto.last_error)}", colors["red"], width - 2)
    elif message:
        _safe_add(screen, panel_y + 3, 1, message, colors["cyan"], width - 2)
    client_state = t("roblox_running") if client_running else t("roblox_closed")
    last_launch = time.strftime("%H:%M:%S", time.localtime(telemetry.last_launch)) if telemetry.last_launch else t("never")
    telemetry_text = f"{t('client')}: {client_state} · {t('launches')}: {telemetry.launches} · {t('last_launch')}: {last_launch} · "
    _safe_add(screen, panel_y + 5, 1, telemetry_text, on if client_running else off, width - 2)
    pity_text = f"{t('pity_status')}: {t('pity_on') if auto.pity_enabled else t('pity_off')} ({int(auto.pity_delay)} {t('seconds')})"
    _safe_add(screen, panel_y + 5, 1 + len(telemetry_text), pity_text, on if auto.pity_enabled else off, max(1, width - len(telemetry_text) - 2))
    _safe_add(screen, height - 3, 1, "[↑↓] " + t("select") + "   [Enter] " + t("join") + "   [A] " + t("auto") + "   [P] " + t("pity") + "   [R] " + t("reload") + "   [S] " + t("settings") + "   [Q] " + t("quit"), colors["cyan"], width - 2)
    screen.refresh()


def read_muffin_token(path: Path = MUFFIN_TOKEN_PATH) -> str:
    try:
        return path.read_text(encoding="utf-8").strip()
    except OSError:
        return ""


def save_token(token: str) -> None:
    plat.write_private(MUFFIN_TOKEN_PATH, token)


def has_session() -> bool:
    return bool(read_muffin_token())


def load_config(path: Path = CONFIG_PATH) -> dict[str, Any] | None:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) and data.get("setup_complete") else None
    except (OSError, ValueError):
        return None


def save_config(config: dict[str, Any], path: Path = CONFIG_PATH) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(config, ensure_ascii=False, indent=2), encoding="utf-8")
    temporary.replace(path)


# ---------------------------------------------------------------- TUI screens

def _disable_mouse() -> None:
    if hasattr(curses, "mousemask"):
        try:
            curses.mousemask(0)
        except curses.error:
            pass


def _consume_escape_sequence(screen: Any, restore_blocking: bool) -> bool:
    """Return True if `\x1b` started a multi-char escape sequence (e.g. mouse/focus), draining it."""
    if restore_blocking:
        screen.nodelay(True)
    saw_extra = False
    try:
        while True:
            try:
                screen.get_wch()
                saw_extra = True
            except curses.error:
                break
    finally:
        if restore_blocking:
            screen.nodelay(False)
    return saw_extra


@contextlib.contextmanager
def tui_screen() -> Any:
    """Own the terminal for the setup wizard and for token prompts outside the dashboard."""
    os.environ.setdefault("ESCDELAY", "25")
    try:
        locale.setlocale(locale.LC_ALL, "")
    except locale.Error:
        pass
    screen = curses.initscr()
    try:
        curses.noecho()
        curses.cbreak()
        screen.keypad(True)
        _disable_mouse()
        try:
            curses.curs_set(0)
        except curses.error:
            pass
        with plat.configure_console():
            yield screen, _init_colors()
    finally:
        try:
            curses.nocbreak()
            screen.keypad(False)
            curses.echo()
            curses.endwin()
        except curses.error:
            pass


def _wrap_lines(text: str, width: int) -> list[str]:
    lines: list[str] = []
    for paragraph in text.split("\n"):
        lines.extend(textwrap.wrap(paragraph, max(10, width)) or [""])
    return lines


def _draw_screen(screen: Any, colors: dict[str, int], t: Translator, title: str, body: str) -> tuple[int, int]:
    """Draw the common header, title and wrapped body. Returns the next free row and the screen width."""
    height, width = screen.getmaxyx()
    screen.erase()
    _safe_add(screen, 0, 0, f" {t('app_title')} — {t('tagline')} ", colors["title"], width)
    _safe_add(screen, 2, 2, title, colors["cyan"], width - 4)
    _safe_add(screen, 3, 2, "─" * max(1, width - 4), colors["dim"])
    y = 5
    for line in _wrap_lines(body, width - 4) if body else []:
        if y >= height - 2:
            break
        _safe_add(screen, y, 2, line, colors["normal"], width - 4)
        y += 1
    return y + (1 if body else 0), width


def tui_choice(screen: Any, colors: dict[str, int], t: Translator, title: str, options: list[str], body: str = "", index: int = 0) -> int | None:
    """Pick one option with arrows or digits. Enter confirms, Esc returns None."""
    index = max(0, min(index, len(options) - 1))
    screen.nodelay(False)
    while True:
        y, width = _draw_screen(screen, colors, t, title, body)
        height = screen.getmaxyx()[0]
        for number, option in enumerate(options):
            if y + number >= height - 2:
                break
            attr = colors["selected"] if number == index else colors["normal"]
            _safe_add(screen, y + number, 2, f" [{number + 1}] {option} ".ljust(max(1, width - 4)), attr, width - 4)
        _safe_add(screen, height - 1, 2, f"[↑↓] {t('select')}   [Enter] {t('ok')}   [Esc] {t('back')}", colors["dim"], width - 4)
        screen.refresh()
        try:
            key = screen.get_wch()
        except curses.error:
            continue
        if key == curses.KEY_UP or (isinstance(key, str) and normalize_key(key) == "k"):
            index = (index - 1) % len(options)
        elif key == curses.KEY_DOWN or (isinstance(key, str) and normalize_key(key) == "j"):
            index = (index + 1) % len(options)
        elif key in ("\n", "\r", curses.KEY_ENTER):
            return index
        elif key == "\x1b":
            if not _consume_escape_sequence(screen, restore_blocking=True):
                return None
        elif isinstance(key, str) and key.isdigit() and 1 <= int(key) <= len(options):
            index = int(key) - 1


def tui_input(screen: Any, colors: dict[str, int], t: Translator, title: str, label: str, body: str = "", hidden: bool = False, initial: str = "", error: str = "") -> str | None:
    """Single-line input. Hidden mode shows dots. Enter confirms, Esc returns None."""
    buffer = initial
    screen.nodelay(False)
    while True:
        y, width = _draw_screen(screen, colors, t, title, body)
        height = screen.getmaxyx()[0]
        shown = ("•" * len(buffer)) if hidden else buffer
        room = max(1, width - 8 - len(label))
        _safe_add(screen, y, 2, f"{label}: ", colors["yellow"], width - 4)
        _safe_add(screen, y, 4 + len(label), shown[-room:] + "█", colors["normal"], room + 1)
        if hidden and buffer:
            _safe_add(screen, y + 1, 2, f"({len(buffer)})", colors["dim"], width - 4)
        if error:
            _safe_add(screen, y + 3, 2, error, colors["red"], width - 4)
        _safe_add(screen, height - 1, 2, f"[Enter] {t('ok')}   [Esc] {t('back')}", colors["dim"], width - 4)
        screen.refresh()
        try:
            key = screen.get_wch()
        except curses.error:
            continue
        if key in ("\n", "\r", curses.KEY_ENTER):
            return buffer.strip().strip('"\'')
        if key == "\x1b":
            if not _consume_escape_sequence(screen, restore_blocking=True):
                return None
            continue
        if key in ("\x7f", "\b", curses.KEY_BACKSPACE):
            buffer = buffer[:-1]
        elif isinstance(key, str) and key.isprintable() and len(buffer) < 4096:
            buffer += key
        error = ""


def tui_token_step(screen: Any, colors: dict[str, int], t: Translator, can_keep: bool) -> str:
    """Ask for the token. Returns 'saved', 'kept' (empty input, existing token) or 'back' (Esc)."""
    body = t("muffin_howto")
    if can_keep:
        body += "\n\n" + t("token_keep")
    error = ""
    while True:
        value = tui_input(screen, colors, t, t("auth_title"), t("token"), body, hidden=True, error=error)
        if value is None:
            return "back"
        if not value:
            if can_keep:
                return "kept"
            error = t("auth_invalid")
            continue
        if any(ch.isspace() for ch in value):
            error = t("auth_invalid")
            continue
        save_token(value)
        return "saved"


def setup_wizard(screen: Any, colors: dict[str, int], existing: dict[str, Any], config_path: Path) -> dict[str, Any] | None:
    """Language -> token. Esc steps back; Esc on the first step cancels."""
    language = str(existing.get("language", "ru"))
    step = 0
    while True:
        t = Translator(language)
        if step == 0:
            picked = tui_choice(screen, colors, Translator("en"), f"{t('wizard_title')} · {t('choose_language')}", ["Русский", "English"], index=0 if language == "ru" else 1)
            if picked is None:
                return None
            language = ("ru", "en")[picked]
            step = 1
        else:
            result = tui_token_step(screen, colors, t, has_session())
            if result == "back":
                step = 0
                continue
            config = {
                "setup_complete": True,
                "language": language,
                "pity_cooldown_enabled": bool(existing.get("pity_cooldown_enabled", False)),
                "pity_delay": float(existing.get("pity_delay", DEFAULT_PITY_DELAY)),
            }
            save_config(config, config_path)
            return config


def run_setup(force: bool = False, config_path: Path = CONFIG_PATH) -> dict[str, Any]:
    existing = load_config(config_path)
    if existing and not force:
        return existing
    with tui_screen() as (screen, colors):
        config = setup_wizard(screen, colors, existing or {}, config_path)
    if config is None:
        if existing:
            return existing
        raise SystemExit(1)
    return config


def settings_menu(screen: Any, colors: dict[str, int], t: Translator, config: dict[str, Any], config_path: Path, auto: AutoJoin) -> tuple[Translator, bool]:
    """Modal settings screen. Returns the (possibly new) translator and whether the data fetch must restart."""
    restart = False
    index = 0
    while True:
        language = str(config.get("language", "ru"))
        items = [
            f"{t('language').capitalize()}: {'Русский' if language == 'ru' else 'English'}",
            f"{t('delay').capitalize()} ({t('seconds')}): {int(auto.pity_delay)}",
            t("change_token"),
            t("back").capitalize(),
        ]
        picked = tui_choice(screen, colors, t, t("settings").capitalize(), items, index=index)
        if picked is None or picked == 3:
            break
        index = picked
        if picked == 0:
            choice = tui_choice(screen, colors, t, t("language").capitalize(), ["Русский", "English"], index=0 if language == "ru" else 1)
            if choice is not None:
                config["language"] = ("ru", "en")[choice]
                save_config(config, config_path)
                t = Translator(config["language"])
        elif picked == 1:
            error = ""
            while True:
                value = tui_input(screen, colors, t, t("settings").capitalize(), f"{t('delay').capitalize()} ({t('seconds')})", initial=str(int(auto.pity_delay)), error=error)
                if value is None:
                    break
                if value.isdigit():
                    auto.pity_delay = float(int(value))
                    config["pity_delay"] = auto.pity_delay
                    save_config(config, config_path)
                    break
                error = t("invalid_number")
        elif picked == 2:
            if tui_token_step(screen, colors, t, True) == "saved":
                restart = True
                break
    return t, restart


roblox_client_running = plat.roblox_client_running
close_roblox_clients = plat.close_roblox_clients


def err_text(t: Translator, error: Any) -> str:
    """Translate an error that carries a translation key; pass other text through."""
    text = str(error)
    return t(text) if text in TRANSLATIONS["en"] else text


launch_sober = plat.launch_client


async def run(args: argparse.Namespace) -> int:
    config_path = Path(args.config).expanduser()
    config = run_setup(force=args.setup, config_path=config_path)
    language = str(config.get("language", "ru"))
    t = Translator(language)
    log.info("start JailSpy %s platform=%s python=%s", __version__, sys.platform, sys.version.split()[0])
    if plat.IS_WINDOWS:
        for line in plat.diagnose(__version__):
            log.info("diag: %s", line)
        log.info("diag: %s", plat.snapshot_windows_state())
    if not has_session():
        with tui_screen() as (setup_screen, setup_colors):
            token_result = tui_token_step(setup_screen, setup_colors, t, False)
        if token_result != "saved":
            log.error("exit: no session")
            print(t("login_required"), f"(log: {LOG_PATH})")
            return 2
    muffin_token = read_muffin_token()

    feed: list[Robbery] = []
    frame_seq = 0
    connected = False
    last_error: str | None = None

    os.environ.setdefault("ESCDELAY", "25")
    try:
        locale.setlocale(locale.LC_ALL, "")
    except locale.Error:
        pass
    screen = curses.initscr()
    colors: dict[str, int] = {}
    auto = AutoJoin(
        pity_enabled=bool(config.get("pity_cooldown_enabled", False)),
        pity_delay=float(config.get("pity_delay", DEFAULT_PITY_DELAY)),
    )
    telemetry = SessionTelemetry()
    selected = 0
    filter_text = ""
    message = ""
    message_until = 0.0
    prompt_mode: str | None = None
    prompt_buffer = ""
    reload_task: asyncio.Task[None] | None = None
    auto_refresh_task: asyncio.Task[None] | None = None
    auto_refresh_seq = 0
    muffin_task: asyncio.Task[None] | None = None
    restart = False

    async def fetch_muffin() -> None:
        nonlocal feed, connected, last_error, frame_seq
        try:
            data = await asyncio.to_thread(muffin_request, muffin_token)
            feed = normalize_muffin_feed(data)
            connected = True
            last_error = None
            frame_seq += 1
            log.info("muffinhook feed updated: %d active", len(feed))
        except (OSError, RuntimeError) as exc:
            connected = False
            text = str(exc)
            last_error = err_text(t, text)
            log.warning("muffinhook fetch failed: %s", exc)

    async def muffin_poller() -> None:
        while True:
            await asyncio.sleep(MUFFIN_POLL_SECONDS)
            await fetch_muffin()

    def set_message(text: str) -> None:
        nonlocal message, message_until
        message = text
        message_until = time.monotonic() + MESSAGE_DISPLAY_SECONDS

    try:
        curses.noecho()
        curses.cbreak()
        screen.keypad(True)
        screen.nodelay(True)
        _disable_mouse()
        try:
            curses.curs_set(0)
        except curses.error:
            pass
        with plat.configure_console():
            colors = _init_colors()
            render_ui(screen, colors, t, feed, 0, "", False, None, auto, telemetry, "", False)
            await fetch_muffin()
            muffin_task = asyncio.create_task(muffin_poller())
            dirty = True
            last_render = 0.0
            last_client_check = -CLIENT_CHECK_SECONDS
            client_running = False
            log.info("first fetch done: connected=%s feed=%d", connected, len(feed))

            while True:
                visible = filtered_rows(feed, filter_text)
                selected = max(0, min(selected, max(0, len(visible) - 1)))
                now = time.monotonic()
                if now - last_client_check >= CLIENT_CHECK_SECONDS:
                    new_running = await asyncio.to_thread(roblox_client_running)
                    if new_running != client_running:
                        log.info("client_running changed: %s -> %s %s", client_running, new_running, await asyncio.to_thread(plat.snapshot_windows_state) if plat.IS_WINDOWS else "")
                    client_running = new_running
                    last_client_check = now
                if message and now >= message_until:
                    message = ""
                    dirty = True
                if dirty or now - last_render >= RENDER_INTERVAL_SECONDS:
                    prompt_labels = {"filter": t("filter"), "delay": f"{t('delay')} ({t('seconds')})", "max_players": t("max_players")}
                    render_ui(screen, colors, t, feed, selected, filter_text, connected, last_error, auto, telemetry, message, client_running,
                              prompt_labels.get(prompt_mode or "", ""), prompt_buffer if prompt_mode else None,
                              t("reconnect") if reload_task is not None and not reload_task.done() else "")
                    dirty = False
                    last_render = now
                if auto.enabled:
                    if auto.process is not None:
                        exit_code = await asyncio.to_thread(auto.process.poll)
                        if exit_code is not None:
                            log.info("auto: process exited code=%s elapsed=%.1fs", exit_code, time.monotonic() - auto.started_at)
                            auto.process = None
                            if time.monotonic() - auto.started_at < EARLY_EXIT_SECONDS:
                                delay = AUTO_RETRY_SECONDS
                                auto.phase = "early_exit"
                                log.info("client closed after %.0fs (<%ds), relaunching without pity", time.monotonic() - auto.started_at, EARLY_EXIT_SECONDS)
                            else:
                                delay = auto.pity_delay if auto.pity_enabled else AUTO_RETRY_SECONDS
                                auto.phase = "process_done"
                            auto.retry_at = time.monotonic() + delay
                    elif auto_refresh_task is None and time.monotonic() >= auto.retry_at:
                        auto_refresh_seq = frame_seq
                        auto.phase = "refreshing"
                        auto_refresh_task = asyncio.create_task(fetch_muffin())
                    elif auto_refresh_task is not None and auto_refresh_task.done():
                        auto_refresh_task = None
                        candidate = latest_for_marker(feed, auto.marker, auto.filters, auto.last_job) if frame_seq != auto_refresh_seq else None
                        if candidate is None:
                            auto.phase = "no_candidate"
                            auto.retry_at = time.monotonic() + AUTO_RETRY_SECONDS
                        elif not candidate.joinable:
                            auto.phase = "no_server_id"
                            auto.retry_at = time.monotonic() + AUTO_RETRY_SECONDS
                        else:
                            try:
                                uri = await asyncio.to_thread(resolve_join_uri, candidate, muffin_token)
                                if not uri:
                                    raise RuntimeError("no_server_id")
                                auto.process = await asyncio.to_thread(launch_sober, uri, True)
                                log.info("auto: launched marker=%s job=%s launch=#%d", auto.marker, candidate.job_id, auto.launches + 1)
                                auto.current_job = candidate.job_id
                                auto.last_job = candidate.job_id
                                auto.started_at = time.monotonic()
                                auto.launches += 1
                                telemetry.launches += 1
                                telemetry.last_launch = time.time()
                                auto.phase = "waiting_process"
                                auto.last_error = ""
                            except (OSError, RuntimeError) as exc:
                                auto.last_error = str(exc)
                                auto.phase = "error"
                                auto.retry_at = time.monotonic() + AUTO_RETRY_SECONDS

                try:
                    raw_key = screen.get_wch()
                except curses.error:
                    await asyncio.sleep(INPUT_POLL_SECONDS)
                    continue
                if raw_key == getattr(curses, "KEY_MOUSE", -1):
                    continue
                if raw_key == "\x1b" and _consume_escape_sequence(screen, restore_blocking=False):
                    continue
                dirty = True

                if prompt_mode is not None:
                    if raw_key in ("\n", "\r", curses.KEY_ENTER):
                        if prompt_mode == "filter":
                            filter_text = prompt_buffer.strip()
                            selected = 0
                        elif prompt_buffer.strip().isdigit():
                            number = int(prompt_buffer.strip())
                            if prompt_mode == "delay":
                                auto.pity_delay = float(number)
                                config["pity_delay"] = auto.pity_delay
                                save_config(config, config_path)
                            elif prompt_mode == "max_players":
                                auto.filters.max_players = number
                                auto.filters.player_count = True
                        elif prompt_buffer.strip():
                            set_message(t("invalid_number"))
                        prompt_mode, prompt_buffer = None, ""
                    elif raw_key == "\x1b":
                        prompt_mode, prompt_buffer = None, ""
                    elif raw_key in ("\x7f", "\b", curses.KEY_BACKSPACE):
                        prompt_buffer = prompt_buffer[:-1]
                    elif isinstance(raw_key, str) and raw_key.isprintable() and len(prompt_buffer) < 40:
                        prompt_buffer += raw_key
                    continue

                if raw_key == curses.KEY_UP:
                    action = "up"
                elif raw_key == curses.KEY_DOWN:
                    action = "down"
                elif raw_key in ("\n", "\r", curses.KEY_ENTER):
                    action = "enter"
                elif raw_key == "\x1b":
                    action = "q"
                elif isinstance(raw_key, str):
                    action = normalize_key(raw_key)
                else:
                    action = ""

                if action == "q":
                    break
                if action in ("up", "k"):
                    selected = max(0, selected - 1)
                elif action in ("down", "j"):
                    selected = min(max(0, len(visible) - 1), selected + 1)
                elif action == "/":
                    prompt_mode, prompt_buffer = "filter", filter_text
                elif action == "c":
                    filter_text = ""
                    selected = 0
                elif action == "r":
                    if reload_task is None or reload_task.done():
                        reload_task = asyncio.create_task(fetch_muffin())
                elif action == "a":
                    if auto.enabled:
                        if auto_refresh_task is not None:
                            auto_refresh_task.cancel()
                            auto_refresh_task = None
                        auto.stop()
                        set_message(t("auto_disabled"))
                    elif visible:
                        auto.enabled = True
                        auto.marker = visible[selected].marker
                        auto.last_job = ""
                        auto.phase = "refreshing"
                        auto.last_error = ""
                        auto.retry_at = 0.0
                        set_message(t("auto_enabled", marker=auto.marker))
                    else:
                        set_message(t("no_selection"))
                elif action == "f":
                    auto.filters.skip_full = not auto.filters.skip_full
                elif action == "o":
                    auto.filters.only_open = not auto.filters.only_open
                elif action == "n":
                    if auto.filters.player_count:
                        auto.filters.player_count = False
                    else:
                        prompt_mode, prompt_buffer = "max_players", str(auto.filters.max_players)
                elif action == "s":
                    screen.nodelay(False)
                    t, restart = settings_menu(screen, colors, t, config, config_path, auto)
                    screen.nodelay(True)
                    language = t.language
                    dirty = True
                    if restart:
                        break
                elif action == "p":
                    auto.pity_enabled = not auto.pity_enabled
                    config["pity_cooldown_enabled"] = auto.pity_enabled
                    save_config(config, config_path)
                elif action == "enter":
                    if visible:
                        row = visible[selected]
                        if row.joinable:
                            try:
                                uri = await asyncio.to_thread(resolve_join_uri, row, muffin_token)
                                if not uri:
                                    raise RuntimeError("no_server_id")
                                await asyncio.to_thread(launch_sober, uri)
                                log.info("manual: launched name=%s job=%s", row.name, row.job_id)
                                telemetry.launches += 1
                                telemetry.last_launch = time.time()
                                set_message(t("launch_sent", name=row.name))
                            except (OSError, RuntimeError) as exc:
                                set_message(err_text(t, exc))
                        else:
                            set_message(t("no_server_id"))
    finally:
        for task in (reload_task, auto_refresh_task, muffin_task):
            if task is not None:
                task.cancel()
        auto.stop()
        try:
            curses.nocbreak()
            screen.keypad(False)
            curses.echo()
            curses.endwin()
        except curses.error:
            pass
    return RESTART_EXIT_CODE if restart else 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="JailSpy server tracker TUI")
    parser.add_argument("--version", action="version", version=f"JailSpy {__version__}")
    parser.add_argument("--setup", action="store_true", help="re-run the setup wizard")
    parser.add_argument("--diagnose", action="store_true", help="print link handlers and Roblox processes (for bug reports) and exit")
    parser.add_argument("--config", default=str(CONFIG_PATH), help="path to the config file")
    return parser.parse_args()


if __name__ == "__main__":
    arguments = parse_args()
    if arguments.diagnose:
        print("\n".join(plat.diagnose(__version__)))
        raise SystemExit(0)
    if curses is None:
        print(Translator("en")("curses_missing"), file=sys.stderr)
        raise SystemExit(1)
    setup_logging()
    try:
        code = asyncio.run(run(arguments))
        while code == RESTART_EXIT_CODE:
            arguments.setup = False
            code = asyncio.run(run(arguments))
        log.info("exit code=%s", code)
        raise SystemExit(code)
    except KeyboardInterrupt:
        raise SystemExit(130)
    except SystemExit:
        raise
    except Exception:
        log.exception("fatal error")
        import traceback

        traceback.print_exc()
        print(f"\nLog: {LOG_PATH}", file=sys.stderr)
        raise SystemExit(1)
