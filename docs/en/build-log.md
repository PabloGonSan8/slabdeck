# Transformation log

[README](../../README.md) · **English** · [Español](../es/registro.md) · [Français](../fr/journal.md) · [Deutsch](../de/protokoll.md)

Chronological. Each step with what was run and what came out, so it can be repeated on another tablet.

## 2026-12-11 — Reconnaissance

- Tablet connected over USB. Windows sees it as a portable device (MTP) `L7-ET`,
  `USB\VID_0E8D&PID_2008` → **MediaTek** chip, generic serial number `0123456789ABCDEF`.
- `adb devices` → empty: USB debugging is off. It has to be turned on by hand on the tablet (README step 1).
- Decision: don't replace the OS (see README "Why not remove Android entirely?"). Plan: debloat + kiosk browser + server on the PC.
- Server (`server.py`) and UI (`web/index.html`) written and tested on the PC:
  - `/notify` with JSON and plain text, UTF-8 and cp1252 (PowerShell 5.1) accents OK.
  - `/state` returns alerts and button labels; `/action/99` → 404.

## 2026-12-11 — USB debugging and device sheet

- After enabling debugging: `adb devices` → `unauthorized` until the dialog is accepted on the tablet.
- `getprop`: manufacturer `alps` (generic MediaTek), brand **Logoss**, model **L7-ET**, SoC **mt6735m**, `armeabi-v7a` (32-bit).
- Claims Android **10** but `ro.build.version.sdk=28` → it's actually **Android 9**. Typical of cheap tablets.
- 1024×600, 190 dpi, "2 GB" RAM, 11 GB `/data`. 130 packages (122 system).

## 2026-12-11 — Suspicious apps found

