import sys
sys.path.insert(0, '.')

import tracker


def server(job, robberies, crim=None, police=None, ts='2026-11-22T12:34:56Z', sid=None):
    info = {'JobID': job}
    if crim is not None:
        info['CrimCount'] = crim
    if police is not None:
        info['PoliceCount'] = police
    return {
        '_id': sid or 'id-' + job, 'lastUpdated': ts, 'ServerInfo': info,
        'RobberyData': {rid: {'Descs': {'Status': status}} for rid, status in robberies.items()},
    }


def test_join_uri_is_escaped():
    rows = tracker.normalize_muffin_feed([server('abc/123', {'3': 'Open'}, 1, 1)])
    assert len(rows) == 1
    assert rows[0].status == 'Open'
    assert rows[0].players == '2'
    assert rows[0].join_uri.endswith('gameInstanceId=abc%2F123')


def test_closed_robberies_and_servers_without_job_are_skipped():
    data = {'servers': [
        server('job', {'1': 'Open', '3': 'Closed'}),
        {'_id': 'x', 'ServerInfo': {}, 'RobberyData': {'1': {'Descs': {'Status': 'Open'}}}},
    ]}
    rows = tracker.normalize_muffin_feed(data)
    assert [(r.name, r.job_id) for r in rows] == [('Rising Bank', 'job')]


def test_latest_server_is_selected_for_auto_join():
    rows = tracker.normalize_muffin_feed([
        server('old', {'1': 'Open'}, ts='2026-11-20T10:00:00Z'),
        server('new', {'1': 'In Robbery'}, ts='2026-11-20T10:01:00Z'),
    ])
    assert tracker.latest_for_marker(rows, 'Rising Bank').job_id == 'new'
    assert tracker.latest_for_marker(rows, 'Museum') is None


def test_server_columns_and_full_rules():
    rows = tracker.normalize_muffin_feed([
        server('full', {'3': 'Open'}, 16, 3),
        server('open', {'1': 'Open'}, 3, 1, ts='2026-11-22T12:35:00Z'),
    ])
    assert rows[0].opening_time == '12:34:56'
    assert rows[0].total_players == 19
    assert rows[0].criminals == 16
    assert rows[0].cops == 3
    assert rows[0].server_full is True
    assert rows[1].server_full is False


def test_join_filters_and_translations():
    rows = tracker.normalize_muffin_feed([
        server('full', {'1': 'Open'}, 16, 0, ts='2026-11-22T12:00:00Z'),
        server('ready', {'1': 'In Robbery'}, 4, 1, ts='2026-11-22T12:01:00Z'),
    ])
    filters = tracker.JoinFilters(skip_full=True, only_open=True)
    assert tracker.latest_for_marker(rows, 'Rising Bank', filters) is None
    filters.only_open = False
    assert tracker.latest_for_marker(rows, 'Rising Bank', filters).job_id == 'ready'
    assert tracker.Translator('en')('status_active') == 'Active'
    assert tracker.Translator('ru')('status_active') == 'Активно'


def test_iso_timestamps_are_sorted_chronologically():
    rows = tracker.normalize_muffin_feed([
        server('old', {'1': 'Open'}, ts='2026-11-22T10:00:00Z'),
        server('same', {'1': 'Open'}, ts='2026-11-22T11:00:00+01:00'),
        server('new', {'1': 'Open'}, ts='2026-11-22T10:01:00Z'),
    ])
    assert tracker.latest_for_marker(rows, 'Rising Bank').job_id == 'new'


def test_russian_layout_maps_to_hotkeys():
    assert tracker.normalize_key("й") == "q"
    assert tracker.normalize_key("ф") == "a"
    assert tracker.normalize_key("в") == "d"
    assert tracker.normalize_key("а") == "f"
    assert tracker.normalize_key("о") == "j"
    assert tracker.normalize_key("щ") == "o"
    assert tracker.normalize_key("т") == "n"
    assert tracker.normalize_key("з") == "p"
    assert tracker.normalize_key("с") == "c"
    assert tracker.normalize_key("к") == "r"
    assert tracker.normalize_key("D") == "d"


