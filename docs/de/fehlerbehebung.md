# Fehlerbehebung

[README](../README/README.de.md) · [English](../en/troubleshooting.md) · [Español](../es/problemas.md) · [Français](../fr/depannage.md) · **Deutsch**

Fang mit den Grundlagen an:

```powershell
adb devices                         # das Tablet muss "device" melden
curl.exe -s http://127.0.0.1:8765/state
adb shell dumpsys window | Select-String mCurrentFocus
```

Liefert `/state` JSON und das Tablet zeigt trotzdem „Warte auf den PC…“, liegt das Problem beim Tunnel oder der App.
Scheitert `/state`, liegt es am Server.

## Kurztabelle

| Symptom | Wahrscheinliche Ursache | Lösung |
|---|---|---|
| Tablet zeigt „Warte auf den PC…“ | kein Tunnel, Server aus oder adb fehlt | `slabdeck.exe` starten, `adb reverse --list` prüfen, siehe unten |
| `adb devices` ist leer | USB-Debugging aus, reines Ladekabel, Treiber | Debugging aktivieren, Kabel/Port wechseln |
| `adb devices` meldet `unauthorized` | Dialog nicht bestätigt | abziehen, wieder anstecken, „Immer zulassen“ bestätigen |
| `adb devices` meldet `offline` | hängendes adb oder schlechter Hub | `adb kill-server; adb start-server` |
| Tasten tun nichts | Server gestoppt, Konfiguration ungültig oder Fehler-Toast | Toast am Tablet, `/state`, Server-Konsole prüfen |
| Wetter ist leer | der PC erreicht Open-Meteo nicht, oder `location` fehlt in `deck.json` | Verbindung des PCs und `location` prüfen |
| `slabdeck.exe` beendet sich sofort | Port 8765 schon belegt | andere Pult-Instanz; schließen oder `netstat` prüfen |
| Das Bild ändert sich nicht mehr (die Uhr steht), obwohl der PC läuft | die Tablet-App hängt | siehe [das Tablet friert ein](#das-tablet-friert-ein) |
| Doppelklick auf `slabdeck.exe` öffnet den Editor | ein Pult läuft bereits | gewollt: der Editor ist die zweite Instanz |
| Editor öffnet sich nicht | keine WebView2-Runtime und kein Chromium-Browser | WebView2 Runtime installieren (kostenlos, Microsoft) oder `http://127.0.0.1:8765/editor` öffnen |
| Discord meldet „nicht autorisiert“ | `discord.json` fehlt oder ist falsch | App registrieren und bei geöffnetem Discord neu starten |
| LoL-Bildschirm wartet ewig | Spiel läuft nicht oder `LOL_DIR` falsch | `LOL_DIR` setzen, Partie starten |
| G-HUB-Bildschirm meldet „nicht geöffnet“ | `lghub_agent.exe` läuft nicht | G HUB öffnen |
| Tablet schläft/wacht nicht mit dem PC | `lock_sync` aus oder adb nicht erreichbar | Schalter einschalten, `adb shell input keyevent` prüfen |

## adb und der USB-Tunnel

`slabdeck.exe` sucht adb zuerst unter `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe`, dann im `PATH`. Klappt beides
nicht, scheitert der Tunnel alle 3 Sekunden still.

```powershell
adb reverse --list
# erwartet: <serial> tcp:8765 tcp:8765

adb reverse tcp:8765 tcp:8765
```

Funktioniert `adb reverse` von Hand, aber nicht aus `slabdeck.exe`, liegt adb vermutlich nicht dort, wo der Server es
erwartet. Leg platform-tools in den `PATH` oder installiere das SDK am Standardort.

`unauthorized` ist kein Serverproblem: Das Tablet muss den RSA-Fingerabdruck akzeptieren. Entzieh die
USB-Debugging-Autorisierungen in den Entwickleroptionen und verbinde neu, falls der Dialog nie erscheint.

## Das Tablet verbindet sich nicht neu

1. Läuft `slabdeck.exe`? Die Konsole gibt `SlabDeck server on http://127.0.0.1:8765` aus; die Autostart-Kopie ist versteckt.
2. Zeigt `adb reverse --list` den Tunnel?
3. Lässt sich `http://127.0.0.1:8765/` auf dem **Tablet** im Browser öffnen? (Das Pult sollte laden.)
4. SlabDeck-App beenden erzwingen und neu öffnen:

   ```powershell
   adb shell am force-stop dev.slabdeck.tablet
   adb shell am start -n dev.slabdeck.tablet/.MainActivity
   ```

   Im Kiosk-Modus ignoriert Android `force-stop`: nimm die Schritte aus [das Tablet friert ein](#das-tablet-friert-ein).

Die App versucht es alle 3 Sekunden erneut. Sie zeigt außerdem eine native Seite „Warte auf den PC…“ statt eines leeren Bildschirms.

## Das Tablet friert ein

Das Bild ändert sich nicht mehr (die Uhr zeigt eine alte Zeit, die Sekunden stehen), obwohl `/state` antwortet und
`adb reverse --list` den Tunnel zeigt. Meist wiederholt `adb logcat` dabei `tile memory limits exceeded`: Der WebView
hat keinen Zeichenspeicher mehr und die App reagiert nicht mehr.

Im Kiosk-Modus ist die App Geräteeigentümer, deshalb ignoriert Android `am force-stop`, und Bildschirm aus und wieder
an reicht auch nicht. Lass sie absichtlich abstürzen und öffne sie neu:

```powershell
adb shell am crash dev.slabdeck.tablet                                # schließt die App
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS  # entfernt die Fehlermeldung und die Startbildschirm-Auswahl
adb shell am start -n dev.slabdeck.tablet/.Home                       # öffnet sie neu; sie geht von selbst in den Kiosk
adb shell cmd package set-home-activity dev.slabdeck.tablet/.Home     # macht sie wieder zum Startbildschirm
```

Ohne PC: Ein-/Aus-Taste des Tablets gedrückt halten und **Neu starten** wählen. Erscheint die Startbildschirm-Auswahl,
SlabDeck und **Immer** wählen.

## Schwarzer Bildschirm, Chrome-Abstürze oder wenig Speicher

Das Referenz-Tablet hat 2 GB und Chrome 79. Stirbt die WebView:

```powershell
adb shell dumpsys meminfo dev.slabdeck.tablet
adb logcat -d | Select-String lowmemorykiller
```

Schließe schwere Apps, nutze das Tablet nur als Pult oder führe `setup.ps1` aus (es deaktiviert Google Play Services und
entfernt unnötige Pakete). Die Oberfläche meidet bereits teures CSS und begrenzt GPU-Ebenen.

## `slabdeck.exe` startet nicht

- Ist Port 8765 belegt, scheitert `Server::http` und die Binärdatei versucht, den Editor zu öffnen. Prüfen:

  ```powershell
  netstat -ano | findstr :8765
  ```

- Ein Start aus dem Explorer kann den Ordner der exe als Arbeitsverzeichnis nehmen. Die App fällt dann auf den beim Bauen
  bekannten Repo-Pfad zurück, was bricht, wenn das Repo verschoben wurde. Starte aus dem Repo-Ordner oder nutze die
  Autostart-Verknüpfung (sie setzt das Arbeitsverzeichnis).

## Eine Taste tut nichts

- Achte aufs Tablet: Fehler erscheinen als Toast („Error: …“) und stoppen die übrigen Schritte.
- JSON prüfen:

  ```powershell
  Get-Content deck.json -Raw | ConvertFrom-Json | Out-Null
  ```

- `deck.json` muss striktes JSON sein: keine Kommentare, keine abschließenden Kommas.
- Prüfe, ob Schritt- und Tastenname existieren. Der Editor prüft sie; von Hand bearbeitete Dateien vielleicht nicht.
- Denk dran: `/press/0/0` ist ein **Pfad**, kein Befehl. Das Tablet kann keine beliebigen Befehle senden.

## Editor-Probleme

- Der Editor braucht den Server: `slabdeck.exe edit` öffnet sich nicht, wenn `127.0.0.1:8765` nicht lauscht.
- Er probiert Edge, Chrome und Brave in `Program Files`, `Program Files (x86)` und `LOCALAPPDATA`. Gibt es keinen, öffnet er
  die URL im Standardbrowser.
- Symbole fehlen? Der Editor liest `var ICONS = {…}` aus `web/index.html`; behalte genau dieses Format.
- Speichern abgelehnt? Der Server liefert einen lesbaren Prüffehler und lässt die alte Datei unangetastet. Die vorherige
  Version liegt in `deck.json.bak`.

## Wetter

Der PC holt die Vorhersage von Open-Meteo (`GET /weather`, mit dem `curl` von Windows) und gibt sie ans Tablet weiter:
das Tablet braucht kein WLAN. Nur `location.lat`/`lon` werden gesendet. Schlägt es fehl, läuft die Uhr weiter ohne Wetter.

## Benachrichtigungen

- Nichts erscheint: Läuft `slabdeck.exe`? Liefert `curl` `{"ok":true}`?
- KI-Hinweise werden verworfen, wenn der Schalter **KI-Hinweise** aus ist. `slabdeck.exe notify` nutzt `?from=ai` und wird
  daher ebenfalls verworfen. Nimm ein einfaches `POST /notify` für Hinweise, die immer erscheinen müssen.
- Leerer Text zeigt das eingebaute „Listo“.
- Der Server behält nur die letzten 20 Notizen im Speicher; ein Neustart löscht sie.

Siehe [Benachrichtigungen](benachrichtigungen.md).

## Discord

| Problem | Lösung |
|---|---|
| „Discord ist nicht geöffnet“ | die Discord-Desktop-App starten; das Pult verbindet sich alle 5 s neu |
| Nichts passiert | prüfen, ob `discord.json` `client_id` und `client_secret` enthält |
| Keine Abfrage „Autorisieren“ | `discord-token.json` löschen, `slabdeck.exe` bei geöffnetem Discord neu starten |
| Eine Taste geht bei dir, aber nicht bei Freunden | Discord erlaubt nur den App-Besitzer und bis zu 50 Tester |
| Deine Stummschaltung springt zurück | Discord macht RPC-Änderungen beim Schließen des Pults rückgängig; `slabdeck.exe` laufen lassen |

Die Token-Datei ist persönlich und steht in `.gitignore`. Füge ihren Inhalt nirgends ein. Wurde ein Secret je committet
oder geteilt, setze es im Discord Developer Portal zurück.

## League of Legends

- Der Bildschirm füllt sich nur während einer Partie. Außerhalb eines Spiels wartet er.
- `LOL_DIR` muss auf den Ordner zeigen, der `Config\ItemSets.json` enthält, standardmäßig `C:\Riot Games\League of Legends`.
- Der Build kommt von der App, die ihn in den Client importiert (iTero, Blitz, Mobalytics, U.GG, OP.GG…). Steht dort „Kein
  Build importiert“, importiere einen in der Championauswahl; bis dahin zeigt die Karte dein Gold.
- Ein Build für einen anderen Champion erscheint: Es ist ein ungetaggtes Set (das von iTero) aus einem früheren Import.
  Erneut importieren oder eine App nutzen, die den Champion taggt.
- Die gelernte Skill-Reihenfolge erscheint erst, nachdem das Pult eine ganze Partie mit diesem Champion gesehen hat.
  Bearbeite `lol-skills.json`, um eine zu erzwingen.
- Symbole kommen aus `lol-cache/`. Ohne Internet kann der PC keine neuen laden; Cache löschen, um es erneut zu versuchen.
- Gegnerische Flash-Timer fehlen absichtlich (Riots Regeln).

Siehe [Funktionen](funktionen.md#league-of-legends).

## G HUB

- Öffne Logitech G HUB; der Bildschirm spricht mit `lghub_agent.exe` auf `ws://127.0.0.1:9010`.
- Ein G-HUB-Update kann interne Pfade umbenennen. Der Bildschirm meldet den Fehler; es gibt keine öffentliche API als Fallback.
- Wird keine Maus gefunden, bleibt der DPI-/Abfrage-Bereich leer; die Beleuchtung listet Geräte trotzdem, sofern G HUB sie anbietet.

## Mixer und Funk

- Der Mixer listet nur Apps, die gerade Ton erzeugen. Spiel etwas ab, um den Kanal zu sehen.
- Die Master-Lautstärke ist immer da; Systemklänge erscheinen als `system`.
- Funk braucht einen Bluetooth-/WLAN-Adapter. „Kein Adapter“ heißt, WinRT sieht keinen.
- Das Umschalten eines Funkmoduls kann eine Sekunde dauern; die Oberfläche ist optimistisch und liest dann den echten Zustand.
- Verbinden/Trennen eines Bluetooth-Geräts kann mehrere Sekunden dauern; es läuft in einem eigenen Thread.

## Kiosk und Wiederherstellung

Kiosk-Modus verlassen:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Dann die App neu öffnen oder neu starten. Kiosk-Richtlinien überleben eine Neuinstallation mit `-r` erst nach
Reaktivierung; funktioniert `force-lock` nicht mehr, Geräteinhaber entfernen und neu setzen:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
adb shell dpm set-device-owner dev.slabdeck.tablet/.DeckAdmin
```

Das ganze Setup rückgängig machen:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

Scheitert `set-device-owner`, hat das Tablet noch Konten oder einen anderen Geräteadministrator. Entferne zuerst die Konten
(ein Werksreset ist der sichere Weg).

## WebView debuggen

Die Android-App aktiviert das WebView-Debugging. Mit angeschlossenem Tablet:

```powershell
adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>
# pid = adb shell pidof dev.slabdeck.tablet
```

Öffne `chrome://inspect` in Chrome auf dem PC. Du kannst DOM, Konsole, Netzwerk und Performance untersuchen. So wurde die
Oberfläche auf dem Referenz-Tablet profiliert.

Nützliche Befehle:

```powershell
adb shell top
adb shell dumpsys gfxinfo dev.slabdeck.tablet
adb logcat -d
```

## Immer noch festgefahren?

Sammle das, bevor du um Hilfe bittest:

```powershell
adb devices
adb reverse --list
cargo --version
curl.exe -s http://127.0.0.1:8765/state
Get-Content deck.json -Raw
```

Entferne persönliche Pfade, Discord-Secrets und -Tokens vor dem Teilen. Das [Bauprotokoll](protokoll.md) enthält die
ursprünglichen Probleme und Lösungen in chronologischer Reihenfolge.
