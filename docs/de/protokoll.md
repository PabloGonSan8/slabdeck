# Protokoll der Umwandlung

[README](../README/README.de.md) · [English](../en/build-log.md) · [Español](../es/registro.md) · [Français](../fr/journal.md) · **Deutsch**

Chronologisch. Jeder Schritt mit dem, was ausgeführt wurde und was herauskam, damit er sich auf einem anderen Tablet
wiederholen lässt.

## 2026-12-11 — Erkundung

- Tablet per USB verbunden. Windows sieht es als tragbares Gerät (MTP) `L7-ET`,
  `USB\VID_0E8D&PID_2008` → **MediaTek**-Chip, generische Seriennummer `0123456789ABCDEF`.
- `adb devices` → leer: USB-Debugging ist aus. Es muss von Hand am Tablet eingeschaltet werden (README Schritt 1).
- Entscheidung: das Betriebssystem nicht ersetzen (siehe README „Warum Android nicht ganz entfernen?“). Plan: Entrümpeln + Kiosk-Browser + Server auf dem PC.
- Server (`server.py`) und Oberfläche (`web/index.html`) auf dem PC geschrieben und getestet:
  - `/notify` mit JSON und Klartext, Umlaute in UTF-8 und cp1252 (PowerShell 5.1) OK.
  - `/state` liefert Hinweise und Tastenbeschriftungen; `/action/99` → 404.

## 2026-12-11 — USB-Debugging und Gerätedatenblatt

- Nach Aktivieren des Debuggings: `adb devices` → `unauthorized`, bis der Dialog am Tablet bestätigt ist.
- `getprop`: Hersteller `alps` (generisches MediaTek), Marke **Logoss**, Modell **L7-ET**, SoC **mt6735m**, `armeabi-v7a` (32 Bit).
- Behauptet Android **10**, aber `ro.build.version.sdk=28` → in Wahrheit **Android 9**. Typisch für billige Tablets.
- 1024×600, 190 dpi, „2 GB“ RAM, 11 GB `/data`. 130 Pakete (122 System).

## 2026-12-11 — Verdächtige Apps gefunden

| Paket | Warum |
|---|---|
| `com.fe2bu1.wh` | Zufälliger Name. **Installiert von `com.android.gallery3d`** (die Galerie installiert keine Apps): vorinstallierter Dropper. |
| `com.android.non.szcz` | Gibt sich als System-App aus, liegt aber in `/data/app`. Startet beim Booten (`RECEIVE_BOOT_COMPLETED`) + Internet. |
| `com.adups.fota` | Adups-Updater, bekannt dafür, Nutzerdaten nach China zu senden. |
| `com.example` (`/system/app/AutoDialer`) | „Auto-Wähler“ mit einem Vorlagen-Paketnamen. |
| `com.sprd.factorymode` | Spreadtrum-App auf einem MediaTek-Chip: Firmware von einer anderen Platine wiederverwendet. |

Verwendeter Befehl: `adb shell dumpsys package <pkg> | grep -E 'installerPackageName|codePath|firstInstallTime|granted=true'`.

## 2026-12-11 — Entrümpeln

- `scripts/debloat.ps1` → 53/54 Pakete aus `scripts/packages.txt` mit `pm uninstall -k --user 0` entfernt.
- `com.google.android.gms` scheitert mit `DELETE_FAILED_DEVICE_POLICY_MANAGER` (es ist wegen *Mein Gerät finden* ein
  Geräteadministrator). `dpm remove-active-admin` über ADB → `SecurityException` (geht nur bei Test-Admins).
  Lösung: `pm disable-user --user 0 com.google.android.gms` funktioniert.
- Nutzer-Apps (WhatsApp, Instagram, ChatGPT, Canva) vollständig deinstalliert: Das Tablet wird reines Pult.
- Ergebnis: 73 Pakete, 0 von Drittanbietern.

## 2026-12-11 — Pult auf dem Tablet

Probleme und Lösungen:
1. **Sperrbildschirm** verdeckte Chrome → `locksettings set-disabled true`.
2. **Chrome: „wird immer wieder beendet“** + Pult zeigt „keine Verbindung zum PC“. Der Tunnel war in Ordnung (`nc 127.0.0.1 8765`
   vom Tablet → offen). Wahre Ursache: wenig RAM, Logcat voller `lowmemorykiller: Unable to free enough memory`.
   Verbrauch: GMS ~200 MB, Google-Tastatur ~100 MB, Chrome mit 5 Tabs.
   → GMS deaktiviert, Tastatur entfernt, `pm clear com.android.chrome` + Flags zum Überspringen des Erststarts
   (`/data/local/tmp/chrome-command-line` + `am set-debug-app --persistent`). MemAvailable 463 → 551 MB.
3. **Chrome 79** (2019): kennt CSS `inset` nicht → Hinweis nur auf halbem Bildschirm. Auf `top/left/right/bottom` umgestellt.
4. **Vollbild**: `settings put global policy_control immersive.full=com.android.chrome` blendet die Systemleisten aus; ein
   `input tap` in `connect.ps1` löst `requestFullscreen()` aus (blendet die Adressleiste aus) und schaltet Audio frei.

Getestet: Hinweis vom PC → Tablet grün im Vollbild; Antippen → schließt; Taste „Testhinweis“ am Tablet → Befehl am PC →
neuer Hinweis am Tablet.

## 2026-12-11 — Echte Tasten (inspiriert von Touch Portal)

Als Referenz angesehen:
- **StreamDeck-Android** (wyattissoquiet-byte): das Gegenteil, verbindet ein physisches Elgato *mit* Android. Passt nicht.
- **Touch Portal**: sehr nah an der Idee, aber die Gratisversion hat 2 Seiten mit 4×2, der Rest kostet, und es braucht den
  Play Store (hier entfernt, um RAM zu sparen).

Eigenes gebaut: Seiten, Tasten mit mehreren Aktionen (`key`, `open`, `cmd`, `wait`, `notify`, `focus`), Fokus-Modus mit
Countdown. Konfiguration in `deck.json`.

## 2026-12-11 — Rust-Server

`server.py` → `src/main.rs`. Eine einzige `deck.exe`, Oberfläche mit `include_str!` eingebettet. Tasten mit `keybd_event`
(direktes FFI zu user32, ohne Windows-Crates). Clippy `pedantic` ohne Warnungen, 7 Tests.
Der Server hält auch den Tunnel aufrecht: Er führt alle 3 s `adb reverse tcp:8765 tcp:8765` aus.

Testfehler: Beim Simulieren eines Wischens mit `adb shell input swipe` behandelte Chrome es als Scrollen und brach die
Berührung ab (`touchcancel`, nie `touchend`), also wechselte die Seite nicht. Das nächste `input tap` traf die Taste
„PC sperren“ auf Seite 1. Lösung: `touch-action: none` auf `body`. Lehre: In Tests nur Tabs oder harmlose Tasten antippen.

## 2026-12-11 — Design und Uhr