def test_latest_for_marker_skips_last_job():
    import tracker
    def row(job, ts):
        return tracker.Robbery("n", "m", "Open", 1, "", job, "", 10, 1, 1, "", False, ts, {})
    rows = [row("a", "2026-01-01T00:00:02Z"), row("b", "2026-01-01T00:00:01Z")]
    assert tracker.latest_for_marker(rows, "m").job_id == "a"
    assert tracker.latest_for_marker(rows, "m", exclude_job="a").job_id == "b"
    assert tracker.latest_for_marker(rows[:1], "m", exclude_job="a") is None


def test_normalize_muffin_feed():
    import tracker
    data = [
        {"_id": "s1", "lastUpdated": "2026-01-01T10:20:30Z",
         "ServerInfo": {"JobID": "job-1", "CrimCount": 3, "PoliceCount": 2},
         "RegionData": {"geolocation": {"city": "Paris", "country": "France"}},
         "RobberyData": {"2": {"Descs": {"Status": "Open!"}}, "3": {"Descs": {"Status": "In Robbery"}}, "4": {"Descs": {"Status": "Closed"}}}},
        {"_id": "s2", "ServerInfo": {}, "RobberyData": {"1": {"Descs": {"Status": "Open"}}}},
    ]
    rows = tracker.normalize_muffin_feed({"servers": data})
    assert [(r.name, r.status_code) for r in rows] == [("Jewelry Store", 1), ("Museum", 2)]
    assert rows[0].job_id == "job-1" and rows[0].source_id == "s1"
    assert rows[0].total_players == 5 and rows[0].region == "Paris, France"
    assert rows[0].opening_time == "10:20:30" and rows[0].joinable


def test_table_keeps_full_server_id_and_has_no_region():
    t = tracker.Translator("en")
    columns = tracker._table_columns(t, 130)
    titles = [title for title, _ in columns]
    assert "Region" not in titles
    assert dict(columns)["Server"] >= 36


def test_english_ui_has_no_cyrillic():
    import re
    t = tracker.Translator("en")
    for key in tracker.TRANSLATIONS["en"]:
        if key in ("russian", "choose_language", "wizard_title"):
            continue
        assert not re.search("[А-Яа-я]", t(key) if "{" not in tracker.TRANSLATIONS["en"][key] else tracker.TRANSLATIONS["en"][key]), key
    assert tracker._muffin_status("Open!")[0] == "Open"


def test_app_dirs_per_platform():
    from pathlib import Path
    import jailspy_platform as plat
    data, config = plat.app_dirs("linux", {}, Path("/home/u"))
    assert data == Path("/home/u/.local/share/jailspy") and config == Path("/home/u/.config/jailspy")
    data, config = plat.app_dirs("win32", {"APPDATA": "/appdata"}, Path("/home/u"))
    assert data == config == Path("/appdata/JailSpy")
    data, _ = plat.app_dirs("win32", {}, Path("/home/u"))
    assert data == Path("/home/u/AppData/Roaming/JailSpy")


def test_parse_ps_and_tasklist():
    import jailspy_platform as plat
    ps = "  100 sober\n  200 bash\n  300 RobloxPlayerBeta\n  400 sober\n"
    assert plat.parse_ps(ps, own_pid=400) == [(100, "sober"), (300, "RobloxPlayerBeta")]
    tasklist = '"System Idle Process","0","Services","0","8 K"\n"RobloxPlayerBeta.exe","4242","Console","1","300,000 K"\n"chrome.exe","7","Console","1","1 K"\n'
    assert plat.parse_tasklist(tasklist) == [(4242, "RobloxPlayerBeta.exe")]
    assert plat.parse_tasklist("INFO: No tasks are running which match the specified criteria.\n") == []


