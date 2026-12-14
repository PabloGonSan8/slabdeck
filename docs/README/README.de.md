<p align="center">
  <img src="../../docs/assets/banner-en.svg" alt="slabdeck: ein altes Android-Tablet wird zum USB-Steuerpult" width="100%">
</p>

<p align="center">
  <a href="../../README.md">🇬🇧 English</a> ·
  <a href="README.es.md">🇪🇸 Español</a> ·
  <a href="README.fr.md">🇫🇷 Français</a> ·
  <a href="../../docs/de/installation.md">Installieren</a> ·
  <a href="../../docs/de/konfiguration.md">Konfigurieren</a> ·
  <a href="../../docs/de/funktionen.md">Funktionen</a> ·
  <a href="../../PROMPT.md">KI-Installationsprompt</a>
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-000?logo=rust&logoColor=white">
  <img alt="Android 5+" src="https://img.shields.io/badge/Android-5.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%2F11-0078D4?logo=windows&logoColor=white">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-blue">
</p>

**Mach aus einem billigen oder vergessenen Android-Tablet ein kostenloses Steuerpult für deinen Windows-PC, per USB.**
Tasten mit Symbolen starten Tastenkürzel, Medientasten, Programme oder Befehle. Dazu gibt es einen Fokus-Timer, eine
Vollbild-Uhr unter dem Live-Himmel und Wetter deiner Stadt, einen Live-Lautstärkemixer, Bluetooth-/WLAN-Schalter, Logitech-G-HUB-Steuerung,
Discord-Sprachtasten, einen Begleitbildschirm für League of Legends und Vollbild-Hinweise (zum Beispiel „Claude ist fertig“).

Kein WLAN zwischen Tablet und PC. Keine Konten. Keine Abos. Keine offenen Ports im Netzwerk.

Die Oberfläche folgt der Anzeigesprache von Windows (Spanisch und Englisch sind enthalten); erzwinge eine mit
`"lang": "es"` oder `"lang": "en"` in `deck.json`. Tastenbeschriftungen und Hinweistexte bestimmst du selbst.

<p align="center">
  <img src="../../docs/assets/deck-principal.png" alt="Das Pult auf einem Android-Tablet mit 1024×600" width="820">
  <br>
  <sub>Das Referenz-Tablet (1024×600): Tasten, CPU/RAM live, Wetter, Seiten und LEDs.</sub>
</p>

## Warum es das gibt

Die meisten „Tablet als Stream Deck“-Projekte brauchen einen Server, ein Cloud-Konto oder einen Browser-Tab. Dieses hier ist
bewusst klein: eine einzige Rust-Binärdatei auf dem PC, eine winzige Android-App, die nur eine Vollbild-WebView ist, und
`adb reverse` über das USB-Kabel. Das Tablet muss nie im selben Netzwerk wie der PC sein.

| | |
|---|---|
| **Ein USB-Kabel** | `adb reverse` leitet `127.0.0.1:8765` des Tablets zum PC weiter. Kabel ab, und nichts geht kaputt. |
| **Eine Binärdatei** | `slabdeck.exe` liefert die Oberfläche, liest `deck.json`, drückt Tasten, mischt Audio und spricht mit lokalen Apps. |
| **Eine Konfigurationsdatei** | Bearbeite `deck.json` von Hand oder mit dem eingebauten Drag-and-drop-Editor. Das Tablet aktualisiert sich live. |
| **Kein Lock-in** | Die Oberfläche ist nur HTML/CSS/JS in der Binärdatei. Die Android-App hat ~200 Zeilen Java. |

## Was du bekommst

### Tasten, Ordner und Seiten
Ein 4×3-Raster aus Tasten, die wie echte aussehen, mehrere Seiten, Ordner mit Pfadleiste, Aktionen zum Gedrückthalten,
Status-LEDs und ein Desktop-Editor mit Drag & Drop, Tastenaufnahme, Live-Vorschau und Prüfung.

<p align="center">
  <img src="../../docs/assets/deck-folder.png" alt="Ordneransicht mit einer Volver-Taste (zurück)" width="820">
  <br>
  <sub>Ordner verhalten sich wie beim Stream Deck: Zurück-Taste, Pfadleiste und eine LED, wenn darin etwas aktiv ist.</sub>
</p>

