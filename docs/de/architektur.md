# Architektur

[README](../README/README.de.md) · [English](../en/architecture.md) · [Español](../es/arquitectura.md) · [Français](../fr/architecture.md) · **Deutsch**

Welches Teil was tut und wie sie miteinander reden. Für Installation und Konfiguration siehe das
[Projekt-README](../README/README.de.md); für das Warum hinter jeder Entscheidung das [Bauprotokoll](protokoll.md).

<p align="center">
  <img src="../assets/architecture.svg" alt="Tablet, USB-Tunnel, Rust-Server und lokale Integrationen" width="100%">
</p>

## Überblick

```
┌──────────── Tablet (Android) ────────────┐          ┌──────────────────── PC (Windows) ─────────────────────┐
│ SlabDeck-App (MainActivity)              │          │ slabdeck.exe  (Rust, 127.0.0.1:8765)                  │
│  └─ Vollbild-WebView                     │  USB     │  ├─ HTTP-Server (tiny_http) ← Routen, siehe unten     │
│      └─ lädt http://127.0.0.1:8765/      │ ───────► │  ├─ Tunnel-Thread:  adb reverse alle 3 s              │
│         (web/index.html, vom PC)         │  adb     │  ├─ Sitzungs-Thread: Sperre/Ruhe → Tablet-Bildschirm  │
│  └─ JS-Brücke "Deck" (Ruhe, Vibration)   │ reverse  │  ├─ Last-Thread:    CPU/RAM alle 2 s                  │
│  └─ DeckAdmin: Geräteinhaber, Kiosk      │          │  ├─ Akku-Thread:    Bluetooth alle 60 s               │
└──────────────────────────────────────────┘          │  └─ LoL-/Discord-Threads nach Bedarf                  │
                                                      └───────────────────────────────────────────────────────┘
        Andere Clients auf dem PC: Claude Code / Codex / OpenCode / curl ──► POST /notify
                                   slabdeck.exe edit (wry + WebView2)     ──► /editor, /config
```

Kernideen:

- **Der PC bestimmt, das Tablet zeichnet.** Die Android-App ist nur eine WebView; die ganze Oberfläche (`web/*.html`) ist
  mit `include_str!` in `slabdeck.exe` eingebacken. Design oder Tasten zu ändern erfordert nie eine Neuinstallation der App.
- **Nur USB.** `slabdeck.exe` lauscht auf `127.0.0.1`. `adb reverse tcp:8765 tcp:8765` lässt `127.0.0.1:8765` des Tablets
  den des PCs erreichen. Nichts wird zum Netzwerk geöffnet.
- **Geschobener Zustand.** Das Tablet hält eine `GET /events`-Verbindung offen (Server-Sent Events), der Server schickt
  das `/state`-JSON bei jeder Änderung; das Tablet zeichnet nur neu, was sich geändert hat. Kein Zustand auf dem Tablet:
  Fällt das Kabel weg, verbindet sich der Browser von selbst neu und alles ist wie vorher.
- **`deck.json` ist die Quelle der Wahrheit.** Sie wird bei jedem Lesen des Zustands neu gelesen, Änderungen (von Hand oder im Editor)
  erscheinen also sofort.

## Ablauf eines Tastendrucks

1. Du tippst eine Taste → `web/index.html` drückt sie sofort ein und sendet `POST /press/<seite>/<taste>[/<taste>…]`
   (Ordner fügen Indizes hinzu).
2. `main.rs` (`button_steps`) sucht diese Taste in `deck.json` und nimmt ihre `do`-Liste. **Es führt nie Text vom Tablet
   aus**, nur Indizes.
3. `run_steps` führt jeden Schritt der Reihe nach in einem anderen Thread aus (`key` → `keybd_event`, `open`/`cmd` → `cmd /C`,
   `adb`, `wait`, `notify`, `toast`, `focus`, `toggle`, `discord`). Reine Discord-Tasten laufen innerhalb der Anfrage selbst,
   damit das Symbol ohne Warten wechselt.
4. Das Tablet liest `/state`, sobald der Tastendruck beantwortet ist (spätere Änderungen schiebt `/events`).

