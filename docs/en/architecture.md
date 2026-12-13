# Architecture

[README](../../README.md) · **English** · [Español](../es/arquitectura.md) · [Français](../fr/architecture.md) · [Deutsch](../de/architektur.md)

Which piece does what and how they talk to each other. For install and configuration, see the
[project README](../../README.md); for the why behind each decision, the [build log](build-log.md).

<p align="center">
  <img src="../assets/architecture.svg" alt="Tablet, USB tunnel, Rust server and local integrations" width="100%">
</p>

## Overview

```
┌──────────── Tablet (Android) ────────────┐          ┌──────────────────── PC (Windows) ─────────────────────┐
│ SlabDeck app (MainActivity)              │          │ slabdeck.exe  (Rust, 127.0.0.1:8765)                  │
│  └─ full-screen WebView                  │  USB     │  ├─ HTTP server (tiny_http)  ← routes, see below      │
│      └─ loads http://127.0.0.1:8765/     │ ───────► │  ├─ tunnel thread:  adb reverse every 3 s             │
│         (web/index.html, served by PC)   │  adb     │  ├─ session thread: lock/sleep → tablet screen        │
│  └─ "Deck" JS bridge (sleep, vibrate)    │ reverse  │  ├─ load thread:    CPU/RAM every 2 s                 │
│  └─ DeckAdmin: device owner, kiosk       │          │  ├─ battery thread: Bluetooth every 60 s              │
└──────────────────────────────────────────┘          │  └─ LoL / Discord threads as needed                   │
                                                      └───────────────────────────────────────────────────────┘
        Other clients on the PC: Claude Code / Codex / OpenCode / curl ──► POST /notify
                                 slabdeck.exe edit (wry + WebView2)     ──► /editor, /config
```

Key ideas:

- **The PC rules, the tablet draws.** The Android app is just a WebView; the whole UI (`web/*.html`) is baked into
  `slabdeck.exe` with `include_str!`. Changing the design or the keys never requires reinstalling the app.
- **USB only.** `slabdeck.exe` listens on `127.0.0.1`. `adb reverse tcp:8765 tcp:8765` makes the tablet's
  `127.0.0.1:8765` reach the PC's. Nothing is opened to the network.
- **Pushed state.** The tablet keeps one `GET /events` connection open (Server-Sent Events) and the server sends the
  `/state` JSON whenever it changes; the tablet repaints only what changed. No state on the tablet: if the cable
  drops, the browser reconnects by itself and everything is the same when it's back.
- **`deck.json` is the source of truth.** It's re-read on every state check, so editing it (by hand or with the editor)
  shows up immediately.

## Flow of a key press

1. You tap a key → `web/index.html` sinks it instantly and sends `POST /press/<page>/<key>[/<key>…]`
   (folders add indices).
2. `main.rs` (`button_steps`) looks up that key in `deck.json` and takes its `do` list. **It never runs text sent by
   the tablet**, only indices.
3. `run_steps` runs each step in order on another thread (`key` → `keybd_event`, `open`/`cmd` → `cmd /C`, `adb`,
   `wait`, `notify`, `toast`, `focus`, `toggle`, `discord`). Discord-only keys run inside the request itself so
   the icon changes without waiting.
4. The tablet reads `/state` once the press is answered (and `/events` pushes any later change).

Keys with `"view"` instead of `"do"` don't touch the PC: the tablet opens another screen (`/mixer/ui`, `/lol/ui`…).

## Rust modules (`src/`)