def test_windows_watcher_follows_client_lifecycle():
    import jailspy_platform as plat
    now = [0.0]
    procs: list = []
    watcher = plat.WindowsClientWatcher(lambda: list(procs), lambda: now[0])
    assert watcher.poll() is None                 # starting
    now[0] = 10; procs.append((1, "RobloxPlayerBeta.exe"))
    assert watcher.poll() is None                 # running
    now[0] = 20; procs.clear()
    assert watcher.poll() is None                 # first miss starts grace timer
    now[0] = 20 + plat.WINDOWS_MISSING_GRACE_SECONDS
    assert watcher.poll() == 0                    # confirmed closed
    now[0] = 40; procs.append((2, "x"))
    assert watcher.poll() == 0                    # stays finished


def test_windows_watcher_gives_up_if_client_never_appears():
    import jailspy_platform as plat
    now = [0.0]
    watcher = plat.WindowsClientWatcher(lambda: [], lambda: now[0])
    assert watcher.poll() is None
    now[0] = plat.WINDOWS_START_GRACE_SECONDS + 5
    assert watcher.poll() == 1


def test_launcher_name_in_messages():
    import jailspy_platform as plat
    assert plat.LAUNCHER in tracker.Translator("en")("login_required")


def test_classify_handler():
    import jailspy_platform as plat
    assert plat.classify_handler(None) == "not registered"
    assert plat.classify_handler(r'"C:\Users\u\AppData\Local\Bloxstrap\Bloxstrap.exe" "%1"') == "bloxstrap"
    assert plat.classify_handler(r'"C:\Users\u\AppData\Local\Roblox\Versions\v\RobloxPlayerBeta.exe" "%1"') == "roblox"
    assert plat.classify_handler(r'"C:\tools\x.exe" "%1"') == "unknown"


def test_parse_tasklist_names_finds_bootstrapper_and_game():
    import jailspy_platform as plat
    out = '"Bloxstrap.exe","10","Console","1","1 K"\n"RobloxPlayerBeta.exe","11","Console","1","1 K"\n"chrome.exe","12","Console","1","1 K"\n'
    assert plat.parse_tasklist_names(out) == [(10, "Bloxstrap.exe"), (11, "RobloxPlayerBeta.exe")]


def test_windows_watcher_ignores_lingering_old_pid():
    import jailspy_platform as plat
    now = [0.0]
    procs = [(99, "RobloxPlayerBeta.exe")]
    watcher = plat.WindowsClientWatcher(lambda: list(procs), lambda: now[0], ignore_pids=frozenset({99}))
    assert watcher.poll() is None and watcher.returncode is None   # old pid ignored
    now[0] = 5; procs.clear()
    assert watcher.poll() is None and watcher.returncode is None   # old pid exited, still waiting for new one
    now[0] = 10; procs.append((100, "RobloxPlayerBeta.exe"))
    assert watcher.poll() is None and watcher.returncode is None   # new pid seen
    now[0] = 15; procs.clear()
    assert watcher.poll() is None and watcher.returncode is None   # debounce grace
    now[0] = 15 + plat.WINDOWS_MISSING_GRACE_SECONDS
    assert watcher.poll() == 0 and watcher.returncode == 0         # new pid exited


def test_run_quiet_handles_non_utf8_output():
    import jailspy_platform as plat
    # Simulate CP866 Russian Windows tasklist bytes under UTF-8 decoding
    out = plat._run_quiet([sys.executable, "-c", 'import sys; sys.stdout.buffer.write(b\'"RobloxPlayerBeta.exe","4242","\\x8a\\xae\\xad\\xe1\\xae\\xab\\xec","1","300 \\x8a\\x81"\\r\\n\')'])
    assert plat.parse_tasklist(out) == [(4242, "RobloxPlayerBeta.exe")]


def test_muffin_request_wraps_http_exception(monkeypatch):
    import http.client
    import urllib.request
    import pytest

    def broken_urlopen(*args, **kwargs):
        raise http.client.RemoteDisconnected("closed")

    monkeypatch.setattr(urllib.request, "urlopen", broken_urlopen)
    with pytest.raises(RuntimeError, match="MuffinHook HTTP error"):
        tracker.muffin_request("tok")