- Tasten sehen wie echte Tasten aus (Unterkante, sinken beim Drücken ein) mit farbiger LED statt farbiger Hintergründe.
- Liniensymbole als SVG direkt im HTML gezeichnet (nichts wird heruntergeladen) statt Emoji.
- Uhransicht: graphitfarbenes Analogzifferblatt mit gelbem Sekundenzeiger, Stadt, Datum, aktuelles Wetter, Höchst-/Tiefstwert,
  Sonnenauf- und -untergang (Open-Meteo, ohne Schlüssel). Öffnet sich per Taste oder nach 60 s ohne Berührung.

## 2026-12-11 — Eigene App als Startbildschirm

- `android/`: eine Activity mit Vollbild-WebView (`IMMERSIVE_STICKY`), Kategorie `HOME`, Bildschirm immer an, Zurück
  deaktiviert. Antwortet der PC nicht, graphitfarbener leerer Bildschirm und neuer Versuch alle 3 s.
- `scripts/build-apk.ps1`: aapt2 → javac → d8 → zipalign → apksigner, ohne Gradle. Das `JAVA_HOME` des PCs zeigte auf einen
  nicht existierenden Ordner (`D:\AndroidStudio\jbr`); das Skript leitet es bei Bedarf aus `javac` ab.
- `cmd package set-home-activity dev.deck.tablet/.MainActivity` → das Tablet bootet direkt ins Pult.
- `settings put secure immersive_mode_confirmations confirmed` → entfernt den Hinweis „Vollbildmodus“.
- Chrome zeigte ein Popup „Google Play-Dienste aktivieren“ → `heads_up_notifications_enabled 0`.
- Das Boot-Logo (Logoss) liegt in der Boot-Partition: ohne Root nicht entfernbar.

`debloat.ps1` + `connect.ps1` → `setup.ps1` (einmalig). Beim Anstecken des Tablets ist nichts mehr nötig.

## 2026-12-11 — Hinweise von jeder KI

Auf dem PC gefundene KIs: Claude Code, Codex (nur `~/.codex`, keine CLI im PATH), OpenCode 2.3.2.
Copilot CLI ist nicht installiert (nur der VS-Code-*Shim*), daher nicht eingerichtet.

- `deck.exe notify <Name>`: minimaler HTTP-Client mit `TcpStream` (2 s Timeout, scheitert nie laut).
  Ignoriert zusätzliche Argumente, weil Codex ein JSON ans Ende des `notify`-Befehls hängt.
- KI-Hinweise gehen an `/notify?from=ai`; die Taste `{"toggle": "ai_alerts"}` schaltet sie stumm.
- `scripts/install-ai-alerts.ps1` kopiert die exe nach `%LOCALAPPDATA%\Programs\deck` (sonst scheitert `cargo build` bei
  laufendem Server, weil Windows die `.exe` sperrt) und richtet jede KI idempotent ein.
- OpenCode 2: lokale Plugins gehören nach `~/.config/opencode/plugins/`; nutzt `ctx.event.subscribe({types:["session.idle"]})`
  plus ein V1-`server()` zur Kompatibilität.
- Problem: `.ps1`-Dateien in UTF-8 ohne BOM zeigen in PowerShell 5.1 kaputte Sonderzeichen → mit BOM gespeichert.

Getestet: Claudes Hinweis kommt an (21 ms); mit ausgeschalteter Taste wird der von Codex verworfen; eingeschaltet kommt der
von OpenCode an.

## 2026-12-11 — Kiosk-Modus

- App mit `DeviceAdminReceiver` + `android:testOnly="true"` (Installation mit `adb install -t`).
- `dpm set-device-owner dev.deck.tablet/.DeckAdmin` → `Success`, obwohl das Tablet noch ein Google-Konto hat
  (mit deaktiviertem GMS zählt es offenbar nicht).
- Als Inhaber: `setLockTaskPackages` + `startLockTask()`, `setStatusBarDisabled`, `setKeyguardDisabled`.
- Geprüft: `mLockTaskModeState=LOCKED`; Home, Letzte Apps und Herunterwischen der Leiste verlassen die App nicht.
- Ausstieg: `dpm remove-active-admin` (geht wegen `testOnly`) oder `restore.ps1`.