| File | What it does |
|---|---|
| `main.rs` | Startup, HTTP routes, shared state (`Shared`: alerts, toggles, focus, load). Reads `deck.json`, runs steps, presses keys with `keybd_event`, launches `adb` and `cmd` without a window. Holds the `session` submodule (hidden window that receives Windows lock/sleep/shutdown) and `load` (CPU/RAM). `slabdeck.exe notify <Name>` command for AI alerts. |
| `battery.rs` | Battery of connected Bluetooth devices (Classic via `DEVPKEY_Bluetooth_Battery`, LE via GATT). |
| `editor.rs` | `slabdeck.exe edit`: opens `web/editor.html` in its own window (`wry` + `tao`, WebView2; falls back to a browser `--app` window); `GET/PUT /config` validates and saves `deck.json` (backup in `.bak`); `POST /hour12` saves the clock's 24H/12H choice the same way. |
| `mixer.rs` | WASAPI volume mixer: master and one per app (grouped by `.exe`). |
| `radios.rs` | Bluetooth and Wi-Fi on/off (WinRT `Windows.Devices.Radios`) and connecting paired Bluetooth devices. |
| `discord.rs` | Discord local RPC (`\\.\pipe\discord-ipc-N`): mute, deafen, leave; live state. Credentials in `discord.json`, token in `discord-token.json`. |
| `lol.rs` | League of Legends screen: Live Client Data API (`127.0.0.1:2999`, via `curl.exe -k`), imported build from `ItemSets.json` (any app), learned skill order (`lol-skills.json`), Data Dragon cache in `lol-cache/`. |
| `ghub.rs` | Logitech G HUB over its local websocket (`ws://127.0.0.1:9010`): DPI, polling rate and brightness. |
| `i18n.rs` | Interface language: reads `lang` from `deck.json` (or follows Windows), serves `/i18n.js` and translates messages built in Rust. Dictionaries live in `i18n/<code>.json`, keyed like `"mixer.title"`; a key missing in a language falls back to Spanish (`es.json`, the complete one), then to the key itself. |

## HTTP routes

| Route | Module | What it does |
|---|---|---|
| `GET /` | `main` | Tablet UI (`web/index.html`). |
| `GET /state` | `main` | Pages, alerts, focus, CPU/RAM, batteries, `lol` active. |
| `GET /events` | `main` | The same JSON, pushed whenever it changes (Server-Sent Events); what the tablet uses. |
| `POST /notify` | `main` | Full-screen alert (text or `{"text"}`; `?from=ai` for AI alerts). |
| `POST /press/<p>/<b>/…` | `main` | Runs a key's steps. |
| `GET /editor`, `GET/PUT /config` | `editor` | Desktop editor and configuration. |
| `POST /hour12?on=1\|0` | `editor` | The clock's 24H/12H switch: saves `"hour12"` in `deck.json`. |
| `GET /weather` | `main` | Open-Meteo forecast for `location` (now, 48 h hourly, 2 days), fetched by the PC. |
| `GET /fonts/martian-mono.woff2` | `main` | The clock digits' font (embedded). |
| `GET/POST /mixer`, `GET /mixer/ui` | `mixer` | Mixer. |
| `GET/POST /radios`, `/radios/bt`, `GET /radios/ui` | `radios` | Bluetooth / Wi-Fi. |
| `GET/POST /ghub`, `GET /ghub/ui` | `ghub` | G HUB. |
| `GET /lol`, `/lol/ui`, `/lol/dd/<path>` | `lol` | LoL and its icons. |
| `GET /i18n.js` | `i18n` | Dictionary and helper for the active language. |

**Security:** any request that isn't a `GET` with a foreign `Origin` gets 403, so a website open in the browser
can't press keys. The tablet sends its own `Origin`; `curl` and `slabdeck.exe notify` send none. `PUT /config` and
`POST /hour12`, which write `deck.json`, also require the `Host` to be `127.0.0.1:8765` (no DNS rebinding).

## Background threads

| Thread | Every | What it does |
|---|---|---|
| USB tunnel | 3 s | `adb reverse`; if the tablet reappears with the PC unlocked, wakes its screen. |
| Session | events | Lock/sleep/shutdown → `KEYCODE_SLEEP`; unlock/resume → `KEYCODE_WAKEUP` (`lock_sync` toggle). |
| Load | 2 s | CPU (`GetSystemTimes`) and RAM (`GlobalMemoryStatusEx`). |
| Batteries | 60 s | Reads `battery.rs`. |
| LoL | 1 s in game | Polls the Live Client API; with no game, one connection attempt every 3 s. |
| Focus | 1 per session | Countdown and alert when done. |

## Web UI (`web/`)

All ES5 and old CSS because the tablet's WebView is Chrome 79. No libraries or downloads: icons are SVG inside
`index.html` (`var ICONS = {…};`, a format the editor reads with a regex), and the clock digits use a 7 KB subset of
Martian Mono (`web/fonts/`, SIL OFL 1.1) embedded in the binary.

