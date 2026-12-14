# Konfiguration

[README](../README/README.de.md) · [English](../en/configuration.md) · [Español](../es/configuracion.md) · [Français](../fr/configuration.md) · **Deutsch**

Das ganze Pult wird durch `deck.json` im Repo-Ordner beschrieben. Sie ist persönlich (in `.gitignore`). Fehlt sie, wird
`deck.example.json` genutzt, die App funktioniert also trotzdem.

```powershell
Copy-Item deck.example.json deck.json
target\release\slabdeck.exe edit        # visueller Editor (Server muss laufen)
```

Änderungen wirken live: Das Tablet liest das Pult bei jeder `/state`-Abfrage neu (etwa alle 1,5 s). Kein Neustart, keine
Neuinstallation.

## Aufbau eines Pults

```json
{
  "location": { "name": "Berlin", "lat": 52.52, "lon": 13.405 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    {
      "name": "Haupt",
      "cols": 4,
      "buttons": [
        { "label": "PC sperren", "icon": "lock", "color": "#FF6B5E", "hold": true,
          "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] }
      ]
    }
  ]
}
```

| Schlüssel | Pflicht | Bedeutung |
|---|---|---|
| `lang` | nein | Sprache der Oberfläche: `"es"`, `"en"` oder `"auto"`/fehlend, um der Windows-Anzeigesprache zu folgen. |
| `location` | nein | Stadtname + Breite/Länge für das Wetter der Uhr (`name`, `lat`, `lon`). |
| `hour12` | nein | Zeitformat der Uhr: `true` = 12 Stunden (6:30 PM), `false` = 24 Stunden (18:30), fehlend = das der Sprache. Einstellbar mit dem 24H/12H-Schalter der Uhr oder im Editor. |
| `show_load` | nein | `false` blendet CPU und RAM in der oberen Leiste aus. Fehlt = sichtbar. Auch im Editor. |
| `focus_close` | nein | Programme, die beim Start einer Fokus-Sitzung geschlossen werden, z. B. `Discord.exe`. |
| `pages` | ja | Array von Seiten. Mindestens eine. |
| `page.name` | ja | Beschriftung in der Tab-Leiste. |
| `page.cols` | nein | Spalten, 1–8. Standard 4. |
| `page.buttons` | ja | Array von Tasten/Ordnern. |

Die eingebauten Texte (Uhr, Mixer, Editor, Fehler) kommen aus `i18n/<lang>.json`; deine `label`-Texte werden nie
übersetzt. Der Editor bietet dieselbe Einstellung unter **Allgemeine Einstellungen → Sprache**. Eine Änderung von `lang`
lässt das Tablet von selbst neu laden.

## Tasten

Eine Taste ist eines von drei Dingen:

| Art | Wie | Ergebnis |
|---|---|---|
| **Aktion** | `"do": [ ... ]` | Führt die Schritte der Reihe nach auf dem PC aus. |
| **Ordner** | `"buttons": [ ... ]` | Öffnet ein Untermenü. Beliebig tief. |
| **Bildschirm** | `"view": "clock" \| "mixer" \| "radios" \| "ghub" \| "lol"` | Öffnet einen Tablet-Bildschirm. |

| Feld | Bedeutung |
|---|---|
| `label` | Text unter der Taste. Vom Editor verlangt. |
| `icon` | Einer der eingebauten SVG-Namen, oder beliebiger Text/Emoji (wird so angezeigt). |
| `color` | CSS-Farbe des Symbols, z. B. `"#5AA9FF"`. |
| `hold` | `true` = läuft erst nach ~0,65 s Gedrückthalten, mit Fortschrittsbalken. Für zerstörerische Aktionen. |
| `cols` | Nur Ordner: Spalten im Ordner (Standard wie die Seite). |
| `do` | Array von Schritten. |
| `buttons` | Inhalt des Ordners. |
| `view` | Öffnet einen eigenen Bildschirm. |

### Ordner

