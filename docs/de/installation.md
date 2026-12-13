# Installation

[README](../README/README.de.md) · [English](../en/installation.md) · [Español](../es/instalacion.md) · [Français](../fr/installation.md) · **Deutsch**

Diese Anleitung bringt ein Android-Tablet im Auslieferungszustand und einen Windows-PC zu einem funktionierenden Pult. Es ist
derselbe Weg wie beim Referenz-Tablet (Logoss L7-ET, Android 9, 1024×600).

<p align="center">
  <img src="../assets/deck-principal.png" alt="Das fertige Pult auf dem Referenz-Tablet" width="760">
</p>

## Bevor du anfängst

| Wo | Was | Prüfung |
|---|---|---|
| PC | Windows 10 oder 11 | `winver` |
| PC | Rust stable | `rustc --version`, `cargo --version` |
| PC | Android platform-tools (`adb` im `PATH`) | `adb version` |
| PC | Android SDK build-tools + eine platform | nur zum Bauen der APK nötig |
| PC | JDK 17 oder neuer | `javac -version`; das Build-Skript kann `JAVA_HOME` ableiten |
| Tablet | Android 5.0+ | Einstellungen → Über das Tablet |
| Tablet | USB-Debugging aktiviert | `adb devices` → `device` |
| Kabel | USB-**Daten**kabel, kein reines Ladekabel | das Tablet erscheint in `adb devices` |

> [!NOTE]
> Die PC-Seite ist nur für Windows: Sie nutzt `keybd_event`, WASAPI, WinRT-Funk und Windows-Sitzungsbenachrichtigungen.
> Die Android-App ist eine einfache WebView; sie braucht weder Google-Dienste noch Internet, um den PC zu erreichen.

## 1. Tablet vorbereiten

1. Einstellungen → Über das Tablet → siebenmal auf **Build-Nummer** tippen.
2. Einstellungen → Entwickleroptionen → **USB-Debugging** aktivieren.
3. Tablet mit dem PC verbinden und entsperren.
4. **„USB-Debugging zulassen?“** bestätigen und *Von diesem Computer immer zulassen* anhaken.
5. Prüfen:

   ```powershell
   adb devices
   ```

   Du willst sehen:

   ```text
   List of devices attached
   0123456789ABCDEF        device
   ```

   `unauthorized` heißt, der Dialog wurde nicht bestätigt (oder weggeklickt). Abziehen, wieder anstecken, Schritt 4
   wiederholen. `offline` heißt meist schlechtes Kabel/Hub oder ein hängender adb-Server: `adb kill-server; adb start-server`.

## 2. Android-App bauen

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1
```

Das Skript nutzt die SDK-Tools direkt — kein Gradle, kein Android-Studio-Projekt. Es:

1. kompiliert Manifest und Ressourcen mit `aapt2`;
2. kompiliert die Java-Quellen mit `javac` und wandelt sie mit `d8` um;
3. richtet die APK aus und signiert sie mit dem Standard-Debug-Schlüssel von Android;
4. schreibt `build\slabdeck.apk`.

Schlägt es fehl, prüfe `ANDROID_HOME` (Standard `%LOCALAPPDATA%\Android\Sdk`), ob `build-tools` und mindestens ein
`platforms\android-*` existieren und ob `javac` funktioniert. Das Skript setzt `JAVA_HOME` bei Bedarf für seinen eigenen Prozess.

## 3. Auf dem Tablet installieren

### Option A — volles Setup (empfohlen für ein eigenes Tablet)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1
```

Es macht drei Dinge:

