<p align="center">
  <img src="docs/assets/banner-en.svg" alt="slabdeck: turn an old Android tablet into a USB control deck" width="100%">
</p>

<p align="center">
  <a href="docs/README/README.es.md">🇪🇸 Español</a> ·
  <a href="docs/README/README.fr.md">🇫🇷 Français</a> ·
  <a href="docs/README/README.de.md">🇩🇪 Deutsch</a> ·
  <a href="docs/en/installation.md">Install</a> ·
  <a href="docs/en/configuration.md">Configure</a> ·
  <a href="docs/en/features.md">Features</a> ·
  <a href="PROMPT.md">AI install prompt</a>
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-000?logo=rust&logoColor=white">
  <img alt="Android 5+" src="https://img.shields.io/badge/Android-5.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows&logoColor=white">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-blue">
</p>

**Turn a cheap or forgotten Android tablet into a free control deck for your Windows PC, over USB.**
Buttons with icons launch shortcuts, media keys, apps or commands. There is a focus timer, a full-screen clock
under your city's live sky and weather, a live volume mixer, Bluetooth/Wi-Fi switches, Logitech G HUB controls,
Discord voice keys, a League of Legends companion screen and full-screen alerts (for example,
“Claude finished”).

No Wi-Fi between tablet and PC. No accounts. No subscriptions. No ports opened to your network.

The interface follows your Windows display language (Spanish and English are included); force one with
`"lang": "es"` or `"lang": "en"` in `deck.json`. Key labels and notice text are yours.

<p align="center">
  <img src="docs/assets/deck-principal.png" alt="The deck running on a 1024×600 Android tablet" width="820">
  <br>
  <sub>The reference tablet (1024×600): keys, live CPU/RAM, weather, pages and LEDs.</sub>
</p>

## Why this exists

Most “tablet as Stream Deck” projects need a server, a cloud account or a browser tab. This one is deliberately
small: a single Rust binary on the PC, a tiny Android app that is just a full-screen WebView, and `adb reverse`
over the USB cable. The tablet never needs to be on the same network as the PC.

| | |
|---|---|
| **One USB cable** | `adb reverse` forwards the tablet's `127.0.0.1:8765` to the PC. Unplug it and nothing breaks. |
| **One binary** | `slabdeck.exe` serves the UI, reads `deck.json`, presses keys, mixes audio and talks to local apps. |
| **One config file** | Edit `deck.json` by hand or with the built-in drag-and-drop editor. The tablet updates live. |
| **No lock-in** | The UI is just HTML/CSS/JS embedded in the binary. The Android app is ~200 lines of Java. |

## What you get

### Keys, folders and pages
A 4×3 grid of physical-looking keys, multiple pages, folders with a breadcrumb, hold-to-confirm actions,
status LEDs, and a desktop editor with drag & drop, key capture, live preview and validation.

<p align="center">
  <img src="docs/assets/deck-folder.png" alt="Folder view with a Volver (back) key" width="820">
  <br>
  <sub>Folders behave like Stream Deck folders: a back key, a breadcrumb, and an LED if anything inside is on.</sub>
</p>

### Clock, weather and PC status
After 60 seconds without touch, or from a `{"view":"clock"}` key, the deck becomes a big clock whose digits roll
over as the minutes change. Behind it is your city's sky right now: it follows the sun from dawn to dusk, clear
nights get stars and the moon in its real phase, and clouds, fog, rain or snow grey it over. Below the time: the
date, a line of the day from sunrise to sunset, and the weather (feels like, humidity, wind, UV index and the next
12 hours). One tap switches between 24H and 12H. CPU/RAM stay in the deck's top bar; Bluetooth device batteries
also show on the clock.

<p align="center">
  <img src="docs/assets/deck-clock.png" alt="Clock screen at night: large digits over a starry sky, the date, a sunrise-to-sunset line and the weather with the next hours" width="820">
  <br>
  <img src="docs/assets/deck-clock-sky.png" alt="The same clock at dawn in fog, at midday and at dusk" width="820">
  <br>
  <sub>The sky follows the real sun and weather: a foggy dawn, midday and dusk.</sub>
</p>

### Full-screen notifications
`POST /notify` turns the tablet yellow, blinks and beeps. Send it from a script, a build, a backup job or an
AI coding tool. Touch to dismiss.