Ein Ordner öffnet sich aus der angetippten Taste, zeigt *Volver* (zurück) als erste Taste (das Tablet fügt sie hinzu, nicht
ins JSON schreiben) und behält die Zeilenzahl der Seite, die ihn geöffnet hat. Die Pfadleiste oben ist antippbar, und ein
Wischen nach rechts geht ebenfalls zurück. Die Ordner-LED leuchtet, solange darin etwas aktiv ist.

```json
{ "label": "Fokus", "icon": "focus", "color": "#B08CFF", "buttons": [
  { "label": "15 Min", "icon": "timer", "do": [{ "focus": 15 }] },
  { "label": "25 Min", "icon": "focus", "do": [{ "focus": 25 }] }
] }
```

### Gedrückt halten zum Bestätigen

```json
{ "label": "Herunterfahren", "icon": "power", "color": "#FF6B5E", "hold": true,
  "do": [{ "cmd": "shutdown /s /t 15" }, { "toast": "Fährt in 15 s herunter" }] }
```

Kurzes Tippen zeigt nur „Zum Bestätigen halten“. Nützlich für Sperren, Herunterfahren, Fenster schließen, Papierkorb leeren.

### Bildschirm-Tasten

```json
{ "label": "Mixer", "icon": "sliders", "color": "#8FD3FF", "view": "mixer" }
{ "label": "Uhr", "icon": "clock", "color": "#FFC53D", "view": "clock" }
```

`view`-Bildschirme: `clock`, `mixer`, `radios`, `ghub`, `lol`. Die Uhr erscheint außerdem automatisch nach 60 Sekunden
ohne Berührung.

## Schritte

Das `do`-Array einer Taste läuft von oben nach unten. Der erste Fehler stoppt die Taste und zeigt einen Toast; die übrigen
Schritte werden übersprungen.

| Schritt | JSON | Was er tut |
|---|---|---|
| Taste | `{ "key": "ctrl+shift+m" }` | Drückt eine Tastenkombination. |
| Öffnen | `{ "open": "calc" }` | Öffnet Programm, Datei, Ordner oder URL wie Win+R. |
| Befehl | `{ "cmd": "code D:\\projekte" }` | Führt einen Befehl über `cmd` aus (verstecktes Fenster). |
| ADB | `{ "adb": "shell settings put system screen_brightness 25" }` | Führt `adb` mit diesen Argumenten aus. |
| Warten | `{ "wait": 500 }` | Wartet Millisekunden. |
| Benachrichtigen | `{ "notify": "Fertig" }` | Gelber Vollbild-Hinweis mit Piepton. |
| Toast | `{ "toast": "Papierkorb geleert" }` | Kleine Meldung, die von selbst verschwindet. |
| Fokus | `{ "focus": 25 }` | Startet eine 25-Minuten-Fokus-Sitzung oder beendet die laufende. |
| Schalter | `{ "toggle": "ai_alerts" }` | Schaltet um: `ai_alerts` oder `lock_sync`. |
| Discord | `{ "discord": "mute" }` | Discord-Sprachaktion: `mute`, `deafen` oder `leave`. |

### Tasten

`ctrl`, `shift`, `alt`, `win` lassen sich mit `+` kombinieren. Benannte Tasten:

```text
enter esc tab space backspace delete home end pageup pagedown
left up right down printscreen insert
play_pause next prev stop vol_up vol_down mute
f1 … f24
. , - plus
Buchstaben (a–z) und Ziffern (0–9)
```

Beispiele: `"win+d"`, `"alt+f4"`, `"win+shift+s"`, `"ctrl+shift+esc"`, `"play_pause"`, `"vol_up"`.
`f13`–`f24` eignen sich als globale Kürzel in Discord oder anderen Apps.

### Open, cmd und adb

- `open` nutzt das `start` von Windows, akzeptiert also `calc`, `notepad`, `shell:Downloads`, `%LOCALAPPDATA%\...` und URLs.
- `cmd` ist eine echte `cmd`-Zeile. Pfade mit Leerzeichen in Anführungszeichen setzen:

  ```json
  { "cmd": "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)\"" }
  ```