def test_clip_width_one():
    assert tracker._clip("hello", 1) == "…"
    assert tracker._clip("a", 1) == "a"


def test_normalize_muffin_feed_new_robberies_schema():
    data = [{
        "_id": "srv-1",
        "jobId": "job-new-1",
        "lastUpdated": "2026-12-17T07:47:48.229Z",
        "ServerInfo": {"CrimCount": 2, "PoliceCount": 1},
        "Robberies": {
            "1": {"id": 1, "status": "Open"},
            "2": {"id": 2, "status": "In Robbery"},
            "3": {"id": 3, "status": "Closed"},
        },
    }]
    rows = tracker.normalize_muffin_feed(data)
    assert [(r.name, r.status_code, r.job_id, r.total_players) for r in rows] == [
        ("Rising Bank", 1, "job-new-1", 3),
        ("Jewelry Store", 2, "job-new-1", 3),
    ]


def test_windows_active_processes_filter_tray_only(monkeypatch):
    import jailspy_platform as plat
    monkeypatch.setattr(plat, "IS_WINDOWS", True)
    procs = [(100, "RobloxPlayerBeta.exe"), (200, "RobloxPlayerBeta.exe")]
    assert plat.list_active_roblox_processes(lambda: procs, lambda: {200}) == [(200, "RobloxPlayerBeta.exe")]
    assert plat.list_active_roblox_processes(lambda: procs, lambda: set()) == []


def test_windows_watcher_calls_on_exit_for_tray_cleanup():
    import jailspy_platform as plat
    now = [0.0]
    procs = [(10, "RobloxPlayerBeta.exe")]
    cleaned = []
    watcher = plat.WindowsClientWatcher(lambda: list(procs), lambda: now[0], on_exit=lambda: cleaned.append(True))
    assert watcher.poll() is None
    now[0] = 5; procs.clear()
    assert watcher.poll() is None and cleaned == []
    now[0] = 5 + plat.WINDOWS_MISSING_GRACE_SECONDS
    assert watcher.poll() == 0
    assert cleaned == [True]


def test_windows_watcher_survives_transient_miss_and_timeout():
    import jailspy_platform as plat
    now = [0.0]
    state: list = [[(10, "RobloxPlayerBeta.exe")]]
    cleaned = []
    watcher = plat.WindowsClientWatcher(lambda: state[0], lambda: now[0], on_exit=lambda: cleaned.append(True))
    assert watcher.poll() is None
    # Transient tasklist timeout (None) must not kill or exit
    now[0] = 5; state[0] = None
    assert watcher.poll() is None
    # Brief window recreation/teleport (< missing_grace) must not kill or exit
    now[0] = 10; state[0] = []
    assert watcher.poll() is None
    now[0] = 13; state[0] = [(10, "RobloxPlayerBeta.exe")]
    assert watcher.poll() is None
    assert cleaned == [] and watcher.returncode is None


def test_consume_escape_sequence_distinguishes_mouse_from_esc():
    import curses

    class FakeScreen:
        def __init__(self, keys):
            self.keys = list(keys)
            self.nodelay_calls = []

        def nodelay(self, flag):
            self.nodelay_calls.append(flag)

        def get_wch(self):
            if not self.keys:
                raise curses.error("no input")
            return self.keys.pop(0)

    # Standalone Esc -> False
    s_esc = FakeScreen([])
    assert tracker._consume_escape_sequence(s_esc, restore_blocking=True) is False
    assert s_esc.nodelay_calls == [True, False]

    # Mouse / CSI sequence after \x1b -> True and fully drained
    s_mouse = FakeScreen(list("[<0;12;5M"))
    assert tracker._consume_escape_sequence(s_mouse, restore_blocking=False) is True
    assert s_mouse.keys == []