<table>
  <tr>
    <td align="center"><img src="docs/assets/notify-en.png" alt="Full-screen notification: Claude finished" width="420"><br><sub>Any text, from any local process.</sub></td>
    <td align="center"><img src="docs/assets/notify-es.png" alt="Aviso a pantalla completa: Claude ha terminado" width="420"><br><sub>Also sent by the Claude Code / Codex / OpenCode hooks.</sub></td>
  </tr>
</table>

### Companion screens
Not everything fits in a 4×3 grid, so some keys open dedicated tablet screens:

<table>
  <tr>
    <td align="center"><img src="docs/assets/deck-mixer.png" alt="Volume mixer with master and per-app faders" width="420"><br><sub><b>Volume mixer</b> — master + one fader and mute per app.</sub></td>
    <td align="center"><img src="docs/assets/deck-radios.png" alt="Bluetooth and Wi-Fi switches" width="420"><br><sub><b>Radios</b> — Bluetooth and Wi-Fi switches, plus paired devices.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/assets/deck-ghub.png" alt="Logitech G HUB DPI, polling rate and lighting" width="420"><br><sub><b>G HUB</b> — DPI, polling rate and lighting for a Logitech mouse.</sub></td>
    <td align="center"><img src="docs/assets/deck-lol.png" alt="League of Legends companion screen" width="420"><br><sub><b>League of Legends</b> — imported build (iTero, Blitz, Mobalytics, U.GG…) or your gold, skill order, objectives and enemies.<br><i>Sample match data.</i></sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="docs/assets/deck-discord.png" alt="Discord call screen with participants, per-person volume and call controls" width="420"><br><sub><b>Discord call</b> — who is in the call and who is talking, volume and mute per person, plus mic, deafen and hang up.<br><i>Sample call data.</i></sub></td>
  </tr>
</table>

### Editor
`slabdeck.exe edit` opens a Stream Deck-style editor in its own native window (Rust + WebView2, built into Windows). Drag pages and keys, capture a
shortcut with the keyboard, test a button and save. The server validates the config and keeps a `.bak`.

<p align="center">
  <img src="docs/assets/editor.png" alt="SlabDeck Editor with pages, keys and a properties panel" width="900">
</p>

## How it works

<p align="center">
  <img src="docs/assets/architecture.svg" alt="Tablet, USB tunnel, Rust server and local integrations" width="100%">
</p>

```text
Tablet: SlabDeck app (full-screen WebView)  ──USB / adb reverse──▶  PC: slabdeck.exe (Rust, 127.0.0.1:8765)
  keys, clock, notices, screens                                   ├─ POST /notify      ◀─ Claude Code, scripts…
                                                                  ├─ POST /press/p/b   ─▶ shortcuts, apps, commands
                                                                  ├─ /mixer /radios /ghub /lol
                                                                  └─ deck.json          (your buttons)
```

The tablet keeps `GET /events` open and the server pushes the state whenever it changes (also at `GET /state`): pages, notes, CPU/RAM, Bluetooth batteries and whether a
League match is running. Button presses go to `POST /press/<page>/<button>` and run the steps from your local
`deck.json` — never text sent by the tablet. The full API is in [docs/en/architecture.md](docs/en/architecture.md).

## Quick start

### Requirements

