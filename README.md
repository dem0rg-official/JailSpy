# JailSpy

**Server Tracker for Your Grind**

JailSpy is a terminal (TUI) tracker for active Roblox Jailbreak robberies. It reads the live feed from [MuffinHook](https://www.muffinhook.site), shows the servers in a table, and can join them through Sober or `xdg-open`. An optional auto-join loop keeps relaunching the client on fresh servers.

Current version: **0.3.2b** (beta) (`./Linux.sh --version`). Interface languages: English and Russian, changed in the settings menu (`S`).

## Requirements

- Python 3.10+ (installed automatically on first run via `winget` on Windows or system package manager on Linux if missing)
- **Linux:** standard library only, nothing to install. Flatpak `org.vinegarhq.Sober` for auto-join (offered automatically on first run; manual join can fall back to `xdg-open`).
- **Windows (experimental):** the Roblox client with the `roblox://` link handler registered (official client or Bloxstrap). `Windows.bat` automatically creates a local `.venv` and installs `windows-curses` from `requirements.txt` on first run.
- A [muffinhook.site](https://www.muffinhook.site) account (Discord sign-in)

## Quick start

```bash
git clone https://github.com/dem0rg-official/JailSpy.git
cd JailSpy
chmod +x Linux.sh
./Linux.sh
```

On Windows, double-click `Windows.bat` or run it from `cmd`.

On first run a full-screen setup wizard (arrows or digits to pick, `Enter` to confirm, `Esc` to go back) asks for:

1. interface language (EN / RU);
2. your MuffinHook token (see below);
3. the dashboard starts.

Re-run the wizard with `./Linux.sh --setup` (`Windows.bat --setup` on Windows); your pity settings are kept.

## How it works

1. JailSpy polls `https://api.muffinhook.site/export/servers` every 5 seconds over HTTPS, using your token.
2. Each open or in-progress robbery on a server becomes one table row: status, time the server last reported (`hh:mm:ss`), full server ID, total / criminal / cop counts, and a "full" flag.
3. The real Roblox job ID is requested only when you join. Joining builds a deep link such as `roblox://experiences/start?placeId=606849621&gameInstanceId=<job-id>` and starts it with `flatpak run org.vinegarhq.Sober <uri>`.

A server counts as full when `criminals >= min(18, 4 * (cops + 1))`. If the feed has no team counts, the flag is shown as unknown/No.

## Authentication (token)

JailSpy never reads your browser profile. You paste the token yourself:

1. Sign in with Discord at muffinhook.site in your browser.
2. Open DevTools (F12) → Application / Storage → Local Storage → `https://www.muffinhook.site`.
3. Copy the value of `muffin_auth_token`.
4. Paste it into JailSpy when asked. Input is hidden.

The token is stored in `~/.local/share/jailspy/muffinhook-token` (mode `600`) and sent only to `api.muffinhook.site`. Settings are stored in `~/.config/jailspy/config.json`. On Windows both files are in `%APPDATA%\JailSpy`, protected by your user profile permissions only. They live outside the project folder. Never publish or share them; anyone with the token can act as your account. To replace the token, use `S` → Change token, or run the launcher with `--setup`.

## Auto-join

```text
pick a robbery → refresh the list → choose the newest matching server
→ close a running Roblox client → launch via Sober
→ wait for the process to exit → wait → repeat
```

- The server list is refreshed right before every launch.
- **The server from the previous launch is skipped**, so you are not sent to the same server twice in a row. This applies whether the client closed early or late. Selecting a different robbery with `A` resets it. If no other server is available, the loop waits and retries every 5 seconds.
- Default wait between launches: 5 seconds. With Pity cooldown on: the configured delay (default 210 s), which avoids resetting pity when the same store is robbed again within five minutes.
- If the client exits less than 60 seconds after launch (crash or failed join), it is relaunched after 5 seconds without the pity delay. This is built in and not configurable.
- The AUTO line shows a countdown to the next launch.
- Filters work independently: skip full servers, open only, max players.

## Windows notes

The Windows port is new and has not been tested on a real machine yet. It differs from Linux in three places, all in `jailspy_platform.py`:

- A join opens the `roblox://` link through the system handler (`os.startfile`). Roblox shows its usual "open this app" prompt if your browser or Windows asks for it.
- Roblox processes are found with `tasklist` and closed with `taskkill` (`RobloxPlayerBeta.exe`).
- Because the Roblox launcher hands over to the game and exits, auto-join watches for `RobloxPlayerBeta.exe` instead of a child process. If the client does not appear within 45 seconds, JailSpy treats it as a failed launch and retries.

The official Roblox client and Bloxstrap are the targets (untested so far; forks that keep the `RobloxPlayerBeta.exe` name should behave the same). A join goes through whichever program owns the `roblox://` link on your system. JailSpy only watches and closes `RobloxPlayerBeta.exe`, never the bootstrapper.

If something does not work, run `Windows.bat --diagnose` and send the output. It shows which program owns the `roblox://` and `roblox-player://` links and which Roblox or Bloxstrap processes are running. Run it once with no game open and once while a game is open.

## Hotkeys

Hotkeys are shown in `[ ]` in the UI and also work on the Russian keyboard layout.

| Key | Action |
| --- | --- |
| `↑` / `↓`, `J` / `K` | Select a robbery |
| `Enter` | Join the selected server once |
| `A` | Toggle auto-join for the selected robbery |
| `/` | Text filter by robbery name/type |
| `C` | Clear the text filter |
| `F` | Auto-join: skip full servers |
| `O` | Auto-join: only open robberies |
| `N` | Auto-join: max player count (asks for the limit; press again to turn off) |
| `P` | Toggle Pity cooldown |
| `S` | Open the settings menu: language, pity delay, change token |
| `R` | Refresh the feed now |
| `Q` / `Esc` | Quit |

Enabled toggles are highlighted in green.

## Settings menu

`S` opens a full-screen menu in the same style as the dashboard (arrows or digits to pick, `Enter` to confirm, `Esc` to go back). It changes the language, the pity delay (seconds), and the token. Language and delay apply immediately. Changing the token restarts the data connection automatically.

## Status panel

Shows whether the Roblox client is running, launches this session, time of the last launch, Pity cooldown state, and the current auto-join phase. Counters live in memory and reset when you quit.

## Logs

`~/.local/share/jailspy/jailspy.log`. Check the end of this file if the app exits unexpectedly.

## Tests

```bash
python3 -m pip install pytest   # once, if you do not have it
python3 -m pytest -q
```

## Notes

- JailSpy uses only your own MuffinHook token and does not bypass authorization.
- Closing the running Roblox client is required to switch servers. Don't run unrelated Roblox sessions while auto-join is on.
- The feed schema comes from MuffinHook's web client and may need updates if the service changes its API.