- `adb`-Argumente werden an Leerzeichen getrennt. Halte sie einfach (`shell input keyevent KEYCODE_SLEEP`), keine Pfade mit
  Leerzeichen.

### Fokus-Modus

`{ "focus": 25 }` startet einen 25-Minuten-Countdown: Er beendet die in `focus_close` gelisteten Prozesse, färbt die obere
Leiste gelb und zeigt die Restzeit. Ein erneuter Druck auf eine Fokus-Taste bricht ab. Am Ende kommt eine
Vollbild-Benachrichtigung („Fokus vorbei. Mach eine Pause.“).

### Schalter

| Name | Standard | Wirkung |
|---|---|---|
| `ai_alerts` | an | Aus = mit `POST /notify?from=ai` gesendete Hinweise verwerfen; normale Hinweise kommen weiter an. |
| `lock_sync` | an | Aus = das Tablet folgt nicht mehr dem Sperren/Ruhezustand/Entsperren des PCs. |

Ausgeschaltete Schalter werden in `toggles-off.json` (in `.gitignore`) gespeichert und bleiben nach einem Neustart
von Server oder PC aus. Vorher lebten sie nur im Speicher und gingen wieder an.

Eine Taste mit einem Schalter in ihrem `do` bekommt eine LED und ein An/Aus-Aussehen. Editor und Server lehnen unbekannte
Schalter ab.

## Symbole

Eingebaute Namen (Linien-SVGs im HTML gezeichnet, nichts wird heruntergeladen):

```text
prev next play_pause mute vol_down vol_up focus timer lock folder globe code calculator
scissors monitor activity bell clock terminal music mic camera video power restart moon
cancel trash tasks desk_prev desk_next snap_left snap_right maximize minimize switch
move_screen cast close notepad clipboard smile search settings bluetooth wifi sliders
download tablet headphones link sun sun_dim mouse gamepad phone discord
```

Alles andere wird als Text angezeigt, ein Emoji geht also auch: `"icon": "🎮"`.

## Wetter

Die Vorhersage der Uhr kommt von [Open-Meteo](https://open-meteo.com) (kostenlos, ohne Schlüssel) und wird vom **PC**
abgerufen (`GET /weather`), das Tablet braucht also kein WLAN. Nur die Koordinaten in `location` werden gesendet. Ohne
Internet am PC läuft die Uhr trotzdem; der Wetterblock bleibt einfach leer.

## Der Editor

`slabdeck.exe edit` (oder die von `install-autostart.ps1` angelegte Startmenü-Verknüpfung **SlabDeck Editor**) öffnet den
Editor in einem eigenen nativen Fenster (Rust + WebView2). Der Server muss laufen.

- Seiten ziehen, um sie umzuordnen; Tasten zwischen Seiten und Ordnern ziehen.
- **Aufnehmen** zeichnet eine Tastenkombination von deiner Tastatur auf.
- **Testen** führt die gewählte Taste auf dem PC aus.
- **Speichern** prüft das Pult auf dem Server und schreibt `deck.json`; die vorherige Datei bleibt als `deck.json.bak`.
- Prüfung: mindestens eine Seite, Seitennamen, 1–8 Spalten, bekannte Schritte/Schalter/Ansichten, keine unbekannten Felder in Schritten.
- Der Editor liest die Symboltabelle aus `web/index.html`; behalte das Format `var ICONS = {` … `};`, wenn du die Oberfläche änderst.

Der Editor ist der einzige Client, der `PUT /config` darf: Er prüft, dass `Host` und `Origin` `127.0.0.1:8765` sind,
weil ein gespeichertes Pult Befehle ausführen kann.

## Beispiele

- [`deck.example.json`](../../deck.example.json) — vier volle Seiten: Medien, Fenster, Apps, System, Discord, Fokus,
  Tablet-Helligkeit, Energie.
- [Funktionen und Integrationen](funktionen.md) — Discord, G HUB, LoL, Mixer, Funk und das Folgen des PCs.
- [Benachrichtigungen](benachrichtigungen.md) — externe Auslöser und KI-Hooks.