| On the PC (Windows 10/11) | On the tablet |
|---|---|
| [Rust](https://rustup.rs) (stable) | Android 5.0+ |
| [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) (`adb` in `PATH`) | USB debugging enabled |
| Android SDK **build-tools** + one **platform** and **JDK 17+** (only to build the APK) | A USB cable that also carries data |

### 1. Enable USB debugging on the tablet
1. Settings → About tablet → tap **Build number** 7 times.
2. Settings → Developer options → enable **USB debugging**.
3. Plug it into the PC, unlock it and accept **“Allow USB debugging?”** (check *always allow*).
4. `adb devices` must list it as `device`. If it says `unauthorized`, repeat step 3.

### 2. Build and install the app (once)
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1   # build\slabdeck.apk, no Gradle
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1       # install + home app + kiosk + debloat
```

> [!CAUTION]
> `setup.ps1` removes the apps listed in [`scripts/packages.txt`](scripts/packages.txt) and makes the SlabDeck app
> the device owner (kiosk mode). That list is tailored to the reference tablet. **Review it first.** Undo
> everything with `scripts\restore.ps1` or a factory reset.

Device also for everyday use? Install only the app: it stays a normal app and never replaces the launcher:
```powershell
adb install -r -t build\slabdeck.apk
```

### 3. Run the server
```powershell
cargo run --release      # or target\release\slabdeck.exe, from the repo folder
```
Plug in the tablet: `slabdeck.exe` recreates the USB tunnel every 3 seconds and the app reconnects by itself.

To start it hidden at login: `scripts\install-autostart.ps1` (`-Remove` undoes it).

### 4. Make it yours: open the desktop editor
```powershell
Copy-Item deck.example.json deck.json
```
The editor is the desktop app where you configure everything: pages, keys, icons, actions, city, language.
It needs the server running (step 3). Open it in any of these ways:

| How | When |
|---|---|
| Start menu → **SlabDeck Editor** | after running `scripts\install-autostart.ps1` |
| Double-click `slabdeck.exe` | the server is already running (e.g. autostart): the second launch opens the editor |
| `target\release\slabdeck.exe edit` | from a terminal in the repo folder |
| `http://127.0.0.1:8765/editor` in a browser | the window does not open (no WebView2 and no Edge/Chrome/Brave) |

**English or Spanish:** in the editor, **General settings → Language**, pick *English* and save. That switches the
editor, the tablet and the PC messages. Or put `"lang": "en"` in `deck.json`.

You can also edit `deck.json` by hand. The tablet picks up changes immediately; no restart, no reinstall.

## Configuration in 30 seconds

A page is a grid of buttons. Each button runs its `do` steps in order, opens a folder (`buttons`) or a screen (`view`).

```json
{
  "location": { "name": "Madrid", "lat": 40.4168, "lon": -3.7038 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    { "name": "Main", "cols": 4, "buttons": [
      { "label": "Lock PC", "icon": "lock", "color": "#FF6B5E", "hold": true,
        "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] },
      { "label": "Focus", "icon": "focus", "color": "#B08CFF", "buttons": [
        { "label": "25 min", "icon": "focus", "do": [{ "focus": 25 }] }
      ] }
    ] }
  ]
}
```

| Step | What it does | Example |
|---|---|---|
| `key` | Press a key combination | `"ctrl+shift+m"`, `"win+d"`, `"play_pause"` |
| `open` | Open a program, file or URL (like Win+R) | `"calc"`, `"https://github.com"` |
| `cmd` | Run a command in `cmd` | `"code D:\\projects"` |
| `adb` | Run `adb` with arguments (for the tablet itself) | `"shell settings put system screen_brightness 25"` |
| `wait` | Wait N milliseconds | `500` |
| `notify` | Full-screen alert on the tablet | `"Done"` |
| `toast` | Small self-dismissing message | `"Recycle bin emptied"` |
| `focus` | Start or cancel a focus session | `25` |
| `toggle` | Flip a switch (`ai_alerts`, `lock_sync`) | `"ai_alerts"` |
| `discord` | Discord voice action (`mute`, `deafen`, `leave`) | `"mute"` |

Full reference: [configuration](docs/en/configuration.md) · [features](docs/en/features.md) ·
[Spanish docs](docs/es/configuracion.md).

## Notify anything

```powershell
curl.exe -s -X POST --data "Backup finished" http://127.0.0.1:8765/notify
```

Plain text or JSON `{"text":"..."}`. For AI tools, install the hooks once:

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

It configures **Claude Code** (`Stop` hook), **Codex** (`notify`) and **OpenCode** (`session.idle`) if it finds
them. Any other tool can call `slabdeck.exe notify <Name>` or `POST /notify?from=ai`. The **AI alerts** key turns
these notices on and off; normal notifications keep arriving. See [notifications](docs/en/notifications.md).

## Documentation

| English | Español | Français | Deutsch |
|---|---|---|---|
| [Installation and kiosk](docs/en/installation.md) | [Instalación y kiosco](docs/es/instalacion.md) | [Installation](docs/fr/installation.md) | [Installation](docs/de/installation.md) |
| [Configuration reference](docs/en/configuration.md) | [Referencia de configuración](docs/es/configuracion.md) | [Configuration](docs/fr/configuration.md) | [Konfiguration](docs/de/konfiguration.md) |
| [Features and integrations](docs/en/features.md) | [Funciones e integraciones](docs/es/funciones.md) | [Fonctionnalités](docs/fr/fonctionnalites.md) | [Funktionen](docs/de/funktionen.md) |
| [Notifications and AI hooks](docs/en/notifications.md) | [Avisos y hooks de IA](docs/es/avisos.md) | [Notifications](docs/fr/notifications.md) | [Benachrichtigungen](docs/de/benachrichtigungen.md) |
| [Architecture and HTTP API](docs/en/architecture.md) | [Arquitectura y API HTTP](docs/es/arquitectura.md) | [Architecture](docs/fr/architecture.md) | [Architektur](docs/de/architektur.md) |
| [Troubleshooting](docs/en/troubleshooting.md) | [Solución de problemas](docs/es/problemas.md) | [Dépannage](docs/fr/depannage.md) | [Fehlerbehebung](docs/de/fehlerbehebung.md) |
| [Build log](docs/en/build-log.md) (chronological notes) | [Registro de la transformación](docs/es/registro.md) | [Journal](docs/fr/journal.md) | [Protokoll](docs/de/protokoll.md) |
| — | [Plan de domótica](docs/es/domotica.md) (pendiente) | [Domotique](docs/fr/domotique.md) | [Hausautomation](docs/de/hausautomation.md) |
| [Contributing](CONTRIBUTING.md) | [Contribuir](docs/CONTRIBUTING/CONTRIBUTING.es.md) | [Contribuer](docs/CONTRIBUTING/CONTRIBUTING.fr.md) | [Mitwirken](docs/CONTRIBUTING/CONTRIBUTING.de.md) |
| [Security policy](SECURITY.md) | [Política de seguridad](SECURITY.md) | (English) | (English) |
| [Changelog](CHANGELOG.md) | [Registro de cambios](CHANGELOG.md) | (English) | (English) |

The repo also includes [`PROMPT.md`](PROMPT.md): a paste-ready English prompt for Claude Code or another AI
agent that installs and verifies the project on a Windows PC.

## Project layout

```text
src/            Rust server: HTTP, keys, tunnel, sessions, mixer, radios, G HUB, Discord, LoL
web/            Tablet UI, editor and companion screens, all embedded in slabdeck.exe
android/        Tiny WebView app: full screen, normal app or (via setup) home screen + kiosk
scripts/        build-apk, setup, restore, autostart, AI alerts, packages.txt
i18n/           Interface translations (`es.json`, `en.json`; text looked up by key)
docs/           Guides (EN/ES/FR/DE), screenshots, build log and home-automation plan
PROMPT.md      Paste-ready prompt that installs the project with an AI agent
SECURITY.md    Threat model and how to report a vulnerability
CHANGELOG.md   Release notes for each version
deck.example.json
```

## Security

- `slabdeck.exe` binds **only** `127.0.0.1`. The tablet reaches it through `adb reverse`, not through the LAN.
- Buttons run exactly what is in **your** `deck.json`, never text sent by the tablet.
- Browser-origin POSTs are rejected unless the `Origin` is `http://127.0.0.1:8765`, so a random website cannot
  press keys or run commands.
- Any local process on your PC can call `/notify` and `/press`. Do not put anything in `deck.json` that you would
  not let a local program trigger.
- Personal files (`deck.json`, `discord.json`, `.env`, `discord-token.json`, `lol-skills.json`) are gitignored.
  Check [`SECURITY.md`](SECURITY.md) before publishing a fork.

## Reference tablet

| | |
|---|---|
| Model | Logoss L7-ET (`alps`, USB `0E8D:2008`) |
| SoC / RAM | MediaTek MT6735M, 32-bit / 2 GB |
| Android | 9 (API 28), reports “10” |
| Screen | 1024×600 |
| WebView | Chrome 79 |

The UI is intentionally ES5 and old CSS so it runs on Chrome 79 with a slow GPU. See the
[build log](docs/en/build-log.md) for measurements and dead ends.

## License

MIT. See [LICENSE](LICENSE). The clock digits use [Martian Mono](https://github.com/evilmartians/mono)
under the SIL Open Font License 1.1 ([web/fonts/OFL.txt](web/fonts/OFL.txt)).

SlabDeck isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially
involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or
registered trademarks of Riot Games, Inc. Discord and Logitech G HUB are trademarks of their owners; SlabDeck is not
affiliated with them.