Tasten mit `"view"` statt `"do"` berühren den PC nicht: Das Tablet öffnet einen anderen Bildschirm (`/mixer/ui`, `/lol/ui`…).

## Rust-Module (`src/`)

| Datei | Was sie tut |
|---|---|
| `main.rs` | Start, HTTP-Routen, gemeinsamer Zustand (`Shared`: Hinweise, Schalter, Fokus, Last). Liest `deck.json`, führt Schritte aus, drückt Tasten mit `keybd_event`, startet `adb` und `cmd` ohne Fenster. Enthält das Untermodul `session` (verstecktes Fenster, das Sperren/Ruhezustand/Herunterfahren von Windows empfängt) und `load` (CPU/RAM). Befehl `slabdeck.exe notify <Name>` für KI-Hinweise. |
| `battery.rs` | Akku verbundener Bluetooth-Geräte (Classic über `DEVPKEY_Bluetooth_Battery`, LE über GATT). |
| `editor.rs` | `slabdeck.exe edit`: öffnet `web/editor.html` in einem eigenen Fenster (`wry` + `tao`, WebView2; Fallback auf ein Browser-Fenster mit `--app`); `GET/PUT /config` prüft und speichert `deck.json` (Sicherung in `.bak`); `POST /hour12` speichert die 24H/12H-Wahl der Uhr auf dieselbe Weise. |
| `mixer.rs` | WASAPI-Lautstärkemixer: Master und einer pro App (gruppiert nach `.exe`). |
| `radios.rs` | Bluetooth und WLAN an/aus (WinRT `Windows.Devices.Radios`) und Verbinden gekoppelter Bluetooth-Geräte. |
| `discord.rs` | Lokales Discord-RPC (`\\.\pipe\discord-ipc-N`): stumm, taub, verlassen; Live-Zustand. Zugangsdaten in `discord.json`, Token in `discord-token.json`. |
| `lol.rs` | League-of-Legends-Bildschirm: Live Client Data API (`127.0.0.1:2999`, über `curl.exe -k`), importierter Build aus `ItemSets.json` (beliebige App), gelernte Skill-Reihenfolge (`lol-skills.json`), Data-Dragon-Cache in `lol-cache/`. |
| `ghub.rs` | Logitech G HUB über dessen lokalen Websocket (`ws://127.0.0.1:9010`): DPI, Abfragerate und Helligkeit. |
| `i18n.rs` | Oberflächensprache: liest `lang` aus `deck.json` (oder folgt Windows), liefert `/i18n.js` und übersetzt in Rust gebaute Meldungen. Wörterbücher liegen in `i18n/<code>.json` mit Schlüsseln wie `"mixer.title"`; ein in einer Sprache fehlender Schlüssel fällt auf Spanisch zurück (`es.json`, das vollständige), dann auf den Schlüssel selbst. |

## HTTP-Routen

| Route | Modul | Was sie tut |
|---|---|---|
| `GET /` | `main` | Tablet-Oberfläche (`web/index.html`). |
| `GET /state` | `main` | Seiten, Hinweise, Fokus, CPU/RAM, Akkus, `lol` aktiv. |
| `GET /events` | `main` | Dasselbe JSON, bei jeder Änderung geschoben (Server-Sent Events); das nutzt das Tablet. |
| `POST /notify` | `main` | Vollbild-Hinweis (Text oder `{"text"}`; `?from=ai` für KI-Hinweise). |
| `POST /press/<p>/<b>/…` | `main` | Führt die Schritte einer Taste aus. |
| `GET /editor`, `GET/PUT /config` | `editor` | Desktop-Editor und Konfiguration. |
| `POST /hour12?on=1\|0` | `editor` | 24H/12H-Schalter der Uhr: speichert `"hour12"` in `deck.json`. |
| `GET /weather` | `main` | Open-Meteo-Vorhersage für `location` (jetzt, 48 h stündlich, 2 Tage), vom PC abgerufen. |
| `GET /fonts/martian-mono.woff2` | `main` | Schrift der Uhrziffern (eingebettet). |
| `GET/POST /mixer`, `GET /mixer/ui` | `mixer` | Mixer. |
| `GET/POST /radios`, `/radios/bt`, `GET /radios/ui` | `radios` | Bluetooth / WLAN. |
| `GET/POST /ghub`, `GET /ghub/ui` | `ghub` | G HUB. |
| `GET /lol`, `/lol/ui`, `/lol/dd/<path>` | `lol` | LoL und seine Symbole. |
| `GET /i18n.js` | `i18n` | Wörterbuch und Helfer für die aktive Sprache. |