### Uhr, Wetter und PC-Status
Nach 60 Sekunden ohne Berührung, oder über eine Taste `{"view":"clock"}`, wird das Pult zur großen Uhr, deren Ziffern beim
Minutenwechsel weiterrollen. Dahinter liegt der Himmel deiner Stadt in diesem Moment: Er folgt der Sonne vom Morgen- bis zum
Abendrot, klare Nächte haben Sterne und den Mond in seiner echten Phase, und Wolken, Nebel, Regen oder Schnee färben ihn grau.
Unter der Uhrzeit: das Datum, eine Tageslinie von Sonnenaufgang bis -untergang und das Wetter (gefühlte Temperatur,
Luftfeuchtigkeit, Wind, UV-Index und die nächsten 12 Stunden). Ein Tipp wechselt zwischen 24H und 12H. CPU/RAM bleiben in der
oberen Leiste des Pults; die Akkus der Bluetooth-Geräte erscheinen auch auf der Uhr.

<p align="center">
  <img src="../../docs/assets/deck-clock.png" alt="Die Uhr bei Nacht: große Ziffern über einem Sternenhimmel, das Datum, eine Linie von Sonnenaufgang bis -untergang und das Wetter der nächsten Stunden" width="820">
  <br>
  <img src="../../docs/assets/deck-clock-sky.png" alt="Dieselbe Uhr im Morgennebel, am Mittag und im Abendrot" width="820">
  <br>
  <sub>Der Himmel folgt der echten Sonne und dem echten Wetter: Morgennebel, Mittag und Abendrot.</sub>
</p>

### Vollbild-Benachrichtigungen
`POST /notify` färbt das Tablet gelb, lässt es blinken und piepen. Schick es aus einem Skript, einem Build, einem Backup oder
einem KI-Coding-Tool. Antippen zum Schließen.

<table>
  <tr>
    <td align="center"><img src="../../docs/assets/notify-en.png" alt="Vollbild-Hinweis: Claude finished" width="420"><br><sub>Beliebiger Text, von jedem lokalen Prozess.</sub></td>
    <td align="center"><img src="../../docs/assets/notify-es.png" alt="Vollbild-Hinweis: Claude ha terminado" width="420"><br><sub>Wird auch von den Hooks für Claude Code / Codex / OpenCode gesendet.</sub></td>
  </tr>
</table>

### Begleitbildschirme
Nicht alles passt in ein 4×3-Raster, deshalb öffnen manche Tasten eigene Bildschirme auf dem Tablet:

<table>
  <tr>
    <td align="center"><img src="../../docs/assets/deck-mixer.png" alt="Lautstärkemixer mit Master und Reglern pro App" width="420"><br><sub><b>Mixer</b> — Master + ein Regler und Stummschalter pro App.</sub></td>
    <td align="center"><img src="../../docs/assets/deck-radios.png" alt="Bluetooth- und WLAN-Schalter" width="420"><br><sub><b>Funk</b> — Bluetooth- und WLAN-Schalter, dazu gekoppelte Geräte.</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="../../docs/assets/deck-ghub.png" alt="Logitech G HUB: DPI, Abfragerate und Beleuchtung" width="420"><br><sub><b>G HUB</b> — DPI, Abfragerate und Beleuchtung einer Logitech-Maus.</sub></td>
    <td align="center"><img src="../../docs/assets/deck-lol.png" alt="Begleitbildschirm für League of Legends" width="420"><br><sub><b>League of Legends</b> — importierter Build (iTero, Blitz, Mobalytics, U.GG…) oder dein Gold, Skill-Reihenfolge, Ziele und Gegner.<br><i>Beispieldaten einer Partie.</i></sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><img src="../../docs/assets/deck-discord.png" alt="Discord-Anrufbildschirm mit Teilnehmern, Lautstärke pro Person und Anrufsteuerung" width="420"><br><sub><b>Discord-Anruf</b> — wer im Anruf ist und wer spricht, Lautstärke und Stummschaltung pro Person, dazu Mikro, Taubschalten und Auflegen.<br><i>Beispieldaten.</i></sub></td>
  </tr>
</table>

### Editor
`slabdeck.exe edit` öffnet einen Editor im Stil des Stream Deck in einem eigenen nativen Fenster (Rust + WebView2, in Windows
enthalten). Seiten und Tasten ziehen, ein Tastenkürzel mit der Tastatur aufnehmen, eine Taste testen und speichern. Der
Server prüft die Konfiguration und behält eine `.bak`.

<p align="center">
  <img src="../../docs/assets/editor.png" alt="SlabDeck Editor mit Seiten, Tasten und Eigenschaftenfeld" width="900">
</p>

## So funktioniert es