| File | Shown on | What it is |
|---|---|---|
| `index.html` | Tablet | Panel: swipeable pages, keys, folders, clock, alerts, CPU/RAM, batteries. |
| `mixer.html` | Tablet | Volume mixer. |
| `radios.html` | Tablet | Bluetooth and Wi-Fi. |
| `lol.html` | Tablet | League of Legends screen (opens by itself when a game starts). |
| `ghub.html` | Tablet | Logitech mouse and lights. |
| `i18n.js` | All pages | Translates static text and attributes in place; scripts use `t("key", …)`. |
| `editor.html` | PC | Stream Deck-style key editor. |

## Android app (`android/`)

- `MainActivity.java`: full-screen WebView (`IMMERSIVE_STICKY`), a normal app by default; the `.Home` activity-alias
  (disabled in the manifest, enabled by `setup.ps1`) makes it the home screen. Back leaves the app unless it is home;
  screen always on; if the
  PC doesn't answer, a "Waiting for the PC…" page and a retry every 3 s. `Deck` JS bridge (`Deck.sleep()` →
  `lockNow()` if the PC is gone for 60 s). `onResume` calls `window.onWake()`.
- `DeckAdmin.java` + `res/xml/device_admin.xml`: device admin / owner for kiosk mode (`startLockTask`, no status bar
  or lock screen) and `force-lock`.
- Built without Gradle by `scripts/build-apk.ps1` (aapt2 → javac → d8 → zipalign → apksigner).

## Scripts (`scripts/`)

| Script | What it does |
|---|---|
| `build-apk.ps1` | Builds `build/slabdeck.apk` without Gradle. |
| `setup.ps1` | Once: removes the apps in `packages.txt`, installs the app, makes it home and device owner (kiosk). |
| `restore.ps1` | Undoes `setup.ps1`. |
| `packages.txt` | Packages to remove (made for the reference tablet). |
| `install-autostart.ps1` | Copies `slabdeck.exe` to `%LOCALAPPDATA%\Programs\slabdeck` and starts it hidden at sign-in. |
| `install-ai-alerts.ps1` | Configures Claude Code, Codex and OpenCode to alert when they finish. |

## Data files (in the deck folder, gitignored)

| File | What it stores |
|---|---|
| `deck.json` | Your pages and keys (falls back to `deck.example.json`). `deck.json.bak` = editor's previous copy. |
| `discord.json` / `discord-token.json` | Your Discord app credentials and its token. |
| `lol-skills.json` | Learned skill order per champion. |
| `lol-cache/` | Downloaded Data Dragon icons and data. |

## Dependencies

`tiny_http` (server), `serde_json`, `tungstenite` (G HUB websocket, no TLS) and, Windows only, `windows`
(Microsoft's WinRT/Win32). HTTPS to LoL goes through Windows' `curl.exe` instead of a TLS crate.

## Deliberate constraints

- **Windows-only server.** The PC side uses `keybd_event`, WASAPI, WinRT radios and WTS session notifications.
- **UI from the Chrome 79 era.** The reference WebView is Chrome 79 on a MediaTek MT6735M. The UI uses ES5, avoids
  `inset`, flex `gap` and `aspect-ratio`, and only animates `transform`/`opacity`.
- **Push over Server-Sent Events, not polling.** On the reference tablet every new request costs ~25 ms of main
  thread, so polling `/state` every 1.5 s showed up as hitches. `EventSource` reconnects by itself after suspend
  or a server restart; the server re-reads the state every 200 ms per open tablet.
- **The tunnel is polled.** `adb reverse` is redone every 3 seconds with one short `adb` process per cycle: simple
  and robust for a single tablet.
- **Undocumented local APIs.** Discord's RPC and the G HUB websocket are not public contracts and can change.
- **Everything local.** The only network calls are Open-Meteo (weather, from the PC) and Data Dragon (icons,
  from the PC).

## Build and check

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

Some tests need real hardware and are marked `#[ignore]`:

```powershell
cargo test lol -- --ignored --nocapture
cargo test radios -- --ignored --nocapture
```

The release profile is optimised for size (`opt-level = "s"`, symbols stripped). Pages are embedded with
`include_str!`, so the server must be rebuilt after touching `web/`.

## Known limits

- The tablet must stay plugged in over USB for the tunnel (unless you build your own Wi-Fi path).
- The tablet needs no Wi-Fi: even the weather is fetched by the PC.
- Discord voice control only works for the app owner and up to 50 testers.
- League data only exists during a match; outside one the screen waits.
- Enemy spell timers are intentionally not shown (Riot's rules).
- G HUB paths can change after an update; the screen shows the error instead of guessing.