**Sicherheit:** Jede Anfrage, die kein `GET` ist und einen fremden `Origin` hat, bekommt 403; eine im Browser geöffnete
Website kann also keine Tasten drücken. Das Tablet sendet seinen eigenen `Origin`; `curl` und `slabdeck.exe notify` senden
keinen. `PUT /config` und `POST /hour12`, die `deck.json` schreiben, verlangen außerdem
`Host: 127.0.0.1:8765` (kein DNS-Rebinding).

## Hintergrund-Threads

| Thread | Takt | Was er tut |
|---|---|---|
| USB-Tunnel | 3 s | `adb reverse`; taucht das Tablet bei entsperrtem PC wieder auf, weckt er seinen Bildschirm. |
| Sitzung | Ereignisse | Sperren/Ruhe/Herunterfahren → `KEYCODE_SLEEP`; Entsperren/Fortsetzen → `KEYCODE_WAKEUP` (Schalter `lock_sync`). |
| Last | 2 s | CPU (`GetSystemTimes`) und RAM (`GlobalMemoryStatusEx`). |
| Akkus | 60 s | Liest `battery.rs`. |
| LoL | 1 s im Spiel | Fragt die Live Client API ab; ohne Spiel ein Verbindungsversuch alle 3 s. |
| Fokus | 1 pro Sitzung | Countdown und Hinweis am Ende. |

## Web-Oberfläche (`web/`)

Alles ES5 und altes CSS, weil die WebView des Tablets Chrome 79 ist. Keine Bibliotheken oder Downloads: Symbole sind SVG in
`index.html` (`var ICONS = {…};`, ein Format, das der Editor per Regex liest), und die Uhrziffern nutzen eine 7-KB-Teilmenge
von Martian Mono (`web/fonts/`, SIL OFL 1.1), eingebettet in die Binärdatei.

| Datei | Angezeigt auf | Was es ist |
|---|---|---|
| `index.html` | Tablet | Pult: wischbare Seiten, Tasten, Ordner, Uhr, Hinweise, CPU/RAM, Akkus. |
| `mixer.html` | Tablet | Lautstärkemixer. |
| `radios.html` | Tablet | Bluetooth und WLAN. |
| `lol.html` | Tablet | League-of-Legends-Bildschirm (öffnet sich bei Spielstart von selbst). |
| `ghub.html` | Tablet | Logitech-Maus und Beleuchtung. |
| `i18n.js` | Alle Seiten | Übersetzt statischen Text und Attribute an Ort und Stelle; Skripte nutzen `t("schlüssel", …)`. |
| `editor.html` | PC | Tasten-Editor im Stil des Stream Deck. |

## Android-App (`android/`)

- `MainActivity.java`: Vollbild-WebView (`IMMERSIVE_STICKY`), standardmäßig eine normale App; der activity-alias `.Home`
  (im Manifest deaktiviert, von `setup.ps1` aktiviert) macht sie zum Startbildschirm. Zurück verlässt die App, außer sie ist
  der Startbildschirm; Bildschirm immer an; antwortet der PC nicht, eine Seite „Warte auf den PC…“ und ein neuer Versuch
  alle 3 s. JS-Brücke `Deck` (`Deck.sleep()` → `lockNow()`, wenn der PC 60 s weg ist). `onResume` ruft `window.onWake()` auf.
- `DeckAdmin.java` + `res/xml/device_admin.xml`: Geräteadministrator / -inhaber für den Kiosk-Modus (`startLockTask`, ohne
  Statusleiste oder Sperrbildschirm) und `force-lock`.
- Ohne Gradle gebaut von `scripts/build-apk.ps1` (aapt2 → javac → d8 → zipalign → apksigner).

## Skripte (`scripts/`)