<p align="center">
  <img src="../../docs/assets/architecture.svg" alt="Tablet, USB-Tunnel, Rust-Server und lokale Integrationen" width="100%">
</p>

```text
Tablet: SlabDeck-App (Vollbild-WebView)  ──USB / adb reverse──▶  PC: slabdeck.exe (Rust, 127.0.0.1:8765)
  Tasten, Uhr, Hinweise, Bildschirme                           ├─ POST /notify      ◀─ Claude Code, Skripte…
                                                               ├─ POST /press/p/b   ─▶ Kürzel, Apps, Befehle
                                                               ├─ /mixer /radios /ghub /lol
                                                               └─ deck.json          (deine Tasten)
```

Das Tablet fragt `GET /state` ab; der Server antwortet mit Seiten, Notizen, CPU/RAM, Bluetooth-Akkus und ob gerade eine
League-Partie läuft. Tastendrücke gehen an `POST /press/<seite>/<taste>` und führen die Schritte aus deiner lokalen
`deck.json` aus — nie Text, den das Tablet sendet. Die vollständige API steht in [docs/de/architektur.md](../../docs/de/architektur.md).

## Schnellstart

### Voraussetzungen

| Auf dem PC (Windows 10/11) | Auf dem Tablet |
|---|---|
| [Rust](https://rustup.rs) (stable) | Android 5.0+ |
| [Android platform-tools](https://developer.android.com/tools/releases/platform-tools) (`adb` im `PATH`) | USB-Debugging aktiviert |
| Android SDK **build-tools** + eine **platform** und **JDK 17+** (nur zum Bauen der APK) | Ein USB-Kabel, das auch Daten überträgt |

### 1. USB-Debugging auf dem Tablet aktivieren
1. Einstellungen → Über das Tablet → 7-mal auf **Build-Nummer** tippen.
2. Einstellungen → Entwickleroptionen → **USB-Debugging** aktivieren.
3. Mit dem PC verbinden, entsperren und **„USB-Debugging zulassen?“** bestätigen (*immer zulassen* anhaken).
4. `adb devices` muss es als `device` auflisten. Steht dort `unauthorized`, Schritt 3 wiederholen.

### 2. App bauen und installieren (einmalig)
```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1   # build\slabdeck.apk, ohne Gradle
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1       # Installation + Startbildschirm + Kiosk + Entrümpeln
```

> [!CAUTION]
> `setup.ps1` entfernt die in [`scripts/packages.txt`](../../scripts/packages.txt) gelisteten Apps und macht die
> SlabDeck-App zum Geräteinhaber (Kiosk-Modus). Die Liste ist auf das Referenz-Tablet zugeschnitten. **Prüfe sie zuerst.**
> Alles rückgängig machen mit `scripts\restore.ps1` oder einem Zurücksetzen auf Werkseinstellungen.

Nutzt du das Gerät auch im Alltag? Installiere nur die App: Sie bleibt eine normale App und ersetzt nie den Launcher:
```powershell
adb install -r -t build\slabdeck.apk
```

### 3. Server starten
```powershell
cargo run --release      # oder target\release\slabdeck.exe, aus dem Repo-Ordner
```
Tablet anstecken: `slabdeck.exe` baut den USB-Tunnel alle 3 Sekunden neu auf und die App verbindet sich von selbst.

Versteckt bei der Anmeldung starten: `scripts\install-autostart.ps1` (`-Remove` macht es rückgängig).

### 4. Pass es an: Desktop-Editor öffnen
```powershell
Copy-Item deck.example.json deck.json
```
Im Editor, der Desktop-App, stellst du alles ein: Seiten, Tasten, Symbole, Aktionen, Stadt, Sprache.
Er braucht den laufenden Server (Schritt 3). Öffne ihn auf eine dieser Arten:

| Wie | Wann |
|---|---|
| Startmenü → **SlabDeck Editor** | nachdem `scripts\install-autostart.ps1` gelaufen ist |
| Doppelklick auf `slabdeck.exe` | der Server läuft bereits (z. B. Autostart): der zweite Start öffnet den Editor |
| `target\release\slabdeck.exe edit` | aus einem Terminal im Repo-Ordner |
| `http://127.0.0.1:8765/editor` im Browser | das Fenster öffnet sich nicht (kein WebView2 und kein Edge/Chrome/Brave) |

**Englisch oder Spanisch:** im Editor **Allgemeine Einstellungen → Sprache**, *English* wählen und speichern. Das stellt
Editor, Tablet und PC-Meldungen um. Oder `"lang": "en"` in `deck.json` eintragen.

Du kannst `deck.json` auch von Hand bearbeiten. Das Tablet übernimmt Änderungen sofort; kein Neustart, keine Neuinstallation.

## Konfiguration in 30 Sekunden

Eine Seite ist ein Raster aus Tasten. Jede Taste führt ihre `do`-Schritte der Reihe nach aus, öffnet einen Ordner (`buttons`) oder einen Bildschirm (`view`).

```json
{
  "location": { "name": "Berlin", "lat": 52.52, "lon": 13.405 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    { "name": "Haupt", "cols": 4, "buttons": [
      { "label": "PC sperren", "icon": "lock", "color": "#FF6B5E", "hold": true,
        "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] },
      { "label": "Fokus", "icon": "focus", "color": "#B08CFF", "buttons": [
        { "label": "25 Min", "icon": "focus", "do": [{ "focus": 25 }] }
      ] }
    ] }
  ]
}
```

| Schritt | Was er tut | Beispiel |
|---|---|---|
| `key` | Drückt eine Tastenkombination | `"ctrl+shift+m"`, `"win+d"`, `"play_pause"` |
| `open` | Öffnet Programm, Datei oder URL (wie Win+R) | `"calc"`, `"https://github.com"` |
| `cmd` | Führt einen Befehl in `cmd` aus | `"code D:\\projekte"` |
| `adb` | Führt `adb` mit Argumenten aus (für das Tablet selbst) | `"shell settings put system screen_brightness 25"` |
| `wait` | Wartet N Millisekunden | `500` |
| `notify` | Vollbild-Hinweis auf dem Tablet | `"Fertig"` |
| `toast` | Kleine Meldung, die von selbst verschwindet | `"Papierkorb geleert"` |
| `focus` | Startet oder beendet eine Fokus-Sitzung | `25` |
| `toggle` | Schaltet einen Schalter um (`ai_alerts`, `lock_sync`) | `"ai_alerts"` |
| `discord` | Discord-Sprachaktion (`mute`, `deafen`, `leave`) | `"mute"` |

Vollständige Referenz: [Konfiguration](../../docs/de/konfiguration.md) · [Funktionen](../../docs/de/funktionen.md).

## Alles benachrichtigen

```powershell
curl.exe -s -X POST --data "Backup fertig" http://127.0.0.1:8765/notify
```

Klartext oder JSON `{"text":"..."}`. Für KI-Tools installierst du die Hooks einmal:

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

Das richtet **Claude Code** (`Stop`-Hook), **Codex** (`notify`) und **OpenCode** (`session.idle`) ein, falls vorhanden.
Jedes andere Tool kann `slabdeck.exe notify <Name>` oder `POST /notify?from=ai` aufrufen. Die Taste **KI-Hinweise** schaltet
diese Hinweise ein und aus; normale Benachrichtigungen kommen weiter an. Siehe [Benachrichtigungen](../../docs/de/benachrichtigungen.md).

## Dokumentation

| Deutsch | English | Español | Français |
|---|---|---|---|
| [Installation und Kiosk](../../docs/de/installation.md) | [Installation](../../docs/en/installation.md) | [Instalación](../../docs/es/instalacion.md) | [Installation](../../docs/fr/installation.md) |
| [Konfigurationsreferenz](../../docs/de/konfiguration.md) | [Configuration](../../docs/en/configuration.md) | [Configuración](../../docs/es/configuracion.md) | [Configuration](../../docs/fr/configuration.md) |
| [Funktionen und Integrationen](../../docs/de/funktionen.md) | [Features](../../docs/en/features.md) | [Funciones](../../docs/es/funciones.md) | [Fonctionnalités](../../docs/fr/fonctionnalites.md) |
| [Benachrichtigungen und KI-Hooks](../../docs/de/benachrichtigungen.md) | [Notifications](../../docs/en/notifications.md) | [Avisos](../../docs/es/avisos.md) | [Notifications](../../docs/fr/notifications.md) |
| [Architektur und HTTP-API](../../docs/de/architektur.md) | [Architecture](../../docs/en/architecture.md) | [Arquitectura](../../docs/es/arquitectura.md) | [Architecture](../../docs/fr/architecture.md) |
| [Fehlerbehebung](../../docs/de/fehlerbehebung.md) | [Troubleshooting](../../docs/en/troubleshooting.md) | [Problemas](../../docs/es/problemas.md) | [Dépannage](../../docs/fr/depannage.md) |
| [Bauprotokoll](../../docs/de/protokoll.md) | [Build log](../../docs/en/build-log.md) | [Registro](../../docs/es/registro.md) | [Journal](../../docs/fr/journal.md) |
| [Hausautomation (geplant)](../../docs/de/hausautomation.md) | — | [Domótica](../../docs/es/domotica.md) | [Domotique](../../docs/fr/domotique.md) |
| [Mitwirken](../CONTRIBUTING/CONTRIBUTING.de.md) | [Contributing](../../CONTRIBUTING.md) | [Contribuir](../CONTRIBUTING/CONTRIBUTING.es.md) | [Contribuer](../CONTRIBUTING/CONTRIBUTING.fr.md) |
| [Sicherheitsrichtlinie](../../SECURITY.md) (Englisch) | [Security policy](../../SECURITY.md) | | |
| [Änderungsprotokoll](../../CHANGELOG.md) (Englisch) | [Changelog](../../CHANGELOG.md) | | |

Das Repo enthält außerdem [`PROMPT.md`](../../PROMPT.md): einen englischen Prompt zum Einfügen in Claude Code oder einen
anderen KI-Agenten, der das Projekt auf einem Windows-PC installiert und prüft.

## Projektaufbau

```text
src/            Rust-Server: HTTP, Tasten, Tunnel, Sitzungen, Mixer, Funk, G HUB, Discord, LoL
web/            Tablet-Oberfläche, Editor und Begleitbildschirme, alles in slabdeck.exe eingebettet
android/        Winzige WebView-App: Vollbild, normale App oder (per Setup) Startbildschirm + Kiosk
scripts/        build-apk, setup, restore, autostart, KI-Hinweise, packages.txt
i18n/           Übersetzungen der Oberfläche (`es.json`, `en.json`; Text wird per Schlüssel gesucht)
docs/           Mehrsprachige Anleitungen, Screenshots, Protokoll und Hausautomationsplan
PROMPT.md      Prompt zum Einfügen, der das Projekt mit einem KI-Agenten installiert
SECURITY.md    Bedrohungsmodell und Meldung von Schwachstellen
CHANGELOG.md   Änderungen pro Version
deck.example.json
```

## Sicherheit

- `slabdeck.exe` lauscht **nur** auf `127.0.0.1`. Das Tablet erreicht es über `adb reverse`, nicht über das LAN.
- Tasten führen genau das aus, was in **deiner** `deck.json` steht, nie Text vom Tablet.
- POSTs aus dem Browser werden abgelehnt, außer der `Origin` ist `http://127.0.0.1:8765`; eine beliebige Website kann also
  keine Tasten drücken oder Befehle ausführen.
- Jeder lokale Prozess auf deinem PC kann `/notify` und `/press` aufrufen. Schreib nichts in `deck.json`, das du nicht auch
  ein lokales Programm auslösen lassen würdest.
- Persönliche Dateien (`deck.json`, `discord.json`, `.env`, `discord-token.json`, `lol-skills.json`) stehen in
  `.gitignore`. Lies [`SECURITY.md`](../../SECURITY.md), bevor du einen Fork veröffentlichst.

## Referenz-Tablet

| | |
|---|---|
| Modell | Logoss L7-ET (`alps`, USB `0E8D:2008`) |
| SoC / RAM | MediaTek MT6735M, 32 Bit / 2 GB |
| Android | 9 (API 28), meldet „10“ |
| Bildschirm | 1024×600 |
| WebView | Chrome 79 |

Die Oberfläche ist absichtlich ES5 mit altem CSS, damit sie auf Chrome 79 mit einer langsamen GPU läuft. Messungen und
Sackgassen stehen im [Bauprotokoll](../../docs/de/protokoll.md).

## Lizenz

MIT. Siehe [LICENSE](../../LICENSE). Die Ziffern der Uhr nutzen [Martian Mono](https://github.com/evilmartians/mono)
unter der SIL Open Font License 1.1 ([web/fonts/OFL.txt](../../web/fonts/OFL.txt)).

SlabDeck wird nicht von Riot Games unterstützt und spiegelt nicht die Ansichten oder Meinungen von Riot Games oder
offiziell an der Produktion oder Verwaltung von Riot-Games-Eigentum beteiligten Personen wider. Riot Games und alle
zugehörigen Eigentümer sind Marken oder eingetragene Marken von Riot Games, Inc. Discord und Logitech G HUB sind Marken
ihrer Inhaber; SlabDeck steht in keiner Verbindung zu ihnen.
