# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Day-by-day notes, measurements and dead ends are in the [build log](docs/en/build-log.md).

## [Unreleased]

## [0.1.0] - 2026-12-13

First public release.

### Added

- **Server (`slabdeck.exe`, Rust):** HTTP server on `127.0.0.1:8765`, USB tunnel via `adb reverse` recreated
  every 3 seconds, state pushed to the tablet over `GET /events`, config hot-reload from `deck.json` with
  validation and a `.bak` on save.
- **Android app:** full-screen WebView for Android 5.0+, built without Gradle (`scripts/build-apk.ps1`).
  Runs as a normal app, or as home screen + kiosk mode (device owner) through `scripts/setup.ps1`;
  `scripts/restore.ps1` undoes it.
- **Keys:** 4×3 grid, multiple pages, folders with breadcrumb and back key, hold-to-confirm, status LEDs.
  Steps: `key`, `open`, `cmd`, `adb`, `wait`, `notify`, `toast`, `focus`, `toggle`, `discord`.
- **Clock screen:** after 60 s idle or from a key, a full-screen clock with rolling digits over the city's live
  sky (dawn, day, dusk, night with stars and the real moon phase; veiled by clouds, fog, rain or snow). Date,
  sunrise-to-sunset day line, and weather from Open-Meteo: feels like, humidity, wind, UV index and the next
  12 hours. 24H/12H switch on screen, saved as `"hour12"` in `deck.json`.
- **Status bar:** live CPU/RAM and Bluetooth device batteries.
- **Notifications:** `POST /notify` and `slabdeck.exe notify` show a full-screen alert that blinks and beeps;
  `scripts/install-ai-alerts.ps1` hooks Claude Code, Codex and OpenCode. An *AI alerts* key mutes only those.
- **Focus timer:** focus sessions that can close distracting apps (`focus_close`).
- **Tablet follows the PC:** screen off when Windows locks, on when it unlocks (`lock_sync` toggle).
- **Companion screens:** volume mixer (master + per-app faders and mute), Bluetooth/Wi-Fi switches with paired
  devices, Logitech G HUB (DPI, polling rate, lighting), Discord voice keys and a League of Legends screen
  (imported build from iTero, Blitz, Mobalytics, U.GG, OP.GG or Porofessor, or your gold without one; skill
  order, objectives and enemies).
- **Desktop editor:** `slabdeck.exe edit` opens a native window (WebView2) with drag & drop of pages and keys,
  shortcut capture, live preview, button test and validation. Falls back to `http://127.0.0.1:8765/editor`.
- **Autostart:** `scripts/install-autostart.ps1` starts the server hidden at login and adds *SlabDeck Editor*
  to the Start menu.
- **Languages:** interface in English and Spanish (`i18n/`), following the Windows display language or `"lang"`
  in `deck.json`. Docs in English, Spanish, French and German.
- **AI install prompt:** [`PROMPT.md`](PROMPT.md), a paste-ready prompt that installs and verifies the project.

### Security

- Server binds only `127.0.0.1`; the tablet reaches it through USB, never the LAN.
- Buttons run only the steps in your local `deck.json`, never text sent by the tablet.
- Browser-origin POSTs are rejected unless `Origin` is `http://127.0.0.1:8765`.
- Personal files (`deck.json`, `discord.json`, `.env`, `discord-token.json`, `lol-skills.json`) are gitignored.
  See [`SECURITY.md`](SECURITY.md).

[Unreleased]: https://github.com/PabloGonSan8/slabdeck/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/PabloGonSan8/slabdeck/releases/tag/v0.1.0