| Skript | Was es tut |
|---|---|
| `build-apk.ps1` | Baut `build/slabdeck.apk` ohne Gradle. |
| `setup.ps1` | Einmalig: entfernt die Apps aus `packages.txt`, installiert die App, macht sie zum Startbildschirm und Geräteinhaber (Kiosk). |
| `restore.ps1` | Macht `setup.ps1` rückgängig. |
| `packages.txt` | Zu entfernende Pakete (für das Referenz-Tablet gemacht). |
| `install-autostart.ps1` | Kopiert `slabdeck.exe` nach `%LOCALAPPDATA%\Programs\slabdeck` und startet es versteckt bei der Anmeldung. |
| `install-ai-alerts.ps1` | Richtet Claude Code, Codex und OpenCode so ein, dass sie bei Abschluss einen Hinweis senden. |

## Datendateien (im Pult-Ordner, in `.gitignore`)

| Datei | Was sie speichert |
|---|---|
| `deck.json` | Deine Seiten und Tasten (Fallback auf `deck.example.json`). `deck.json.bak` = vorherige Kopie des Editors. |
| `discord.json` / `discord-token.json` | Zugangsdaten deiner Discord-App und ihr Token. |
| `lol-skills.json` | Gelernte Skill-Reihenfolge pro Champion. |
| `lol-cache/` | Heruntergeladene Data-Dragon-Symbole und -Daten. |

## Abhängigkeiten

`tiny_http` (Server), `serde_json`, `tungstenite` (G-HUB-Websocket, ohne TLS) und, nur unter Windows, `windows`
(WinRT/Win32 von Microsoft). HTTPS zu LoL läuft über `curl.exe` von Windows statt über ein TLS-Crate.

## Bewusste Einschränkungen

- **Server nur für Windows.** Die PC-Seite nutzt `keybd_event`, WASAPI, WinRT-Funk und WTS-Sitzungsbenachrichtigungen.
- **Oberfläche aus der Chrome-79-Ära.** Die Referenz-WebView ist Chrome 79 auf einem MediaTek MT6735M. Die Oberfläche nutzt
  ES5, meidet `inset`, Flex-`gap` und `aspect-ratio` und animiert nur `transform`/`opacity`.
- **Push per Server-Sent Events statt Abfragen.** Auf dem Referenz-Tablet kostet jede neue Anfrage ~25 ms Hauptthread,
  `/state` alle 1,5 s abzufragen ruckelte deshalb. `EventSource` verbindet sich nach Ruhezustand oder Server-Neustart
  selbst neu; der Server liest den Zustand alle 200 ms pro offenem Tablet.
- **Der Tunnel wird abgefragt.** `adb reverse` wird alle 3 Sekunden mit einem kurzen `adb`-Prozess pro Durchlauf erneuert:
  einfach und robust für ein einzelnes Tablet.
- **Undokumentierte lokale APIs.** Discords RPC und der G-HUB-Websocket sind keine öffentlichen Verträge und können sich ändern.
- **Alles lokal.** Die einzigen Netzwerkaufrufe sind Open-Meteo (Wetter, vom PC) und Data Dragon (Symbole, vom PC).

## Bauen und prüfen

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

Einige Tests brauchen echte Hardware und sind mit `#[ignore]` markiert:

```powershell
cargo test lol -- --ignored --nocapture
cargo test radios -- --ignored --nocapture
```

Das Release-Profil ist auf Größe optimiert (`opt-level = "s"`, Symbole entfernt). Seiten sind mit `include_str!`
eingebettet, also muss der Server nach Änderungen an `web/` neu gebaut werden.

## Bekannte Grenzen

- Das Tablet muss für den Tunnel per USB angesteckt bleiben (außer du baust deinen eigenen WLAN-Weg).
- Das Tablet braucht kein WLAN: selbst das Wetter holt der PC.
- Discord-Sprachsteuerung funktioniert nur für den App-Besitzer und bis zu 50 Tester.
- League-Daten gibt es nur während einer Partie; außerhalb wartet der Bildschirm.
- Gegnerische Zauber-Timer werden absichtlich nicht angezeigt (Riots Regeln).
- G-HUB-Pfade können sich nach einem Update ändern; der Bildschirm zeigt dann den Fehler, statt zu raten.