| Package | Why |
|---|---|
| `com.fe2bu1.wh` | Random name. **Installed by `com.android.gallery3d`** (the gallery doesn't install apps): preinstalled dropper. |
| `com.android.non.szcz` | Poses as a system app, but lives in `/data/app`. Starts on boot (`RECEIVE_BOOT_COMPLETED`) + Internet. |
| `com.adups.fota` | Adups updater, known for sending user data to China. |
| `com.example` (`/system/app/AutoDialer`) | "Auto dialer" with a template package name. |
| `com.sprd.factorymode` | Spreadtrum app on a MediaTek chip: firmware reused from another board. |

Command used: `adb shell dumpsys package <pkg> | grep -E 'installerPackageName|codePath|firstInstallTime|granted=true'`.

## 2026-12-11 — Debloat

- `scripts/debloat.ps1` → 53/54 packages from `scripts/packages.txt` removed with `pm uninstall -k --user 0`.
- `com.google.android.gms` fails with `DELETE_FAILED_DEVICE_POLICY_MANAGER` (it's a device admin because of
  *Find My Device*). `dpm remove-active-admin` over ADB → `SecurityException` (only works for test admins).
  Fix: `pm disable-user --user 0 com.google.android.gms` does work.
- User apps (WhatsApp, Instagram, ChatGPT, Canva) fully uninstalled: the tablet becomes panel-only.
- Result: 73 packages, 0 third-party.

## 2026-12-11 — Panel on the tablet

Problems and fixes:
1. **Lock screen** covered Chrome → `locksettings set-disabled true`.
2. **Chrome: "keeps stopping"** + panel showing "no connection to the PC". The tunnel was fine (`nc 127.0.0.1 8765` from the
   tablet → open). Real cause: low RAM, logcat full of `lowmemorykiller: Unable to free enough memory`.
   Usage: GMS ~200 MB, Google keyboard ~100 MB, Chrome with 5 tabs.
   → GMS disabled, keyboard removed, `pm clear com.android.chrome` + flags to skip first run
   (`/data/local/tmp/chrome-command-line` + `am set-debug-app --persistent`). MemAvailable 463 → 551 MB.
3. **Chrome 79** (2019): doesn't support CSS `inset` → alert at half screen. Changed to `top/left/right/bottom`.
4. **Full screen**: `settings put global policy_control immersive.full=com.android.chrome` hides the system
   bars; an `input tap` in `connect.ps1` triggers `requestFullscreen()` (hides the address bar) and
   unlocks audio.

Tested: alert from PC → tablet green full screen; tap → closes; "Test alert" button on the tablet →
command on the PC → new alert on the tablet.

## 2026-12-11 — Real buttons (inspired by Touch Portal)

Reviewed as reference:
- **StreamDeck-Android** (wyattissoquiet-byte): the opposite, connects a physical Elgato *to* Android. Doesn't apply.
- **Touch Portal**: very close to the idea, but the free version has 2 pages of 4×2, the rest is paid, and
  it needs the Play Store (removed here to free RAM).

Built our own: pages, keys with several actions (`key`, `open`, `cmd`, `wait`, `notify`, `focus`),
focus mode with countdown. Configuration in `deck.json`.

## 2026-12-11 — Rust server

`server.py` → `src/main.rs`. A single `deck.exe`, UI embedded with `include_str!`. Keys with `keybd_event`
(direct FFI to user32, no Windows crates). Clippy `pedantic` with no warnings, 7 tests.
The server also keeps the tunnel up: runs `adb reverse tcp:8765 tcp:8765` every 3 s.

Test mistake: when simulating a swipe with `adb shell input swipe`, Chrome treated it as a scroll and cancelled the
touch (`touchcancel`, never `touchend`), so the page didn't change. The next `input tap` landed on the
"Lock PC" key on page 1. Fix: `touch-action: none` on `body`. Lesson: in tests, only tap tabs
or harmless keys.

## 2026-12-11 — Design and clock

- Keys look like physical keys (bottom edge, sink when pressed) with a colored LED, instead of colored backgrounds.
- Line icons as SVG drawn in the HTML itself (nothing is downloaded), instead of emoji.
- Clock view: graphite analog face with yellow second hand, city, date, current weather, high/low,
  sunrise and sunset (Open-Meteo, no key). Opens with a key or after 60 s without touch.

## 2026-12-11 — Own app as home screen

- `android/`: one Activity with a full-screen WebView (`IMMERSIVE_STICKY`), `HOME` category, screen
  always on, back disabled. If the PC doesn't answer, graphite blank screen and retry every 3 s.
- `scripts/build-apk.ps1`: aapt2 → javac → d8 → zipalign → apksigner, no Gradle. The PC's `JAVA_HOME` pointed to
  a folder that didn't exist (`D:\AndroidStudio\jbr`); the script derives it from `javac` if needed.
- `cmd package set-home-activity dev.deck.tablet/.MainActivity` → the tablet boots straight into the panel.
- `settings put secure immersive_mode_confirmations confirmed` → removes the "Full screen mode" notice.
- Chrome showed a "Enable Google Play Services" popup → `heads_up_notifications_enabled 0`.
- The boot logo (Logoss) lives in the boot partition: can't be removed without root.

`debloat.ps1` + `connect.ps1` → `setup.ps1` (once). Nothing needed anymore when plugging in the tablet.

## 2026-12-11 — Alerts from every AI

AIs found on the PC: Claude Code, Codex (only `~/.codex`, no CLI on PATH), OpenCode 2.3.2.
Copilot CLI isn't installed (only the VS Code *shim*), so it's not configured.

- `deck.exe notify <Name>`: minimal HTTP client with `TcpStream` (2 s timeout, never fails loudly).
  Ignores extra arguments because Codex appends a JSON at the end of the `notify` command.
- AI alerts go to `/notify?from=ai`; the `{"toggle": "ai_alerts"}` key mutes them.
- `scripts/install-ai-alerts.ps1` copies the exe to `%LOCALAPPDATA%\Programs\deck` (otherwise `cargo build` fails with
  the server running because Windows locks the `.exe`) and configures each AI idempotently.
- OpenCode 2: local plugins go in `~/.config/opencode/plugins/`; uses `ctx.event.subscribe({types:["session.idle"]})`
  plus a V1 `server()` for compatibility.
- Problem: `.ps1` files written as UTF-8 without BOM show broken accents in PowerShell 5.1 → saved with BOM.

Tested: Claude alert arrives (21 ms); with the key off the Codex one is dropped; turning it on, OpenCode's arrives.

## 2026-12-11 — Kiosk mode

- App with `DeviceAdminReceiver` + `android:testOnly="true"` (install with `adb install -t`).
- `dpm set-device-owner dev.deck.tablet/.DeckAdmin` → `Success`, even though the tablet still has a Google account
  (with GMS disabled it doesn't seem to count).
- As owner: `setLockTaskPackages` + `startLockTask()`, `setStatusBarDisabled`, `setKeyguardDisabled`.
- Verified: `mLockTaskModeState=LOCKED`; home, recents and swiping the bar don't leave the app.
- Exit: `dpm remove-active-admin` (works because of `testOnly`) or `restore.ps1`.

## 2026-12-11 — Bluetooth battery next to the time
- `src/battery.rs` reads the battery of connected Bluetooth devices the same way as
  [Wireless Battery Monitor](https://github.com/PabloGonSan8/windows-wireless-battery-monitor):
  Classic via `DEVPKEY_Bluetooth_Battery` (Hands-Free profile), Low Energy via the GATT Battery service.
- The server reads it every 60 s in a separate thread and sends it in `GET /state` as `batteries: [{name, level, kind}]`.
- The tablet draws a pill per device (icon + %) to the right of the time; red at ≤ 20 %.
  With no devices connected nothing is shown.
- New Windows-only dependency: `windows` crate (free, from Microsoft).

## 2026-12-11 — Smooth UI, folders, more keys and tablet that follows the PC

**The tablet follows the PC** (`src/main.rs`, `session` module):
- Hidden *top-level* window (*message-only* ones don't receive shutdown or power notifications) +
  `WTSRegisterSessionNotification`. `WTS_SESSION_LOCK/UNLOCK` → `adb shell input keyevent KEYCODE_SLEEP/WAKEUP`.
- `WM_QUERYENDSESSION` (shutdown) and `PBT_APMSUSPEND` (sleep) → screen off; `PBT_APMRESUMESUSPEND` → on
  if the session isn't locked.
- The USB tunnel thread wakes the tablet every time it reappears (`deck.exe` start, cable plugged in) if the PC
  is unlocked.
- `adb` always with a time limit (Windows gives ~5 s on shutdown) and no window (`CREATE_NO_WINDOW`).
- `lock_sync` switch next to `ai_alerts` (`TOGGLES` list).
- `svc power stayon usb` doesn't prevent `KEYCODE_SLEEP`: it only affects the timeout.

**Server:** `adb` and `toast` steps; errors and short messages show as a *toast*, not full screen.
Notes are trimmed to 20 with increasing ids (before, the `Vec` grew without limit). CPU/RAM load with
`GetSystemTimes` and `GlobalMemoryStatusEx` every 2 s. Folders: `/press/<page>/<key>/<key>/…`.

**UI (`web/index.html`):**
- Pages in a strip that follows the finger (`translate3d`), bounce at the edges, change by distance or velocity;
  the tab pill slides with the finger.
- Physical-style keys: sink on touch (`pointerdown`, without waiting for `click`), ripple from the touch point,
  short vibration. Only `transform` and `opacity` are animated (GPU) to stay smooth on the tablet.
- The grid is no longer rebuilt on every poll: only classes change if the state changes.
- `"hold": true`: hold ~0.65 s with a progress fill; a short tap shows "Hold to confirm".
- Stream Deck-style folders: the folder opens zooming from the pressed key, *Back* as first key,
  path at the top, swipe right = back, same rows as the source page.
- Clock: second hand with a quartz "tick" (bouncy transition); accumulated angles so it doesn't spin back at 59→0.
- Full-screen alerts with a soft entrance; toasts at the bottom.
- Tested with Playwright (1024×600) against a mock server: folders, back, swipe, and that a short tap on
  *Shut down* triggers nothing. JS checked with `node --check` and no post-ES5 syntax.

**Android app v2** (built in parallel by another session):
- JS bridge `Deck.sleep()` → `DevicePolicyManager.lockNow()` so the tablet sleeps by itself if the PC disappears for 60 s.
- `onResume` calls `window.onWake()` (closes folders and goes back to the keys).
- Without PC: built-in "Waiting for the PC…" page instead of `about:blank`; single retry every 3 s.
- Native background `#07090C`, no overscroll. `<force-lock />` in `device_admin.xml`, `VIBRATE` permission.
- Android doesn't reload admin policies when reinstalling with `-r`: `force-lock` isn't active until the tablet reboots.
- `setup.ps1`: `animator_duration_scale` to 1 (with 0 the WebView may enable `prefers-reduced-motion`).
- `scripts/install-autostart.ps1`: copies the exe to `%LOCALAPPDATA%\Programs\deck` and creates a hidden `Deck.lnk` in Startup.

**New keys** (`deck.example.json`): 4 pages (Principal, Ventanas, Apps, Sistema) with folders
Focus (15/25/50/90), Discord (F13–F15 bound in Discord), Tablet (brightness, follows PC) and Power
(sleep, restart, shut down, cancel).

**Desktop editor** (`src/editor.rs`, `web/editor.html`, built by another session):
- New Stream Deck-style desktop editor: `deck.exe edit` (or "Deck Editor" in the Start menu) opens a window to reorder pages and buttons by dragging.
- Edits text, icon (the same SVG set as the tablet, or an emoji), color, type (actions, folder, clock), "hold to activate" and the action list.
- The "Record" button captures the key combination from the keyboard; "Test" runs the saved button on the PC.
- Saves to deck.json after validating it on the server (rejects unknown keys, switches or steps) and keeps a copy in deck.json.bak; the tablet updates by itself.
- Security: only the editor itself (Host/Origin 127.0.0.1:8765) can write the config, because a button can run commands.
- No new dependencies: uses the Edge that ships with Windows in --app mode.
- The editor reads `var ICONS = {` … `\n};` from `web/index.html` with a regex: keep that format.

**Security:** before, any website open in the browser could `POST /press/...` (a "simple" request, no
CORS preflight) and press keys or run commands. Now anything that isn't a `GET` with a foreign `Origin` gets 403.
The tablet sends its own `Origin`; `curl` and `deck.exe notify` send none and keep working.

**Rollout (2026-12-11):**
- `install-autostart.ps1` run; deck started from `Deck.lnk` (hidden, no console).
- Lock test without locking the PC: `PostMessage(hwnd, WM_WTSSESSION_CHANGE, 7/8)` to the `DeckSessionWatch`
  window → tablet `mWakefulness=Asleep` and then `Awake` with the app in front. (Careful: in PowerShell,
  `FindWindow("DeckSessionWatch", $null)` passes `""` as title and doesn't find it; use `EnumWindows`.)
- On tablet reboot the "home app" picker appeared: `cmd package set-home-activity` didn't survive the
  reinstall. Fixed with `cmd package set-home-activity dev.deck.tablet/.MainActivity` + `KEYCODE_HOME`.
- Rebooting does NOT enable `force-lock`: Android 10 saves admin policies when it's activated
  (`DeviceAdminInfo.writePoliciesToXml`). It has to be removed and made owner again:
  `dpm remove-active-admin dev.deck.tablet/.DeckAdmin` + `dpm set-device-owner dev.deck.tablet/.DeckAdmin`.

- Done: `remove-active-admin` + `set-device-owner` → `policies: force-lock`, kiosk `LOCKED` again.
  Tested: deck stopped 75 s → tablet `Asleep`; deck started again → `Awake`.
- `discord` icon (filled logo from Simple Icons, CC0) on the Discord folder, official color `#5865F2`.

**Volume mixer on the tablet** (`src/mixer.rs`, `web/mixer.html`, built by another session):
- "Mixer" no longer opens the PC settings: it opens a screen on the tablet with the master volume and a slider for each app playing sound (Discord, Spotify, browser…), like the Windows mixer.
- Each channel has a mute button; raising a muted channel unmutes it.
- Backend in src/mixer.rs with the Windows audio APIs (WASAPI: IAudioEndpointVolume + ISimpleAudioVolume sessions), no new dependencies.
- Buttons with "view" open tablet screens; buttons with "do" run actions on the PC. The editor offers both types.
- `POST /mixer` sits behind the same `Origin` check as `/press`.

**Discord over RPC** (`src/discord.rs`, built by another session):
- Discord buttons no longer use F13-F15 keys: they talk to Discord over its local RPC (`\\.\pipe\discord-ipc-N`), no new dependencies.
- They show live state: red struck-through mic when muted, struck-through headphones when deafened, red phone while in a channel (gray if not).
- You need to register your own app in the Discord Developer Portal (free) and put client_id/client_secret in discord.json; the first time Discord asks to "Authorize".
- The token is saved in discord-token.json and refreshes itself; both files are in .gitignore.

**Smoothness on the tablet** (`web/index.html`):
- Measured with `adb shell top`: the WebView renderer at ~91 % CPU without touching anything (MT6735M).
- Causes (measured with `dumpsys gfxinfo`, `top -d 10` and the WebView DevTools over `adb forward`):
  - The clock hands (even hidden) had a `transition` relaunched every second; in SVG that repaints on the main thread → ~55 frames/s nonstop.
  - The CPU/RAM bars animated 0.9 s on every 1.5 s poll → almost always animating.
  - `transform: translate3d(0,0,0)` on every key → 55 GPU layers (8.6 screens of texture) for a Mali-T720.
- Fix: hands without transition and only with the clock visible; bars at 0.25 s; keys without a forced layer (10 layers left).
  `refreshKeys` only rewrites the class of keys that change.
- Result: idle ~200 % → ~3 % CPU (keys); clock ~130 % → ~30 %. Idle frames: ~55/s → ~5/s.
- The Android app enables `WebView.setWebContentsDebuggingEnabled(true)`: with the tablet on USB, `chrome://inspect` on the PC
  opens the deck's DevTools (to measure or debug).
- Bluetooth battery also shows in the clock view (`#cbat`, same pills as the bar).

**Faster Discord on the tablet:**
- Before, the press only queued the command and the tablet polled again after 250 ms (or waited 1.5 s if another poll was in
  flight), so the struck-through mic took a while to show.
- `/press` ran the steps in a separate thread and answered instantly (2 ms), so the wait was useless: now Discord-only keys
  run inside `/press` itself (measured: ~25 ms and `/state` already carries the new icon).
- Now `discord::act` waits (max. 2 s) for Discord to apply the change and re-reads the state; the tablet polls `/state` as soon
  as the PC answers and, if a poll was already running, repeats when it finishes.
- Truly instant: `/state` sends `flip` on each Discord key (how it will look after pressing) and the tablet paints it on tap,
  without waiting for the PC. Icon and color change in place (before, every change rebuilt the folder and replayed the 0.42 s
  entrance animation). A poll sent before the tap is discarded so it doesn't undo the change.
- `.env` (with `DISCORD_CLIENT_ID` / `DISCORD_CLIENT_SECRET`) added to `.gitignore`; `discord.json` was generated from it.

## 2026-12-11 — Bluetooth and Wi-Fi from the tablet
- Before, the *Bluetooth* and *Network* keys opened Windows Settings on the PC. Now they open `/radios/ui` (`web/radios.html`)
  on the tablet: two big switches that turn the PC radios on/off.
- `src/radios.rs` uses WinRT `Windows.Devices.Radios` (feature `Devices_Radios`): `GET /radios` → `{"bluetooth", "wifi"}`
  (`null` = no adapter), `POST /radios` `{"kind", "on"}`.
- In `deck.json` a key with `"view": "radios"` opens that screen.
- Check the reading without touching anything: `cargo test radios -- --ignored --nocapture`.

**Editor fixed and redesigned (2026-12-11):**
- `deck edit` opened nothing: it looked for `msedge` and this PC has no Edge (the hidden `cmd` failed silently).
  Now it tries Edge, Chrome and Brave (in Program Files, Program Files (x86) and LOCALAPPDATA) with `--app`; if there's
  none, it opens the URL in the default browser.
- Icons showed as text ("prev", "lock"): the editor evaluated `var ICONS = {…}` without the shared pieces
  (`var SPK/SCR/SUN = '…';`) and failed with `SPK is not defined`. Now it also grabs those `var X = '…';` lines.
- New design: editor keys use the same materials as the tablet (raised key, icon on its color background,
  arrow on folders, ring on "hold"), inside a tablet frame; live preview of the selected button; panel in cards
  (Appearance / What it does / actions); animated notices.

**Stutter on the tablet when pressing (measured, not Java):**
- The Android app only creates a WebView (Chrome 79); everything you see is `web/index.html`. Rewriting it in Rust wouldn't change
  anything: the WebView is what draws. The tablet is very tight: MT6735M (4×A53 at 1 GHz), Mali-T720 GPU, 2 GB.
- How to measure (repeatable): `adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>` (pid = `adb shell pidof
  dev.deck.tablet`), connect to CDP (`http://127.0.0.1:9222/json`), simulate only the visuals of a press (`down` class,
  no `/press`) and read `adb shell dumpsys gfxinfo dev.deck.tablet` (with `reset` before).
- Result: every animation inside a key (sinking with transition, animated shadow, ripple, icon bounce, LED)
  repaints the key inside the 4-page layer every frame, at 20-30 ms per frame: ~17 fps and 85-90 % slow frames.
- Fix: keys change state instantly (they still sink, light the LED, etc., but without animating); ripple and bounce
  removed. Per press, from ~50 slow frames to ~4, and the main thread stays free (88 → ~220 rAF in the same test).
  Page swiping, opening folders and the "hold" bar are kept.

## Screens without scrolling
- Editor (`web/editor.html`): the preview tablet takes the spare height (rows `minmax(72px, 1fr)` instead of
  `aspect-ratio`), so there's no scroll except in very small windows (then only the grid). The right panel drops the
  duplicate preview (the grid key already updates live), puts each action's value on its own line
  (before it overflowed to the right) and, with height ≤ 820 px, compacts cards, icons and labels.
- Mixer (`web/mixer.html`): strips share the width; horizontal scroll only if each would be < 84 px.
- Small windows: narrower columns below 1100/900 px wide; with height ≤ 640 px mini keys, one row
  of icons and no shortcut help; with height ≤ 540 px the emoji box is hidden.
- Also checked at 846×505 and 1000×600. Checked with Playwright at 1280×680, 1280×720, 1366×768, 1600×900 and 1920×1080: no scroll (except the icon list).
- Pages are inside the binary (`include_str!`): after changing them, `cargo build --release` and
  `scripts\install-autostart.ps1` with deck stopped.

## 2026-12-11 — League of Legends screen
- **Where the build comes from:** on import, iTero writes an item set called "iTero: Champion Set" into
  `<League>\Config\ItemSets.json` (blocks *Starting Items*, *Item Build*, *Alternate Items* and *Potions & Optionals*).
  The skill order doesn't appear anywhere: not in `ItemSets.json` nor in `%APPDATA%\the-itero-ai-coach\config.json`,
  which only stores ARAM builds. That's why the deck learns yours: `src/lol.rs` compares Q/W/E/R levels between
  polls and saves the order per champion in `lol-skills.json`. It only learns if it sees the game from the start. This
  game's order replaces the saved one as far as it goes, and the rest is kept.
- **Live data:** a thread polls `https://127.0.0.1:2999/liveclientdata/allgamedata` every second. It uses Windows'
  `curl.exe` with `-k`, because the certificate is self-signed by Riot, so no TLS crate is needed.
  With no game, the port is closed and it only costs a local connection attempt every 3 s, without spawning any process.
- **Icons:** `/lol/dd/<path>` serves the Data Dragon path. The first time it downloads it to `lol-cache/` and then
  serves it from there, in a separate thread so it doesn't slow `/state`. Only accepts paths with `[A-Za-z0-9._/-]` and no `..`.
- **Auto-open:** `/state` carries `"lol": true/false`. The panel opens `/lol/ui` when a game starts. When
  going back with the *Panel* button it uses `/#nolol` so it doesn't reopen it, because the WebView doesn't have DOM storage
  enabled.
- **Verified:** Rust tests (learned order, merging with the saved one, safe paths). `cargo test lol -- --ignored`
  downloads the real version and an icon and reads `ItemSets.json`. The page, rendered with Playwright at 1280×800 with a
  fake game and the real icons: no errors and no broken images.
- **Objective timers:** they're constants at the top of the `web/lol.html` script (dragon at 5:00 and every 5 min,
  elder dragon every 6 min, baron at 20:00 and every 6 min, inhibitors 5 min). If Riot changes the map, adjust them there.

## 2026-12-12 — LoL: enemy summoner spell timers removed
- Riot's app policies forbid showing enemy summoner spell cooldowns, so the Flash & co. buttons are removed
  (and `summoner.json` is no longer downloaded).
- Instead, each enemy shows their gold in items (sum of Data Dragon `gold.total`) and their CS, with the
  difference against you. It's the same information as the in-game scoreboard (Tab), just precomputed. Your lane
  opponent is marked (same `position`) and the richest enemy, if ahead of you, gets a red outline.
- Verified with Playwright at 1280×800 and a fake game: no errors and no overflow.

## 2026-12-12 — Logitech G HUB screen
- **How it talks to G HUB:** G HUB has no public API, but `lghub_agent.exe` serves its own UI over a
  local websocket, `ws://127.0.0.1:9010` (subprotocol `json`). Messages are `{msgId, verb: GET|SET, path, payload}`.
  The paths come from reading the strings in `C:\Program Files\LGHUB\resources\app.asar`. Undocumented: a G HUB update
  can change them. Careful: if a message has `"payload": null`, G HUB never answers.
- **What it controls (`src/ghub.rs`, `web/ghub.html`, key `"view": "ghub"`):**
  - DPI: the levels from the active profile's table. It changes `activeDpi` on the mouse settings card
    (`GET/SET /card`, whose id comes from `/profiles` + `/profile/active`, slot `<prefix>_mouse_settings`).
  - Polling rate: `reportRate.value` on the same card. The options come from `/mouse/<id>/info`.
  - Brightness of each lit device: `/lighting/<id>/brightness`, from 0 to 1. *Off* = brightness 0.
- **New dependency:** `tungstenite` (websocket client, no TLS).
- **Verified:** `cargo test ghub -- --ignored` reads the real state (G502 HERO) and writes back the same values.
  Before, by hand: changing DPI and brightness and then reverting them worked. The page, rendered in headless Chromium at 1280×800.

## 2026-12-12 — New name: SlabDeck
- "DeckDroid" already existed on GitHub (a Termux wrapper for cyberdecks, Waydroid on Steam Deck) and "DroidDeck" is an
  Android Stream Deck-style app. "SlabDeck": 0 GitHub repos, free on crates.io and no products with that name.
- Changes: crate and binary (`slabdeck.exe`, `slabdeck edit`), Android package `dev.slabdeck.tablet` (label *SlabDeck*),
  `build/slabdeck.apk`, `%LOCALAPPDATA%\Programs\slabdeck`, `SlabDeck.lnk` / *SlabDeck Editor*, `slabdeck-notify.js` plugin.
- Unchanged: `deck.json`, `DeckAdmin`, the `Deck` JS bridge and port 8765. Earlier entries in this log use the old names.
- Migration: `install-autostart.ps1` removes the old shortcuts, `install-ai-alerts.ps1` points AI alerts at the new exe and
  `setup.ps1` removes `dev.deck.tablet` before installing (only one device owner fits).

## 2026-12-12 — App or operating system, your choice
- Not everyone has a spare tablet: a plain `adb install` now leaves SlabDeck as a normal app (app drawer, Back exits,
  launcher untouched). Only `setup.ps1` turns the device into a dedicated deck.
- The HOME intent-filter moved to a `.Home` activity-alias, disabled in the manifest. `setup.ps1` runs
  `pm enable dev.slabdeck.tablet/.Home` + `set-home-activity .Home`. Dropped `excludeFromRecents`.
- `onBackPressed` only swallows Back when the deck is the default launcher.
- Migration: after updating the APK on a dedicated tablet, rerun `setup.ps1` (the old home was `.MainActivity`).

## 2026-12-12 — LoL build from any app, gold without one
- **Not only iTero:** Blitz, Mobalytics, U.GG, OP.GG, Porofessor and hand-made sets all end up in the same
  `ItemSets.json`. The server now sends every set; the page picks one tagged with the champion's numeric key
  (`associatedChampions`, from Data Dragon), else an untagged one (iTero's first), skipping sets for other maps.
  The "old import" warning only applies to untagged sets.
- **No build:** the card turns into *Your gold*: items carried, their value, difference against the lane rival and the
  average enemy, gold to spend. Item gold per minute was left out: it isn't gold earned and would mislead.
- **Verified:** Rust tests; `pickSet` checked with node (tagged wins, Zed's set never shown for Ahri, map filter);
  page rendered with Playwright and a fake game, with no build and with another champion's build: no errors.

## 2026-12-12 — Translations by key
- Strings are no longer keyed by their Spanish text: every language has its own `i18n/<lang>.json` (`es.json` is the
  complete one) mapping keys like `"lol.build"` to text. A key missing in a language falls back to Spanish, then to
  the key. New visible text needs its key in both files; tests check every language has exactly Spanish's keys and every key used in code exists.

## 2026-12-13 — Frozen screen after the PC starts
- Symptom: after a night with the PC off, the tablet woke up showing last night's clock (21:57) and never changed.
  The page was fine: DevTools (`adb forward tcp:9333 localabstract:webview_devtools_remote_<pid>`) showed it running,
  on the right screen, taking taps. Only the picture was stuck: the WebView (Chrome 79) stopped drawing.
- Cause: the app never called `WebView.onPause()`/`onResume()`, so the WebView kept drawing into a screen-off surface.
- Fix in `MainActivity`: `onPause` → `web.onPause()` + `pauseTimers()`; `onResume` → the reverse; `onRestart` (back
  from screen-off) builds a fresh WebView, which always draws. The page tells the app the last alert it showed
  (`Deck.seeNote`), so an alert that arrives while the screen is off still shows on wake.
- The tablet still had the pre-rename `dev.deck.tablet`; replaced with `dev.slabdeck.tablet` (step 2 of `setup.ps1`).
- Check: screen off → `POST /notify` → screen on: the alert shows, full screen, kiosk still `LOCKED`.

## 2026-12-13 — Smoother tablet
- How it was measured (repeatable, no taps): DevTools over `adb forward`, each scenario driven from JS (change page,
  open a folder, the pressed look of a key, the clock) while `dumpsys gfxinfo` counts frames, plus Chrome traces.
- Findings and fixes (`web/index.html`, `src/main.rs`):
  - Any new request costs ~25 ms of main thread on this WebView, and the deck polled `/state` every 1.5 s (plus the
    weather on every poll). The PC now pushes the state over one open connection (`GET /events`, Server-Sent
    Events) when it changes: no requests at rest, alerts arrive at once.
  - The weather went straight to the internet, which the tablet doesn't have, and retried on every poll. It now uses
    the PC's `/weather`, and waits a minute after a failure.
  - Pressed key: `translate3d` gave it its own GPU layer on every tap. 2D transform: 40-46 ms → 12-13 ms per frame.
  - CPU/RAM bars glided on every update: 7-12 frames/s with nobody touching it. They jump now: <1 frame/s.
  - Folders: the `visibility` transition and the per-key entrance meant 100+ ms style recalcs: up to ~290-380 ms
    frozen while opening → ~100 ms. The folder takes the taps with `pointer-events`; `aria-hidden` keeps screen readers right.
  - Page swipe: the tab pill animated its `width`, a relayout every frame. Only `transform` now: 55-60 % → ~38 % slow frames.
  - Saving the last alert seen (`Deck.seeNote`) is a ~4 ms bridge call: only when it changes.
- Not done (measured, no clear gain): own layer for the bars, `rem` instead of `calc(var(--u))` (−20 % on a full
  style recalc, but those are rare now), clock fade without zoom.

## 2026-12-13 — Snappier animations, final review before publishing
- Same method as above (DevTools + `gfxinfo`, no taps). Changes in `web/index.html`:
  - The keys' entrance (12 keys rising one by one) played on every screen wake, since the app rebuilds the page:
    the main thread ran at ~12 fps with 400 ms stalls. Now the whole deck rises as one layer (`#pages.intro`):
    rAF 31-43 → 144-171 callbacks in the same time. The class sits on `#pages`, not `body`: a body class restyled
    all ~60 keys (~140 ms).
  - `contain: strict` on `#view`: the clock and meters in the bar change every second and each change re-laid out
    every key. Swipe: slow frames 36 → 26-32 %, worst frame ~200 → ~80 ms.
  - Shorter motion: page .45 → .32 s, folder .45 → .3 s, clock .6 → .4 s. The easing spends half the time on the
    last few pixels, which on this GPU read as lag.
  - Focus bar: no 1 s glide per second (60 frames/s for the whole session); it moves <1 px per second anyway.
  - Dead code out: the clock's midnight "jump" class (the hands have no transitions) and per-key animation delays.
- Publishing: `cargo clippy --all-targets -- -D warnings` (the CI check) failed on 3 doc backticks: fixed. Riot Games
  disclaimer and trademark note added to the READMEs; `SECURITY.md` now names the same GitHub user as `CODEOWNERS`.
- Not done: the mixer's fill animates `height` (a relayout per frame), but it is a small page and opened rarely.

## 2026-12-13 — Modern clock face, final docs pass
- New dial (`web/index.html`): dot track and rounded hour bars, capsule hands, and a seconds ring that fills over
  the minute instead of a second hand; the digital time shows the seconds in small yellow digits (`#dsec`). Still one
  jump per second with no transitions. Measured on the tablet: deck at rest 0.2 frames/s (the hidden seconds text
  costs nothing), clock at rest ~1 frame/s.
- Screenshots retaken over DevTools (city shown as Madrid): deck, folder, clock and PC connections. The mixer shot
  stays (that page did not change).
- Docs said the tablet fetches the weather and needs Wi-Fi; since `/weather` the PC does: fixed in features,
  configuration and architecture (4 languages).

## 2026-12-13 — Clock screen redesign
- New composition (`web/index.html`): the time is now the hero (light type with a metallic fade and amber seconds), the
  city becomes a small-caps label and the date sits underneath. The dial is sharper: minute pips, applied hour bars
  (12 in amber), tapered steel hands and a lume dot at the end of the seconds ring. Still no transitions, one jump per
  second.
- Weather moves into one glass card with the icon, temperature and a 2x2 of facts (high/low, sunrise/sunset) instead of
  loose pills; the Bluetooth battery stays below. `docs/assets/deck-clock.png` retaken.

## 2026-12-13 — Sky clock
- The analog dial is gone: the time fills the screen in Martian Mono, a variable font (SIL OFL 1.1) cut down to the
  clock's own characters (7 KB, `web/fonts/`, embedded in the binary). Digits that change roll over (only
  `transform`/`opacity` animate), the colon is a hairline weight and the seconds sit in a tinted tile.
- Behind it, the city's sky: night, dawn, day or dusk from the forecast's sunrise and sunset (dawn and dusk ±45 min),
  a glow that travels the sun's arc (the moon's at night), seeded stars on clear nights, and a veil for clouds, fog,
  rain, snow or storms. All static CSS, updated once a minute.
- Under the time: the date, the daylight left (or the time to sunrise), and a midnight-to-midnight line lit from
  sunrise to sunset with a dot at now.
- Weather band: icon (on clear nights the real moon phase, computed from the synodic month), temperature, max/min,
  feels like, humidity, wind with a direction arrow, UV index with its level, and the next 12 hours every 3 h (chance
  of rain from 20 %). `/weather` now asks Open-Meteo for those fields (`forecast_url`); the ignored online test checks
  them. Temperatures use a real minus sign (−3°).
- 24H/12H switch on the clock: `POST /hour12` saves `"hour12"` in `deck.json` through the same validate → `.bak` →
  rename path and the same `Host`/`Origin` check as `PUT /config` (a foreign origin gets 403). The editor offers the
  same choice in its settings; absent means the language decides.
- Found on the tablet: Android's font size (1.15 here) enlarges all WebView text, so the digits came out 15 % bigger
  than designed. `fitHero()` measures the time row when its shape changes (e.g. AM/PM appears) and shrinks it through
  `--fit` if it would overflow.
- Measured on the tablet (Chrome 79, DevTools trace and `/proc` ticks): at rest ~1 frame/s; the minute roll is ~20
  frames once a minute. With the clock showing, app + WebView use ~13 % of one core against ~16 % for the old analog
  clock.
- Clippy: `main` went over 100 lines with the new route, so `/hour12` moved into `editor::handle`.
- Screenshots retaken over DevTools (city shown as Madrid): night clock, deck and folder. New `deck-clock-sky.png`:
  dawn, midday and dusk of the same day, taken on the tablet by shifting the page's clock and feeding it Madrid's
  Open-Meteo data for those hours.

## 2026-12-14 — Discord call screen and settings that last

- Pills in the top bar: **Back to LoL** (already there) and **Back to Discord** while you are in a voice channel.
  Same design: coloured circle with an icon, label and chevron. With a match and a call at once, LoL wins: Discord
  already has its own key. `/state` carries `call`.
- Call screen `web/discord.html` (`/discord/ui`), served by `discord::handle`: people with pictures, who is talking,
  per-person volume and mute (`SET_USER_VOICE_SETTINGS`) and Mic/Deafen/Hang up keys. The data comes from the same
  `GET_SELECTED_VOICE_CHANNEL` already polled every 700 ms; the deck subscribes to `SPEAKING_START`/`STOP` when the
  channel changes and reads the events during those same calls, with no extra thread or polling.
- The tablet has no internet (`ping` → *Network is unreachable*): pictures go through the PC with `curl.exe`
  (`/discord/avatar/<id>/<hash>.png`, digits and alphanumeric hash only) and are kept in `discord-cache/`.
- Fixed: the mixer and Discord screens read the deck's `ICONS` with `new Function`, but some icons use `SPK`, `SCR`
  or `SUN` → `ReferenceError` and no icons at all. The expression now includes those variables, as the editor did.
- CPU and RAM stacked, and a `show_load` option to hide them.
- Fixed: toggles (`ai_alerts`, `lock_sync`) lived only in memory and came back on after a restart. They are now
  saved in `toggles-off.json`.
- Checked on the tablet through DevTools (`adb forward` to the WebView socket): pills, stacked CPU/RAM and the call
  screen with a real call.

## 2026-12-14 — New look: matte slabs on the sky, no performance lost

- The deck takes the clock's sky: `#dsky` (night, dawn, day, dusk and the weather) behind the keys, with stars on a
  clear night. The mixer, radios, G HUB, LoL and Discord screens share `web/theme.css` (served at `/theme.css`) and
  get the sky phase through `?sky=`.
- First version: light glass keys lit in their colour. On the tablet it looked milky and too bright, so it became
  **opaque dark slabs**: the colour lives in the icon and only lights up when pressed or when the key is on. Same on
  the other screens: no radial glows, halos or white highlights; calmer tabs and mixer bars; Hang up is no longer a
  solid red block.
- Measured on the tablet (`dumpsys gfxinfo`, scenes driven over DevTools). A see-through slab cost 3-5 ms more per
  frame on press (p50 23 → 18 ms); opaque is back to the old cost. Same-session A/B, old look against new: key press
  p50 21-23 ms for both; deck↔clock p50 16-17 vs 17-18 ms with fewer slow frames; page swipe p90 25-27 ms (was
  36-40) and opening a folder p90 25-28 ms (was 28-32).
- The desktop editor gets the same sky and slabs, without all-caps headings.
- README screenshots retaken on the tablet. The mixer, LoL and the Discord call use sample data injected over
  DevTools; the city is shown as Madrid.

## 2026-12-21 — Tablet frozen on the clock

- Symptom: the tablet showed Saturday's clock at 16:18:46 for ~41 h, with “No connection to the PC”, while `/state`
  answered and the tunnel was fine. `adb logcat` repeated `tile memory limits exceeded` several times a second and
  DevTools dropped the connection: this time the whole app hung, not just the drawing (unlike 2026-12-13).
- Did not help: `am force-stop` (Android ignores it while the app is the device owner) or screen off and on
  (`input keyevent 223`/`224`): a hung app never gets to build the fresh WebView in `onRestart`.
- Worked: `am crash` + `CLOSE_SYSTEM_DIALOGS` + `am start .Home`. After the crash Android showed the home screen
  picker (SlabDeck / Launcher3); `cmd package set-home-activity` pins it again. Steps in
  [troubleshooting](troubleshooting.md#the-tablet-is-frozen).

## 2026-12-22 — LoL: wrapped builds and total gold (0.2.1)

- iTero's build has 7 items and ran past the card: items now wrap onto more lines.
- The enemy comparison uses your total gold (items + unspent) against their item gold; before, items against items.
  The live API does not give enemies' unspent gold.
- Checked in Chromium at 1024x600 with sample data (7 and 10 items, no build, and portrait) and, with 7, on the tablet.

## Pending
- [ ] Find what runs out of drawing memory on the clock screen (tablet frozen on 2026-12-21).
- [ ] Try the call screen with more people: talking ring, per-person volume and mute.
- [ ] Try Mic/Deafen/Hang up from the call screen.
- [ ] Check that *AI alerts* stays off after `scripts\restart.ps1`.
- [ ] Test the G HUB screen from the tablet: tap a DPI and see the mouse actually change.
- [ ] Test the LoL screen in a real game: event names, order learning and auto-open.
- [ ] Test the Bluetooth and Wi-Fi switches on the tablet (reading already works). Careful: turning off Wi-Fi cuts the PC's network.
- [ ] Test the real lock with Win+L (simulated already works).
- [ ] Test on the tablet that moving a mixer slider changes the volume (reading already works).
- [ ] If GMS acts up: Settings → Security → Device admin apps → disable *Find My Device* and uninstall it.