## 2026-12-11 — Bluetooth-Akku neben der Uhrzeit
- `src/battery.rs` liest den Akku verbundener Bluetooth-Geräte genauso wie
  [Wireless Battery Monitor](https://github.com/PabloGonSan8/windows-wireless-battery-monitor):
  Classic über `DEVPKEY_Bluetooth_Battery` (Hands-Free-Profil), Low Energy über den GATT-Battery-Dienst.
- Der Server liest ihn alle 60 s in einem eigenen Thread und sendet ihn in `GET /state` als `batteries: [{name, level, kind}]`.
- Das Tablet zeichnet eine Pille pro Gerät (Symbol + %) rechts neben der Uhrzeit; rot bei ≤ 20 %.
  Ohne verbundene Geräte wird nichts angezeigt.
- Neue reine Windows-Abhängigkeit: Crate `windows` (kostenlos, von Microsoft).

## 2026-12-11 — Flüssige Oberfläche, Ordner, mehr Tasten und ein Tablet, das dem PC folgt

**Das Tablet folgt dem PC** (`src/main.rs`, Modul `session`):
- Verstecktes *Top-Level*-Fenster (*message-only*-Fenster bekommen keine Herunterfahr- oder Energiebenachrichtigungen) +
  `WTSRegisterSessionNotification`. `WTS_SESSION_LOCK/UNLOCK` → `adb shell input keyevent KEYCODE_SLEEP/WAKEUP`.
- `WM_QUERYENDSESSION` (Herunterfahren) und `PBT_APMSUSPEND` (Ruhezustand) → Bildschirm aus; `PBT_APMRESUMESUSPEND` → an,
  wenn die Sitzung nicht gesperrt ist.
- Der USB-Tunnel-Thread weckt das Tablet jedes Mal, wenn es wieder auftaucht (Start von `deck.exe`, Kabel angesteckt), sofern
  der PC entsperrt ist.
- `adb` immer mit Zeitlimit (Windows gibt beim Herunterfahren ~5 s) und ohne Fenster (`CREATE_NO_WINDOW`).
- Schalter `lock_sync` neben `ai_alerts` (Liste `TOGGLES`).
- `svc power stayon usb` verhindert `KEYCODE_SLEEP` nicht: Es betrifft nur das Inaktivitäts-Timeout.

**Server:** Schritte `adb` und `toast`; Fehler und kurze Meldungen erscheinen als *Toast*, nicht im Vollbild.
Notizen werden mit aufsteigenden IDs auf 20 begrenzt (vorher wuchs der `Vec` unbegrenzt). CPU/RAM-Last mit
`GetSystemTimes` und `GlobalMemoryStatusEx` alle 2 s. Ordner: `/press/<seite>/<taste>/<taste>/…`.

**Oberfläche (`web/index.html`):**
- Seiten in einem Streifen, der dem Finger folgt (`translate3d`), federt an den Rändern, wechselt nach Distanz oder
  Geschwindigkeit; die Tab-Pille gleitet mit dem Finger.
- Tasten im physischen Stil: sinken beim Berühren ein (`pointerdown`, ohne auf `click` zu warten), Welle vom Berührungspunkt,
  kurze Vibration. Nur `transform` und `opacity` werden animiert (GPU), damit es auf dem Tablet flüssig bleibt.
- Das Raster wird nicht mehr bei jeder Abfrage neu gebaut: Nur Klassen ändern sich, wenn sich der Zustand ändert.
- `"hold": true`: ~0,65 s halten mit Fortschrittsbalken; kurzes Tippen zeigt „Zum Bestätigen halten“.
- Ordner im Stream-Deck-Stil: Der Ordner öffnet sich zoomend aus der gedrückten Taste, *Zurück* als erste Taste, Pfad oben,
  Wischen nach rechts = zurück, gleiche Zeilen wie die Ursprungsseite.
- Uhr: Sekundenzeiger mit Quarz-„Tick“ (federnder Übergang); aufsummierte Winkel, damit er bei 59→0 nicht zurückdreht.
- Vollbild-Hinweise mit sanftem Einblenden; Toasts unten.
- Mit Playwright (1024×600) gegen einen Mock-Server getestet: Ordner, Zurück, Wischen und dass ein kurzes Tippen auf
  *Herunterfahren* nichts auslöst. JS mit `node --check` geprüft, keine Syntax nach ES5.

**Android-App v2** (parallel von einer anderen Sitzung gebaut):
- JS-Brücke `Deck.sleep()` → `DevicePolicyManager.lockNow()`, damit das Tablet von selbst schläft, wenn der PC 60 s verschwindet.
- `onResume` ruft `window.onWake()` auf (schließt Ordner und kehrt zu den Tasten zurück).
- Ohne PC: eingebaute Seite „Warte auf den PC…“ statt `about:blank`; ein einziger neuer Versuch alle 3 s.
- Nativer Hintergrund `#07090C`, kein Overscroll. `<force-lock />` in `device_admin.xml`, Berechtigung `VIBRATE`.
- Android lädt Admin-Richtlinien bei Neuinstallation mit `-r` nicht neu: `force-lock` ist erst nach einem Tablet-Neustart aktiv.
- `setup.ps1`: `animator_duration_scale` auf 1 (mit 0 kann die WebView `prefers-reduced-motion` aktivieren).
- `scripts/install-autostart.ps1`: kopiert die exe nach `%LOCALAPPDATA%\Programs\deck` und legt eine versteckte `Deck.lnk` im Autostart an.

**Neue Tasten** (`deck.example.json`): 4 Seiten (Principal, Ventanas, Apps, Sistema) mit den Ordnern
Fokus (15/25/50/90), Discord (F13–F15 in Discord belegt), Tablet (Helligkeit, folgt dem PC) und Energie
(Ruhezustand, Neustart, Herunterfahren, Abbrechen).

**Desktop-Editor** (`src/editor.rs`, `web/editor.html`, von einer anderen Sitzung gebaut):
- Neuer Desktop-Editor im Stream-Deck-Stil: `deck.exe edit` (oder „Deck Editor“ im Startmenü) öffnet ein Fenster, um Seiten und Tasten per Ziehen umzuordnen.
- Bearbeitet Text, Symbol (derselbe SVG-Satz wie am Tablet oder ein Emoji), Farbe, Typ (Aktionen, Ordner, Uhr), „zum Aktivieren halten“ und die Aktionsliste.
- Die Taste „Aufnehmen“ erfasst die Tastenkombination von der Tastatur; „Testen“ führt die gespeicherte Taste am PC aus.
- Speichert in deck.json nach Prüfung auf dem Server (lehnt unbekannte Schlüssel, Schalter oder Schritte ab) und behält eine Kopie in deck.json.bak; das Tablet aktualisiert sich selbst.
- Sicherheit: Nur der Editor selbst (Host/Origin 127.0.0.1:8765) darf die Konfiguration schreiben, weil eine Taste Befehle ausführen kann.
- Keine neuen Abhängigkeiten: nutzt das mit Windows gelieferte Edge im Modus --app.
- Der Editor liest `var ICONS = {` … `\n};` aus `web/index.html` per Regex: dieses Format beibehalten.

**Sicherheit:** Vorher konnte jede im Browser geöffnete Website `POST /press/...` senden (eine „einfache“ Anfrage ohne
CORS-Preflight) und Tasten drücken oder Befehle ausführen. Jetzt bekommt alles, was kein `GET` mit fremdem `Origin` ist, 403.
Das Tablet sendet seinen eigenen `Origin`; `curl` und `deck.exe notify` senden keinen und funktionieren weiter.

**Inbetriebnahme (2026-12-11):**
- `install-autostart.ps1` ausgeführt; Pult über `Deck.lnk` gestartet (versteckt, ohne Konsole).
- Sperrtest ohne den PC zu sperren: `PostMessage(hwnd, WM_WTSSESSION_CHANGE, 7/8)` an das Fenster `DeckSessionWatch` →
  Tablet `mWakefulness=Asleep` und dann `Awake` mit der App im Vordergrund. (Vorsicht: In PowerShell übergibt
  `FindWindow("DeckSessionWatch", $null)` `""` als Titel und findet es nicht; `EnumWindows` nutzen.)
- Beim Neustart des Tablets erschien die Auswahl der „Home-App“: `cmd package set-home-activity` hatte die Neuinstallation
  nicht überlebt. Behoben mit `cmd package set-home-activity dev.deck.tablet/.MainActivity` + `KEYCODE_HOME`.
- Neustarten aktiviert `force-lock` NICHT: Android 10 speichert Admin-Richtlinien bei der Aktivierung
  (`DeviceAdminInfo.writePoliciesToXml`). Er muss entfernt und erneut zum Inhaber gemacht werden:
  `dpm remove-active-admin dev.deck.tablet/.DeckAdmin` + `dpm set-device-owner dev.deck.tablet/.DeckAdmin`.

- Erledigt: `remove-active-admin` + `set-device-owner` → `policies: force-lock`, Kiosk wieder `LOCKED`.
  Getestet: Pult 75 s gestoppt → Tablet `Asleep`; Pult wieder gestartet → `Awake`.
- Symbol `discord` (gefülltes Logo von Simple Icons, CC0) auf dem Discord-Ordner, offizielle Farbe `#5865F2`.

**Lautstärkemixer auf dem Tablet** (`src/mixer.rs`, `web/mixer.html`, von einer anderen Sitzung gebaut):
- „Mixer“ öffnet nicht mehr die PC-Einstellungen: Es öffnet einen Bildschirm am Tablet mit der Master-Lautstärke und einem Regler für jede App, die Ton abspielt (Discord, Spotify, Browser…), wie der Windows-Mixer.
- Jeder Kanal hat einen Stummschalter; einen stummen Kanal hochziehen hebt die Stummschaltung auf.
- Backend in src/mixer.rs mit den Windows-Audio-APIs (WASAPI: IAudioEndpointVolume + ISimpleAudioVolume-Sitzungen), ohne neue Abhängigkeiten.
- Tasten mit „view“ öffnen Tablet-Bildschirme; Tasten mit „do“ führen Aktionen am PC aus. Der Editor bietet beide Typen an.
- `POST /mixer` liegt hinter derselben `Origin`-Prüfung wie `/press`.

**Discord über RPC** (`src/discord.rs`, von einer anderen Sitzung gebaut):
- Discord-Tasten nutzen nicht mehr F13-F15: Sie sprechen mit Discord über dessen lokales RPC (`\\.\pipe\discord-ipc-N`), ohne neue Abhängigkeiten.
- Sie zeigen den Live-Zustand: rot durchgestrichenes Mikro bei Stummschaltung, durchgestrichene Kopfhörer bei Taubschaltung, rotes Telefon im Kanal (sonst grau).
- Du musst deine eigene App im Discord Developer Portal registrieren (kostenlos) und client_id/client_secret in discord.json eintragen; beim ersten Mal fragt Discord nach „Autorisieren“.
- Das Token wird in discord-token.json gespeichert und erneuert sich selbst; beide Dateien stehen in .gitignore.

**Flüssigkeit auf dem Tablet** (`web/index.html`):
- Gemessen mit `adb shell top`: der WebView-Renderer bei ~91 % CPU, ohne etwas zu berühren (MT6735M).
- Ursachen (gemessen mit `dumpsys gfxinfo`, `top -d 10` und den WebView-DevTools über `adb forward`):
  - Die Uhrzeiger (selbst versteckt) hatten eine `transition`, die jede Sekunde neu startete; in SVG zeichnet das im Haupt-Thread neu → ~55 Bilder/s ohne Pause.
  - Die CPU/RAM-Balken animierten 0,9 s bei jeder 1,5-s-Abfrage → fast immer in Animation.
  - `transform: translate3d(0,0,0)` auf jeder Taste → 55 GPU-Ebenen (8,6 Bildschirme an Textur) für eine Mali-T720.
- Lösung: Zeiger ohne Übergang und nur bei sichtbarer Uhr; Balken mit 0,25 s; Tasten ohne erzwungene Ebene (10 Ebenen übrig).
  `refreshKeys` schreibt nur die Klasse der Tasten neu, die sich ändern.
- Ergebnis: Leerlauf ~200 % → ~3 % CPU (Tasten); Uhr ~130 % → ~30 %. Bilder im Leerlauf: ~55/s → ~5/s.
- Die Android-App aktiviert `WebView.setWebContentsDebuggingEnabled(true)`: Mit dem Tablet an USB öffnet `chrome://inspect`
  am PC die DevTools des Pults (zum Messen oder Debuggen).
- Der Bluetooth-Akku erscheint auch in der Uhransicht (`#cbat`, dieselben Pillen wie in der Leiste).

**Schnelleres Discord am Tablet:**
- Vorher stellte der Druck den Befehl nur in die Warteschlange und das Tablet fragte nach 250 ms erneut ab (oder wartete
  1,5 s, wenn schon eine Abfrage lief), also dauerte es, bis das durchgestrichene Mikro erschien.
- `/press` führte die Schritte in einem eigenen Thread aus und antwortete sofort (2 ms), das Warten war also nutzlos: Jetzt
  laufen reine Discord-Tasten innerhalb von `/press` selbst (gemessen: ~25 ms und `/state` trägt schon das neue Symbol).
- `discord::act` wartet jetzt (max. 2 s), bis Discord die Änderung übernimmt, und liest den Zustand neu; das Tablet fragt
  `/state` ab, sobald der PC antwortet, und wiederholt, falls schon eine Abfrage lief, wenn diese endet.
- Wirklich sofort: `/state` sendet für jede Discord-Taste `flip` (wie sie nach dem Drücken aussehen wird) und das Tablet
  zeichnet das beim Antippen, ohne auf den PC zu warten. Symbol und Farbe wechseln an Ort und Stelle (vorher baute jede
  Änderung den Ordner neu und spielte die Einblendanimation von 0,42 s erneut ab). Eine vor dem Antippen gesendete Abfrage
  wird verworfen, damit sie die Änderung nicht rückgängig macht.
- `.env` (mit `DISCORD_CLIENT_ID` / `DISCORD_CLIENT_SECRET`) zu `.gitignore` hinzugefügt; `discord.json` wurde daraus erzeugt.

## 2026-12-11 — Bluetooth und WLAN vom Tablet
- Vorher öffneten die Tasten *Bluetooth* und *Netzwerk* die Windows-Einstellungen am PC. Jetzt öffnen sie `/radios/ui`
  (`web/radios.html`) am Tablet: zwei große Schalter, die die Funkmodule des PCs an-/ausschalten.
- `src/radios.rs` nutzt WinRT `Windows.Devices.Radios` (Feature `Devices_Radios`): `GET /radios` → `{"bluetooth", "wifi"}`
  (`null` = kein Adapter), `POST /radios` `{"kind", "on"}`.
- In `deck.json` öffnet eine Taste mit `"view": "radios"` diesen Bildschirm.
- Lesen prüfen, ohne etwas anzufassen: `cargo test radios -- --ignored --nocapture`.

**Editor repariert und neu gestaltet (2026-12-11):**
- `deck edit` öffnete nichts: Es suchte `msedge` und dieser PC hat kein Edge (das versteckte `cmd` scheiterte still).
  Jetzt probiert es Edge, Chrome und Brave (in Program Files, Program Files (x86) und LOCALAPPDATA) mit `--app`; gibt es
  keinen, öffnet es die URL im Standardbrowser.
- Symbole erschienen als Text („prev“, „lock“): Der Editor wertete `var ICONS = {…}` ohne die gemeinsamen Teile aus
  (`var SPK/SCR/SUN = '…';`) und scheiterte mit `SPK is not defined`. Jetzt holt er auch diese `var X = '…';`-Zeilen.
- Neues Design: Editor-Tasten nutzen dieselben Materialien wie das Tablet (erhabene Taste, Symbol auf farbigem Grund, Pfeil
  bei Ordnern, Ring bei „hold“), in einem Tablet-Rahmen; Live-Vorschau der gewählten Taste; Bedienfeld in Karten
  (Aussehen / Was sie tut / Aktionen); animierte Hinweise.

**Ruckeln am Tablet beim Drücken (gemessen, nicht Java):**
- Die Android-App erzeugt nur eine WebView (Chrome 79); alles Sichtbare ist `web/index.html`. Ein Neuschreiben in Rust würde
  nichts ändern: Die WebView zeichnet. Das Tablet ist sehr knapp: MT6735M (4×A53 mit 1 GHz), GPU Mali-T720, 2 GB.
- Messen (wiederholbar): `adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>` (pid = `adb shell pidof
  dev.deck.tablet`), mit CDP verbinden (`http://127.0.0.1:9222/json`), nur die Optik eines Drucks simulieren (Klasse
  `down`, ohne `/press`) und `adb shell dumpsys gfxinfo dev.deck.tablet` lesen (vorher `reset`).
- Ergebnis: Jede Animation in einer Taste (Einsinken mit Übergang, animierter Schatten, Welle, Symbol-Hüpfer, LED) zeichnet
  die Taste in der 4-Seiten-Ebene jedes Bild neu, mit 20-30 ms pro Bild: ~17 fps und 85-90 % langsame Bilder.
- Lösung: Tasten wechseln den Zustand sofort (sie sinken weiter ein, zünden die LED usw., aber ohne Animation); Welle und
  Hüpfer entfernt. Pro Druck von ~50 langsamen Bildern auf ~4, und der Haupt-Thread bleibt frei (88 → ~220 rAF im selben
  Test). Seitenwischen, Öffnen von Ordnern und der „hold“-Balken bleiben.

## Bildschirme ohne Scrollen
- Editor (`web/editor.html`): Das Vorschau-Tablet nimmt die übrige Höhe (Zeilen `minmax(72px, 1fr)` statt `aspect-ratio`),
  also kein Scrollen außer in sehr kleinen Fenstern (dann nur das Raster). Das rechte Feld lässt die doppelte Vorschau weg
  (die Taste im Raster aktualisiert sich schon live), setzt den Wert jeder Aktion in eine eigene Zeile (vorher lief er
  rechts über) und verdichtet bei Höhe ≤ 820 px Karten, Symbole und Beschriftungen.
- Mixer (`web/mixer.html`): Die Kanäle teilen sich die Breite; waagerechtes Scrollen nur, wenn jeder < 84 px wäre.
- Kleine Fenster: schmalere Spalten unter 1100/900 px Breite; bei Höhe ≤ 640 px Mini-Tasten, eine Symbolzeile und keine
  Kürzelhilfe; bei Höhe ≤ 540 px wird das Emoji-Feld ausgeblendet.
- Auch bei 846×505 und 1000×600 geprüft. Mit Playwright bei 1280×680, 1280×720, 1366×768, 1600×900 und 1920×1080 geprüft: kein Scrollen (außer der Symbolliste).
- Die Seiten stecken in der Binärdatei (`include_str!`): Nach Änderungen `cargo build --release` und
  `scripts\install-autostart.ps1` bei gestopptem Pult.

## 2026-12-11 — League-of-Legends-Bildschirm
- **Woher der Build kommt:** Beim Import schreibt iTero ein Item-Set namens „iTero: Champion Set“ in
  `<League>\Config\ItemSets.json` (Blöcke *Starting Items*, *Item Build*, *Alternate Items* und *Potions & Optionals*).
  Die Skill-Reihenfolge steht nirgends: weder in `ItemSets.json` noch in `%APPDATA%\the-itero-ai-coach\config.json`, das nur
  ARAM-Builds speichert. Deshalb lernt das Pult deine: `src/lol.rs` vergleicht Q/W/E/R-Stufen zwischen Abfragen und
  speichert die Reihenfolge pro Champion in `lol-skills.json`. Es lernt nur, wenn es die Partie von Anfang an sieht. Die
  Reihenfolge dieser Partie ersetzt die gespeicherte so weit sie reicht, der Rest bleibt.
- **Live-Daten:** Ein Thread fragt jede Sekunde `https://127.0.0.1:2999/liveclientdata/allgamedata` ab. Er nutzt
  `curl.exe` von Windows mit `-k`, weil das Zertifikat von Riot selbstsigniert ist; so ist kein TLS-Crate nötig.
  Ohne Spiel ist der Port zu und es kostet nur einen lokalen Verbindungsversuch alle 3 s, ohne einen Prozess zu starten.
- **Symbole:** `/lol/dd/<path>` liefert den Data-Dragon-Pfad. Beim ersten Mal lädt er ihn nach `lol-cache/` und liefert ihn
  danach von dort, in einem eigenen Thread, damit `/state` nicht langsamer wird. Akzeptiert nur Pfade mit `[A-Za-z0-9._/-]` und ohne `..`.
- **Automatisches Öffnen:** `/state` trägt `"lol": true/false`. Das Pult öffnet `/lol/ui` bei Spielstart. Beim Zurückgehen
  mit der Taste *Pult* nutzt es `/#nolol`, damit es nicht wieder öffnet, weil die WebView keinen DOM-Speicher aktiviert hat.
- **Geprüft:** Rust-Tests (gelernte Reihenfolge, Zusammenführen mit der gespeicherten, sichere Pfade). `cargo test lol -- --ignored`
  lädt die echte Version und ein Symbol und liest `ItemSets.json`. Die Seite, mit Playwright bei 1280×800 mit einer
  Fake-Partie und den echten Symbolen gerendert: keine Fehler und keine kaputten Bilder.
- **Ziel-Timer:** Das sind Konstanten oben im Skript von `web/lol.html` (Drache bei 5:00 und alle 5 Min, Ahnendrache alle
  6 Min, Baron bei 20:00 und alle 6 Min, Inhibitoren 5 Min). Ändert Riot die Karte, dort anpassen.

## 2026-12-12 — LoL: Timer für gegnerische Beschwörerzauber entfernt
- Riots App-Richtlinien verbieten, Abklingzeiten gegnerischer Beschwörerzauber anzuzeigen, daher sind die Flash-&-Co.-Tasten
  entfernt (und `summoner.json` wird nicht mehr geladen).
- Stattdessen zeigt jeder Gegner sein Gold in Items (Summe von Data Dragons `gold.total`) und seinen CS, mit dem Unterschied
  zu dir. Das ist dieselbe Information wie die Anzeigetafel im Spiel (Tab), nur vorberechnet. Dein Lane-Gegner ist markiert
  (gleiche `position`) und der reichste Gegner bekommt, wenn er vor dir liegt, einen roten Rahmen.
- Geprüft mit Playwright bei 1280×800 und einer Fake-Partie: keine Fehler und kein Überlauf.

## 2026-12-12 — Logitech-G-HUB-Bildschirm
- **Wie es mit G HUB spricht:** G HUB hat keine öffentliche API, aber `lghub_agent.exe` liefert seine eigene Oberfläche über
  einen lokalen Websocket, `ws://127.0.0.1:9010` (Subprotokoll `json`). Nachrichten sind `{msgId, verb: GET|SET, path, payload}`.
  Die Pfade stammen aus den Strings in `C:\Program Files\LGHUB\resources\app.asar`. Undokumentiert: Ein G-HUB-Update kann
  sie ändern. Vorsicht: Hat eine Nachricht `"payload": null`, antwortet G HUB nie.
- **Was es steuert (`src/ghub.rs`, `web/ghub.html`, Taste `"view": "ghub"`):**
  - DPI: die Stufen aus der Tabelle des aktiven Profils. Es ändert `activeDpi` auf der Karte der Mauseinstellungen
    (`GET/SET /card`, deren ID aus `/profiles` + `/profile/active` kommt, Slot `<prefix>_mouse_settings`).
  - Abfragerate: `reportRate.value` auf derselben Karte. Die Optionen kommen aus `/mouse/<id>/info`.
  - Helligkeit jedes beleuchteten Geräts: `/lighting/<id>/brightness`, von 0 bis 1. *Aus* = Helligkeit 0.
- **Neue Abhängigkeit:** `tungstenite` (Websocket-Client, ohne TLS).
- **Geprüft:** `cargo test ghub -- --ignored` liest den echten Zustand (G502 HERO) und schreibt dieselben Werte zurück.
  Vorher von Hand: DPI und Helligkeit ändern und zurücksetzen hat funktioniert. Die Seite, in Headless-Chromium bei 1280×800 gerendert.

## 2026-12-12 — Neuer Name: SlabDeck
- „DeckDroid“ gab es schon auf GitHub (ein Termux-Wrapper für Cyberdecks, Waydroid auf dem Steam Deck) und „DroidDeck“ ist
  eine Android-App im Stream-Deck-Stil. „SlabDeck“: 0 GitHub-Repos, frei auf crates.io und keine Produkte mit dem Namen.
- Änderungen: Crate und Binärdatei (`slabdeck.exe`, `slabdeck edit`), Android-Paket `dev.slabdeck.tablet` (Beschriftung *SlabDeck*),
  `build/slabdeck.apk`, `%LOCALAPPDATA%\Programs\slabdeck`, `SlabDeck.lnk` / *SlabDeck Editor*, Plugin `slabdeck-notify.js`.
- Unverändert: `deck.json`, `DeckAdmin`, die JS-Brücke `Deck` und Port 8765. Frühere Einträge dieses Protokolls nutzen die alten Namen.
- Migration: `install-autostart.ps1` entfernt die alten Verknüpfungen, `install-ai-alerts.ps1` richtet KI-Hinweise auf die
  neue exe aus und `setup.ps1` entfernt `dev.deck.tablet` vor der Installation (es passt nur ein Geräteinhaber).

## 2026-12-12 — App oder Betriebssystem, deine Wahl
- Nicht jeder hat ein übriges Tablet: Ein einfaches `adb install` lässt SlabDeck jetzt als normale App (App-Übersicht,
  Zurück verlässt sie, Launcher unberührt). Nur `setup.ps1` macht das Gerät zum eigenen Pult.
- Der HOME-Intent-Filter ist auf einen activity-alias `.Home` umgezogen, im Manifest deaktiviert. `setup.ps1` führt
  `pm enable dev.slabdeck.tablet/.Home` + `set-home-activity .Home` aus. `excludeFromRecents` entfernt.
- `onBackPressed` schluckt Zurück nur, wenn das Pult der Standard-Launcher ist.
- Migration: Nach einem APK-Update auf einem eigenen Tablet `setup.ps1` erneut ausführen (der alte Startbildschirm war `.MainActivity`).

## 2026-12-12 — LoL-Build aus jeder App, Gold ohne Build
- **Nicht nur iTero:** Blitz, Mobalytics, U.GG, OP.GG, Porofessor und selbst gebaute Sets landen alle in derselben
  `ItemSets.json`. Der Server sendet jetzt jedes Set; die Seite wählt eines, das mit dem numerischen Schlüssel des Champions
  getaggt ist (`associatedChampions`, aus Data Dragon), sonst ein ungetaggtes (zuerst das von iTero), und überspringt Sets
  für andere Karten. Die Warnung „alter Import“ gilt nur für ungetaggte Sets.
- **Ohne Build:** Die Karte wird zu *Dein Gold*: getragene Items, ihr Wert, Unterschied zum Lane-Gegner und zum
  durchschnittlichen Gegner, ausgebbares Gold. Item-Gold pro Minute wurde weggelassen: Es ist kein verdientes Gold und würde täuschen.
- **Geprüft:** Rust-Tests; `pickSet` mit node geprüft (getaggt gewinnt, Zeds Set erscheint nie für Ahri, Kartenfilter);
  Seite mit Playwright und einer Fake-Partie gerendert, ohne Build und mit dem Build eines anderen Champions: keine Fehler.

## 2026-12-12 — Übersetzungen per Schlüssel
- Texte sind nicht mehr nach ihrem spanischen Wortlaut verschlüsselt: Jede Sprache hat ihre eigene `i18n/<lang>.json`
  (`es.json` ist die vollständige), die Schlüssel wie `"lol.build"` auf Text abbildet. Ein in einer Sprache fehlender
  Schlüssel fällt auf Spanisch zurück, dann auf den Schlüssel. Neuer sichtbarer Text braucht seinen Schlüssel in beiden
  Dateien; Tests prüfen, dass jede Sprache genau die Schlüssel des Spanischen hat und jeder im Code genutzte Schlüssel existiert.

## 2026-12-13 — Eingefrorener Bildschirm nach dem PC-Start
- Symptom: nach einer Nacht mit ausgeschaltetem PC zeigte das Tablet die Uhr vom Vorabend (21:57) und änderte sich nicht.
  Die Seite lief (DevTools über `adb forward`: richtige Ansicht, nahm Berührungen an); nur das Bild stand: das WebView
  (Chrome 79) zeichnete nicht mehr.
- Ursache: die App rief nie `WebView.onPause()`/`onResume()` auf und zeichnete so in eine abgeschaltete Oberfläche.
- Lösung in `MainActivity`: `onPause` → `web.onPause()` + `pauseTimers()`; `onResume` → umgekehrt; `onRestart` (zurück
  vom ausgeschalteten Bildschirm) baut ein neues WebView. Die Seite meldet der App die zuletzt gezeigte Meldung
  (`Deck.seeNote`), damit eine Meldung bei dunklem Bildschirm beim Einschalten erscheint.
- Auf dem Tablet war noch `dev.deck.tablet` (vor der Umbenennung); ersetzt durch `dev.slabdeck.tablet` (Schritt 2 von `setup.ps1`).

## 2026-12-13 — Flüssigeres Tablet
- Gemessen ohne Berührungen: DevTools über `adb forward`, jede Szene per JS ausgelöst, Frames mit `dumpsys gfxinfo`, dazu Chrome-Traces.
- Jede neue Anfrage kostet in diesem WebView ~25 ms Hauptthread, und das Deck fragte `/state` alle 1,5 s ab. Jetzt schiebt
  der PC den Zustand bei Änderungen über eine offene Verbindung (`GET /events`, Server-Sent Events): keine Anfragen im Ruhezustand.
- Wetter über `/weather` des PCs (das Tablet hat kein Internet), nach einem Fehler erst nach einer Minute neu.
- Gedrückte Taste mit 2D-Transform statt `translate3d` (eigene GPU-Ebene pro Tipp): 40-46 ms → 12-13 ms pro Frame.
- CPU/RAM-Balken springen statt zu gleiten: 7-12 → <1 Frame/s im Ruhezustand.
- Ordner ohne `visibility`-Übergang und ohne Einzel-Eingang der Tasten: Einfrieren beim Öffnen ~290-380 ms → ~100 ms.
- Tab-Pille animiert nur `transform`, nicht `width`: 55-60 % → ~38 % langsame Frames beim Seitenwechsel.
- `Deck.seeNote` (Brückenaufruf ~4 ms) nur bei Änderung.

## 2026-12-13 — Flottere Animationen, letzte Durchsicht vor der Veröffentlichung
- Gleiche Methode wie oben (DevTools + `gfxinfo`, ohne Tippen). Änderungen in `web/index.html`:
  - Der Einstieg der Tasten (12 Tasten, eine nach der anderen) lief bei jedem Einschalten des Bildschirms, weil die App
    die Seite neu aufbaut: Der Main-Thread lief mit ~12 fps und 400-ms-Hängern. Jetzt steigt das ganze Deck als eine
    Ebene auf (`#pages.intro`): rAF 31-43 → 144-171 in derselben Zeit. Die Klasse sitzt auf `#pages`, nicht auf
    `body`: eine Body-Klasse berechnete den Stil aller ~60 Tasten neu (~140 ms).
  - `contain: strict` auf `#view`: Uhr und Anzeigen in der Leiste ändern sich jede Sekunde, und jede Änderung ordnete
    alle Tasten neu an. Wischen: langsame Frames 36 → 26-32 %, schlechtester Frame ~200 → ~80 ms.
  - Kürzere Bewegungen: Seite .45 → .32 s, Ordner .45 → .3 s, Uhr .6 → .4 s. Die Kurve verbringt die Hälfte der Zeit
    mit den letzten Pixeln, was auf dieser GPU wie Verzögerung wirkte.
  - Fokusleiste: kein 1-s-Gleiten pro Sekunde mehr (60 Frames/s während der ganzen Sitzung); sie bewegt sich ohnehin
    <1 px pro Sekunde.
  - Toter Code entfernt: die Mitternachts-„Sprung"-Klasse der Uhr (die Zeiger haben keine Transitions) und die
    Animationsverzögerung pro Taste.
- Veröffentlichung: `cargo clippy --all-targets -- -D warnings` (der CI-Check) scheiterte an 3 Backticks in
  Doc-Kommentaren: behoben. Riot-Games-Hinweis und Markenhinweis in den READMEs; `SECURITY.md` nennt denselben
  GitHub-Benutzer wie `CODEOWNERS`.
- Nicht gemacht: Die Füllung im Mixer animiert `height` (ein Relayout pro Frame), aber die Seite ist klein und wird
  selten geöffnet.

## 2026-12-13 — Modernes Zifferblatt, letzte Doku-Runde
- Neues Zifferblatt (`web/index.html`): Punktspur und abgerundete Stundenstriche, Kapselzeiger und ein Sekundenring,
  der sich über die Minute füllt, statt eines Sekundenzeigers; die Digitalzeit zeigt die Sekunden klein in Gelb
  (`#dsec`). Weiterhin ein Sprung pro Sekunde ohne Transitions. Auf dem Tablet gemessen: Deck in Ruhe 0,2 Frames/s
  (der versteckte Sekundentext kostet nichts), Uhr in Ruhe ~1 Frame/s.
- Screenshots über DevTools neu aufgenommen (Stadt als Madrid): Deck, Ordner, Uhr und PC-Verbindungen. Der Mixer-Shot
  bleibt (die Seite hat sich nicht geändert).
- Die Doku sagte, das Tablet hole das Wetter und brauche WLAN; seit `/weather` macht das der PC: korrigiert in
  Funktionen, Konfiguration und Architektur (4 Sprachen).

## 2026-12-13 — Neues Layout für die Uhr
- Neue Komposition (`web/index.html`): Die Uhrzeit ist jetzt der Star (feine Schrift mit Metallverlauf und gelben
  Sekunden), die Stadt wird zum Kapitälchen-Label, das Datum steht darunter. Das Zifferblatt ist feiner: Minutenpunkte,
  aufgesetzte Stundenstriche (12 in Gelb), schlanke Stahlzeiger und ein Leuchtpunkt am Ende des Sekundenrings.
  Weiterhin ohne Transitions, ein Sprung pro Sekunde.
- Das Wetter sitzt in einer Glas-Karte mit Symbol, Temperatur und vier Fakten im Raster (max/min, Auf-/Untergang)
  statt loser Pillen; die Bluetooth-Batterie bleibt darunter. `docs/assets/deck-clock.png` neu aufgenommen.

## 2026-12-13 — Uhr mit Himmel
- Das analoge Zifferblatt ist weg: Die Uhrzeit füllt den Bildschirm in Martian Mono, einer variablen Schrift (SIL OFL
  1.1), gekürzt auf die Zeichen der Uhr (7 KB, `web/fonts/`, in die Binärdatei eingebettet). Ziffern, die sich ändern,
  rollen weiter (animiert werden nur `transform`/`opacity`), der Doppelpunkt ist hauchdünn, die Sekunden stehen in einer
  getönten Kachel.
- Dahinter der Himmel der Stadt: Nacht, Morgenrot, Tag oder Abendrot nach Sonnenauf- und -untergang der Vorhersage
  (Morgen- und Abendrot ±45 min), ein Schein, der den Sonnenbogen entlangwandert (nachts der des Mondes), Sterne mit
  festem Seed in klaren Nächten und ein Schleier für Wolken, Nebel, Regen, Schnee oder Gewitter. Alles statisches CSS,
  einmal pro Minute aktualisiert.
- Unter der Uhrzeit: das Datum, das verbleibende Tageslicht (oder die Zeit bis Sonnenaufgang) und eine Linie von
  Mitternacht bis Mitternacht, hell von Sonnenauf- bis -untergang, mit einem Punkt für jetzt.
- Wetterleiste: Symbol (in klaren Nächten die echte Mondphase, aus dem synodischen Monat berechnet), Temperatur,
  Max/Min, gefühlte Temperatur, Luftfeuchtigkeit, Wind mit Richtungspfeil, UV-Index mit Stufe und die nächsten
  12 Stunden in 3er-Schritten (Regenwahrscheinlichkeit ab 20 %). `/weather` fragt diese Felder jetzt bei Open-Meteo ab
  (`forecast_url`); der ignorierte Online-Test prüft sie. Temperaturen nutzen ein echtes Minuszeichen (−3°).
- 24H/12H-Schalter auf der Uhr: `POST /hour12` speichert `"hour12"` in `deck.json` über denselben Weg prüfen → `.bak` →
  umbenennen und mit derselben `Host`/`Origin`-Prüfung wie `PUT /config` (ein fremder Origin bekommt 403). Der Editor
  bietet dieselbe Wahl in seinen Einstellungen; ohne den Schlüssel entscheidet die Sprache.
- Auf dem Tablet entdeckt: Androids Schriftgröße (hier 1,15) vergrößert allen WebView-Text, die Ziffern kamen also 15 %
  größer als geplant heraus. `fitHero()` misst die Zeitzeile, wenn sich ihre Form ändert (z. B. erscheint AM/PM), und
  verkleinert sie über `--fit`, falls sie überlaufen würde.
- Auf dem Tablet gemessen (Chrome 79, DevTools-Trace und `/proc`-Ticks): im Ruhezustand ~1 Bild/s; das Weiterrollen
  der Minute sind ~20 Bilder einmal pro Minute. Mit sichtbarer Uhr brauchen App + WebView ~13 % eines Kerns gegenüber
  ~16 % bei der alten Analoguhr.
- Clippy: `main` hatte mit der neuen Route über 100 Zeilen, deshalb wanderte `/hour12` in `editor::handle`.
- Screenshots per DevTools neu aufgenommen (Stadt als Madrid gezeigt): Uhr bei Nacht, Pult und Ordner. Neu
  `deck-clock-sky.png`: Morgen, Mittag und Abend desselben Tages, auf dem Tablet aufgenommen, indem die Uhr der Seite
  umgestellt und ihr Madrids Open-Meteo-Daten für diese Stunden gegeben wurden.

## 2026-12-14 — Discord-Anrufbildschirm und Einstellungen, die bleiben

- Schaltflächen in der oberen Leiste: **Zurück zu LoL** (gab es schon) und **Zurück zu Discord** im Sprachkanal.
  Gleiches Design: farbiger Kreis mit Symbol, Text und Pfeil. Bei Spiel und Anruf gleichzeitig gewinnt LoL: Discord
  hat schon seine eigene Taste. `/state` enthält `call`.
- Anrufbildschirm `web/discord.html` (`/discord/ui`), ausgeliefert von `discord::handle`: Personen mit Bild, wer
  spricht, Lautstärke und Stummschalten pro Person (`SET_USER_VOICE_SETTINGS`) und Tasten Mikro/Taub/Auflegen. Die
  Daten kommen aus demselben `GET_SELECTED_VOICE_CHANNEL`, das schon alle 700 ms abgefragt wurde; das Deck abonniert
  beim Kanalwechsel `SPEAKING_START`/`STOP` und liest die Ereignisse in denselben Aufrufen, ohne zusätzlichen Thread.
- Das Tablet hat kein Internet (`ping` → *Network is unreachable*): Bilder laufen über den PC mit `curl.exe`
  (`/discord/avatar/<id>/<hash>.png`, nur Ziffern und alphanumerischer Hash) und landen in `discord-cache/`.
- Behoben: Mixer- und Discord-Bildschirm lasen `ICONS` des Decks mit `new Function`, aber manche Symbole nutzen `SPK`,
  `SCR` oder `SUN` → `ReferenceError` und gar keine Symbole. Der Ausdruck enthält jetzt diese Variablen, wie im Editor.
- CPU und RAM untereinander, Option `show_load` zum Ausblenden.
- Behoben: Schalter (`ai_alerts`, `lock_sync`) lebten nur im Speicher und gingen nach einem Neustart wieder an. Jetzt
  in `toggles-off.json` gespeichert.
- Auf dem Tablet per DevTools geprüft (`adb forward` zum WebView-Socket): Schaltflächen, CPU/RAM untereinander und
  der Anrufbildschirm mit einem echten Anruf.

## 2026-12-14 — Neues Aussehen: matte Platten auf dem Himmel, ohne Leistungsverlust

- Das Deck übernimmt den Himmel der Uhr: `#dsky` (Nacht, Morgen, Tag, Abend und das Wetter) hinter den Tasten, mit
  Sternen bei klarer Nacht. Mixer, Funk, G HUB, LoL und Discord teilen sich `web/theme.css` (unter `/theme.css`)
  und bekommen die Himmelsphase über `?sky=`.
- Erste Fassung: helle Glastasten, in ihrer Farbe beleuchtet. Auf dem Tablet wirkte das milchig und zu hell, daher
  jetzt **undurchsichtige dunkle Platten**: Die Farbe steckt im Symbol und leuchtet nur beim Drücken oder wenn die
  Taste an ist. Ebenso auf den anderen Bildschirmen: keine radialen Leuchteffekte, Höfe oder weißen Glanzlichter;
  ruhigere Reiter und Mixerbalken; Auflegen ist kein voller roter Block mehr.
- Auf dem Tablet gemessen (`dumpsys gfxinfo`, Szenen über DevTools). Eine durchscheinende Platte kostete beim
  Drücken 3-5 ms mehr pro Frame (p50 23 → 18 ms); undurchsichtig ist es wieder wie vorher. A/B in derselben
  Sitzung, alt gegen neu: Tastendruck p50 21-23 ms bei beiden; Deck↔Uhr p50 16-17 gegen 17-18 ms mit weniger
  langsamen Frames; Seitenwechsel p90 25-27 ms (vorher 36-40) und Ordner öffnen p90 25-28 ms (vorher 28-32).
- Der Desktop-Editor bekommt denselben Himmel und dieselben Platten, ohne Überschriften in Großbuchstaben.
- README-Bildschirmfotos auf dem Tablet neu aufgenommen. Mixer, LoL und der Discord-Anruf nutzen Beispieldaten, per
  DevTools eingespielt; als Stadt wird Madrid gezeigt.

## 2026-12-21 — Tablet auf der Uhr eingefroren

- Symptom: Das Tablet zeigte ~41 h lang die Uhr vom Samstag um 16:18:46 mit „Sin conexión con el PC“, während
  `/state` antwortete und der Tunnel in Ordnung war. `adb logcat` wiederholte mehrmals pro Sekunde
  `tile memory limits exceeded`, und DevTools brach die Verbindung ab: Diesmal hing die ganze App, nicht nur das
  Zeichnen (anders als am 2026-12-13).
- Half nicht: `am force-stop` (Android ignoriert es, solange die App Geräteeigentümer ist) und Bildschirm aus/an
  (`input keyevent 223`/`224`): Eine hängende App kommt nie dazu, in `onRestart` den neuen WebView zu bauen.
- Half: `am crash` + `CLOSE_SYSTEM_DIALOGS` + `am start .Home`. Nach dem Absturz zeigte Android die
  Startbildschirm-Auswahl (SlabDeck / Launcher3); `cmd package set-home-activity` legt sie wieder fest. Schritte in
  [Fehlerbehebung](fehlerbehebung.md#das-tablet-friert-ein).

## 2026-12-22 — LoL: umbrechende Builds und Gesamtgold (0.2.1)

- Der iTero-Build hat 7 Items und ragte über die Karte hinaus: Die Items brechen jetzt um.
- Der Vergleich mit den Gegnern nutzt dein Gesamtgold (Items + nicht ausgegeben) gegenüber ihrem Item-Gold; vorher
  Items gegen Items. Die Live-API liefert das nicht ausgegebene Gold der Gegner nicht.
- In Chromium bei 1024x600 mit Beispieldaten geprüft (7 und 10 Items, ohne Build und Hochformat) und mit 7 auf dem
  Tablet.

## Offen
- [ ] Herausfinden, was auf dem Uhr-Bildschirm den Zeichenspeicher aufbraucht (Tablet eingefroren am 2026-12-21).
- [ ] Anrufbildschirm mit mehr Leuten testen: Sprech-Ring, Lautstärke und Stummschalten pro Person.
- [ ] Mikro/Taub/Auflegen vom Anrufbildschirm aus testen.
- [ ] Prüfen, dass *KI-Benachrichtigungen* nach `scripts\restart.ps1` aus bleibt.
- [ ] Den G-HUB-Bildschirm vom Tablet aus testen: eine DPI antippen und sehen, dass sich die Maus wirklich ändert.
- [ ] Den LoL-Bildschirm in einer echten Partie testen: Ereignisnamen, Lernen der Reihenfolge und automatisches Öffnen.
- [ ] Die Bluetooth- und WLAN-Schalter am Tablet testen (Lesen geht schon). Vorsicht: WLAN ausschalten trennt das Netzwerk des PCs.
- [ ] Das echte Sperren mit Win+L testen (simuliert geht schon).
- [ ] Am Tablet testen, dass ein Mixer-Regler die Lautstärke ändert (Lesen geht schon).
- [ ] Wenn GMS Ärger macht: Einstellungen → Sicherheit → Geräteadministratoren → *Mein Gerät finden* deaktivieren und deinstallieren.