| Schritt | Was es ändert | Umkehrbar? |
|---|---|---|
| Entrümpeln | sichert die Paketliste in `backup\`, entfernt jedes Paket aus `scripts\packages.txt`, deaktiviert Google Play Services | ja, mit `restore.ps1` (außer Drittanbieter-Malware, absichtlich weg) |
| Startbildschirm | installiert `build\slabdeck.apk`, aktiviert ihren `.Home`-Alias und macht sie zur Home-Activity | ja |
| Kiosk | macht die App zum Geräteinhaber, blendet Statusleiste / Letzte Apps / Sperrbildschirm aus, hält den Bildschirm per USB an, setzt Helligkeit und Animationen | ja, mit `restore.ps1` oder Werksreset |

> [!CAUTION]
> `scripts\packages.txt` ist auf das Referenz-Tablet zugeschnitten und enthält vorinstallierte Apps, die sich auf diesem
> Gerät wie Malware verhalten. **Lies die Liste, bevor du `setup.ps1` ausführst.** Bei einem anderen Modell entferne
> Zeilen, die du nicht kennst, oder nimm Option B.

### Option B — nur die App (aktuelles Android behalten)

```powershell
adb install -r -t build\slabdeck.apk
```

SlabDeck ist dann eine App wie jede andere: Sie erscheint in der App-Übersicht, Zurück oder Home verlassen sie, und Handy oder
Tablet bleiben, wie sie waren (Launcher, Benachrichtigungen, Sperrbildschirm). Nimm das, wenn das Gerät auch im Alltag
genutzt wird. `-t` ist nötig, weil die App als `testOnly` markiert ist (damit der Kiosk aus Option A rückgängig gemacht werden kann).

## 4. PC-Server starten

```powershell
cargo run --release
```

oder, nach dem Bauen:

```powershell
target\release\slabdeck.exe
```

Starte ihn **aus dem Repo-Ordner**: `deck.json` und `deck.example.json` werden aus dem aktuellen Verzeichnis gelesen.
Gibt es keine `deck.json`, wird das Beispiel genutzt, das Pult funktioniert also sofort.

Der Server:

- lauscht nur auf `127.0.0.1:8765`;
- baut den Tunnel `adb reverse tcp:8765 tcp:8765` alle 3 Sekunden neu auf;
- startet die Worker für Discord, League of Legends, CPU/RAM, Bluetooth-Akku und Windows-Sitzung.

Tablet anstecken. Die App verbindet sich selbst und zeigt die Tasten. Bleibt sie bei „Warte auf den PC…“, siehe
[Fehlerbehebung](fehlerbehebung.md).

### Versteckt bei der Anmeldung starten

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1
```

Es kopiert `slabdeck.exe` nach `%LOCALAPPDATA%\Programs\slabdeck\` (damit `cargo build` nie mit einer gesperrten exe
kollidiert), legt eine versteckte `SlabDeck.lnk` im Autostart-Ordner und eine Verknüpfung **SlabDeck Editor** im Startmenü
an. Beides entfernen mit:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1 -Remove
```

## 5. Prüfen

1. Das Tablet zeigt das Tastenraster, die Uhrzeit und CPU/RAM.
2. Drück eine harmlose Taste (zum Beispiel *Weiter* oder *Lauter*) und prüfe, ob der PC reagiert.
3. Schick eine Benachrichtigung:

   ```powershell
   curl.exe -s -X POST --data "Es geht" http://127.0.0.1:8765/notify
   ```

   Das Tablet sollte gelb werden. Antippen zum Schließen.
4. Öffne `http://127.0.0.1:8765/state` in einem Browser auf dem PC. Es muss JSON mit `pages`, `notes`, `load`,
   `batteries`, `focus` und `lol` liefern.
5. Optional: `target\release\slabdeck.exe edit` öffnet den Editor.

## Kiosk-Modus

Mit `setup.ps1` wird die App zum **Geräteinhaber** und heftet sich an:

- keine Statusleiste, kein Home, keine Letzten Apps, kein Sperrbildschirm;
- das Tablet ist nur noch das Pult;
- die Home-Taste tut außerhalb der App nichts.

Kiosk-Modus verlassen, ohne alles zu deinstallieren:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Dann die App neu öffnen (oder neu starten). Das ganze Setup rückgängig machen:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

`restore.ps1` entfernt den Admin, deinstalliert die App, aktiviert Play Services und die Systempakete aus `packages.txt`
wieder und stellt die von `setup.ps1` geänderten Android-Einstellungen wieder her.

## Aktualisieren

| Was sich geändert hat | Was ausführen |
|---|---|
| Rust-Server (`src/`) | laufendes Pult stoppen, `cargo build --release`, wieder starten |
| Tablet-Oberfläche (`web/`) | genauso: das HTML ist mit `include_str!` in `slabdeck.exe` eingebettet, also Server neu bauen |
| Android-App (`android/`) | `scripts\build-apk.ps1`, dann `adb install -r -t build\slabdeck.apk` (eigenes Tablet: `setup.ps1` erneut, oder mindestens `adb shell pm enable dev.slabdeck.tablet/.Home`) |
| Autostart-Kopie | nach dem Bauen `scripts\install-autostart.ps1` erneut ausführen |

`deck.json` wird bei jeder Anfrage gelesen, Änderungen (von Hand oder im Editor) brauchen also weder Neustart noch Neuinstallation.

## Nächste Schritte

- [Tasten, Ordner und Schritte konfigurieren](konfiguration.md)
- [Discord, LoL und G HUB einrichten](funktionen.md)
- [Benachrichtigungen senden und KI-Hooks installieren](benachrichtigungen.md)
- [Architektur und HTTP-API verstehen](architektur.md)
