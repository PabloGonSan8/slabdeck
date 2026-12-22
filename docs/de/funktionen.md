# Funktionen und Integrationen

[README](../README/README.de.md) · [English](../en/features.md) · [Español](../es/funciones.md) · [Français](../fr/fonctionnalites.md) · **Deutsch**

Alles hier ist optional. Der Kern des Pults (Tasten, Ordner, Seiten, Uhr, Benachrichtigungen) funktioniert ohne Discord,
Logitech G HUB oder League of Legends.

## Das Tablet folgt dem PC

Solange `slabdeck.exe` läuft, folgt der Tablet-Bildschirm der Windows-Sitzung:

| Am PC | Am Tablet |
|---|---|
| Sperren (Win+L, die Taste *PC sperren*…) | Bildschirm aus |
| Entsperren | Bildschirm an |
| Ruhezustand oder Herunterfahren | Bildschirm aus |
| Fortsetzen ohne Passwortabfrage | Bildschirm an |
| `slabdeck.exe` beendet oder Kabel länger als 60 s ab | Bildschirm aus (Android-App v2) |
| Tablet angesteckt, während der PC entsperrt ist | Bildschirm an |

Das läuft über ein verstecktes Top-Level-Fenster, das Sitzungs- und Energiebenachrichtigungen von Windows empfängt
(`WTSRegisterSessionNotification`, `WM_POWERBROADCAST`, `WM_QUERYENDSESSION`) und
`adb shell input keyevent KEYCODE_SLEEP/KEYCODE_WAKEUP` ausführt.

Abschalten mit einer Taste, die `{ "toggle": "lock_sync" }` ausführt (*Sistema › Tablet › Seguir al PC* im Beispielpult).
`svc power stayon usb` verhindert nur das Abschalten bei Inaktivität; es blockiert `KEYCODE_SLEEP` nicht.

## Uhr, Wetter und Leerlauf

<p align="center">
  <img src="../assets/deck-clock.png" alt="Die Uhr bei Nacht: große Ziffern über einem Sternenhimmel, das Datum, eine Linie von Sonnenaufgang bis -untergang und das Wetter der nächsten Stunden" width="760">
  <br>
  <img src="../assets/deck-clock-sky.png" alt="Dieselbe Uhr im Morgennebel, am Mittag und im Abendrot" width="760">
</p>

- Öffnet sich mit einer Taste `{"view":"clock"}` oder automatisch nach 60 Sekunden ohne Berührung. Irgendwo antippen,
  um zu den Tasten zurückzukehren.
- **Die Uhrzeit ist der Bildschirm.** Große Ziffern mit fester Breite (Martian Mono); die sich ändernden rollen jede
  Minute weiter, die Sekunden stehen in einer kleinen Kachel. Vergrößert das Tablet den Text, schrumpfen die Ziffern,
  bis sie passen.
- **Der Himmel dahinter ist echt.** Nacht, Morgenrot, Tag und Abendrot folgen Sonnenauf- und -untergang der Vorhersage
  (Morgen- und Abendrot dauern 45 Minuten davor und danach); tagsüber wandert ein Schein den Sonnenbogen entlang. Klare
  Nächte haben Sterne und den Mond in seiner echten Phase; Wolken, Nebel, Regen, Schnee und Gewitter verschleiern den Himmel.
- **Die Tageslinie** unter dem Datum reicht von Mitternacht bis Mitternacht: hell von Sonnenauf- bis -untergang, mit
  einem Punkt für jetzt, und neben dem Datum die verbleibende Tageslichtzeit oder die Zeit bis zum Sonnenaufgang.
- **Wetterleiste:** Temperatur und Wetterlage, Max/Min, gefühlte Temperatur, Luftfeuchtigkeit, Wind mit Richtung,
  UV-Index mit Stufe und die nächsten 12 Stunden in 3er-Schritten (mit Regenwahrscheinlichkeit ab 20 %).
- **24H / 12H**-Schalter direkt auf dem Bildschirm. Die Wahl wird in `deck.json` gespeichert (`"hour12"`); ohne sie
  entscheidet die Sprache.
- Während einer Fokus-Sitzung zählen die Ziffern die Sitzung in Bernstein herunter. Ohne PC wird das Stadt-Kärtchen rot
  und sagt es.
- Das Wetter kommt von Open-Meteo, abgerufen **vom PC** (`GET /weather`, alle 15 Minuten), das Tablet braucht also
  kein WLAN. Nur die Koordinaten aus `location` werden gesendet.
- Die Akkus der Bluetooth-Geräte werden auch auf der Uhr angezeigt.

## PC-Last und Bluetooth-Akkus

Die obere Leiste zeigt CPU- und RAM-Auslastung, alle 2 Sekunden gemessen (`GetSystemTimes`, `GlobalMemoryStatusEx`), rot ab
85 %. Neben der Uhrzeit ein Chip pro verbundenem Bluetooth-Gerät, das einen Akkustand meldet, jede Minute gelesen über
`DEVPKEY_Bluetooth_Battery` (Classic) oder den GATT-Battery-Dienst (Low Energy). Rot bei 20 % oder weniger.
Meldet kein Gerät einen Akku, wird nichts angezeigt.

CPU und RAM stehen untereinander. Zum Ausblenden: im Editor *Allgemeine Einstellungen › CPU und RAM auf dem Tablet ›
Ausblenden* (speichert `"show_load": false` in `deck.json`).

## Fokus-Modus

Eine Taste mit `{"focus": 25}`:

1. schließt die Programme aus `focus_close` (nach bestem Bemühen);
2. startet einen 25-Minuten-Countdown in der oberen Leiste;
3. schickt am Ende eine Vollbild-Benachrichtigung;
4. ein Druck auf eine andere Fokus-Taste bricht die Sitzung ab.

Der Countdown überlebt Neuladen der Oberfläche, weil der Server den Timer besitzt.

## Lautstärkemixer

<p align="center">
  <img src="../assets/deck-mixer.png" alt="Master- und App-Lautstärkeregler mit Stummschaltern" width="760">
</p>

`{"view":"mixer"}` öffnet einen Bildschirm mit:

- der Master-Lautstärke;
- einem Regler pro App, die gerade Ton abspielt, gruppiert nach Programm (Chrome, Discord, Spotify…);
- einem Stummschalter pro Kanal; einen stummen Kanal hochziehen hebt die Stummschaltung auf;
- den Windows-Systemklängen als eigenem Kanal.

Backend: WASAPI (`IAudioEndpointVolume` + Sitzungs-API `ISimpleAudioVolume`), keine zusätzlichen Abhängigkeiten. Die Seite
ist in `slabdeck.exe` eingebettet und fragt alle 1,5 s ab.

## Bluetooth und WLAN

<p align="center">
  <img src="../assets/deck-radios.png" alt="Bluetooth- und WLAN-Schalter" width="760">
</p>

`{"view":"radios"}` zeigt zwei große Schalter für die Funkmodule des PCs, über WinRT `Windows.Devices.Radios`:

- Bluetooth an/aus;
- WLAN an/aus;
- eine Liste gekoppelter Bluetooth-Geräte zum Verbinden/Trennen, mit Symbolen für Kopfhörer, Maus, Tastatur, Gamepad und Telefon.

Hat ein Funkmodul keinen Adapter, zeigt es „Kein Adapter“ und der Schalter ist deaktiviert. Ein Test, der die Funkmodule
liest, ohne etwas zu ändern: `cargo test radios -- --ignored --nocapture`.

## Logitech G HUB

<p align="center">
  <img src="../assets/deck-ghub.png" alt="G HUB: DPI, Abfragerate und Beleuchtung" width="760">
</p>

`{"view":"ghub"}` steuert eine Logitech-Maus, ohne das Pult zu verlassen:

- DPI-Stufen des aktiven Profils;
- Abfragerate (1000/500/250/125 Hz);
- Helligkeit der Beleuchtung pro Gerät, mit An/Aus-Taste.

Es spricht mit `lghub_agent.exe` über dessen lokalen Websocket (`ws://127.0.0.1:9010`, Subprotokoll `json`). G HUB hat keine
öffentliche API: Die Pfade wurden aus `resources\app.asar` gelesen und können sich nach einem G-HUB-Update ändern.
**G HUB muss laufen.** Ist es geschlossen, zeigt der Bildschirm „G HUB ist nicht geöffnet“.

## Discord-Sprache

<p align="center">
  <img src="../assets/deck-folder.png" alt="Ein Ordner mit Discord-Steuerung" width="760">
</p>

Tasten mit `{"discord":"mute" | "deafen" | "leave"}` steuern die Discord-Sprache über dessen lokale RPC-Pipe
(`\\.\pipe\discord-ipc-N`) und zeigen den Live-Zustand auf dem Tablet:

- Mikrofon rot durchgestrichen, wenn stumm;
- Kopfhörer durchgestrichen, wenn taub geschaltet;
- rotes Telefon im Sprachkanal, grau sonst;
- das Tablet wechselt das Symbol sofort beim Antippen und bestätigt mit dem Server.

### Einmalige Discord-Einrichtung

Discord lässt nur den Entwickler der App (plus bis zu 50 Tester) die Sprache steuern, also registriert jeder Nutzer eine
kostenlose App:

1. <https://discord.com/developers/applications> öffnen → **New Application** (zum Beispiel „SlabDeck“).
2. **OAuth2** → die **Client ID** kopieren.
3. **Reset Secret** → das **Client Secret** kopieren.
4. Unter **Redirects** `http://localhost` hinzufügen und speichern.
5. `discord.json` im Pult-Ordner anlegen (steht in `.gitignore`):

   ```json
   { "client_id": "123456789012345678", "client_secret": "dein-secret" }
   ```

6. `slabdeck.exe` bei geöffnetem Discord neu starten. Discord fragt einmal nach **Autorisieren**; das Token wird in
   `discord-token.json` zwischengespeichert (ebenfalls in `.gitignore`) und automatisch erneuert.

Einschränkungen: Discord macht RPC-Sprachänderungen rückgängig, wenn die Verbindung schließt, daher hält das Pult eine offen.
Stoppt das Pult, stellt Discord deinen vorherigen Stumm-/Taub-Zustand wieder her. Nur der App-Besitzer und seine Tester
können die Tasten nutzen.

### Anruf-Bildschirm

Solange du in einem Sprachkanal bist, zeigt die obere Leiste die Schaltfläche **Zurück zu Discord**. Sie öffnet
`/discord/ui`, einen eigenen Bildschirm auf dem Tablet:

- alle im Anruf mit Bild, Name und „Du“ bei dir; wer spricht, leuchtet mit einem grünen Ring (Discords Ereignisse
  `SPEAKING_START`/`SPEAKING_STOP`), ein rotes Symbol zeigt, wer sich stumm oder taub geschaltet hat;
- Lautstärke pro Person von 0 bis 200 % (100 % = Discords Standard) und eine Taste, um nur diese Person stumm zu
  schalten. Wie in Discord ändert das nur, was du hörst;
- große Tasten **Mikro**, **Taub** und **Auflegen** mit Live-Zustand.

Nach dem Auflegen geht es nach etwa 3 Sekunden von selbst zurück zum Deck. Das Tablet hat kein Internet, deshalb lädt
der PC die Bilder (`/discord/avatar/…`) und speichert sie in `discord-cache/` (in `.gitignore`; zum Leeren löschen).

Leistung: Der Bildschirm fragt den PC nur, solange er offen ist, alle 0,8 s und hat keine Animationen; der grüne Ring
wechselt sofort. Läuft gleichzeitig ein LoL-Spiel, erscheint nur **Zurück zu LoL**.

## League of Legends

<p align="center">
  <img src="../assets/deck-lol.png" alt="LoL-Bildschirm mit importiertem Build, Fähigkeiten, Zielen und Gegnern" width="760">
  <br>
  <sub>Beispieldaten einer Partie, gerendert vom echten Bildschirm in 1024×600.</sub>
</p>

Wenn eine Partie beginnt, öffnet das Tablet den LoL-Bildschirm von selbst (wenn `deck.json` eine Taste `{"view":"lol"}`
hat) und kehrt am Ende der Partie zum Pult zurück. Du kannst ihn auch per Taste öffnen.

Was er zeigt:

| Abschnitt | Daten |
|---|---|
| **Build** | Das Item-Set, das deine Build-App in den Client importiert (`<League>\Config\ItemSets.json`): iTero, Blitz, Mobalytics, U.GG, OP.GG, Porofessor oder ein selbst gebautes. Ein Set mit deinem Champion gewinnt; sonst wird ein ungetaggtes genutzt (das von iTero ist ungetaggt), mit Warnung, wenn es älter als die Partie ist. Sets für andere Karten werden übersprungen. Markiert Items, die du schon hast, hebt das nächste hervor und zeigt das noch nötige Gold, inklusive Komponenten im Inventar. Lange Builds brechen in mehrere Zeilen um. |
| **Dein Gold** (ohne Build) | Ohne Build für deinen Champion zeigt die Karte trotzdem deine Items, ihren Goldwert, dein Gesamtgold (Items + nicht ausgegeben) gegenüber dem Item-Gold deines Lane-Gegners und des durchschnittlichen Gegners sowie das ausgebbare Gold. |
| **Fähigkeiten** | Q/W/E/R mit Rangpunkten und einem Hinweis **„Q steigern“**, wenn du ungenutzte Punkte hast. |
| **Skill-Reihenfolge** | Build-Apps hinterlassen die Reihenfolge nicht im Client, also lernt das Pult deine aus jeder Partie und speichert sie pro Champion in `lol-skills.json` (`{"Ahri":"QEWQQRQ…"}`). Bearbeite die Datei, um eine Reihenfolge zu erzwingen. Es lernt nur, wenn es die Partie von Anfang an sieht; die aktuelle Partie überschreibt die gespeicherte Reihenfolge bis zu dem Punkt, den sie gesehen hat. |
| **Ziele** | Countdowns für Drache, Ahnendrache, Baron und Inhibitoren, berechnet aus dem Live-Ereignisstrom. Die Zeiten sind Konstanten oben in `web/lol.html`; anpassen, wenn Riot die Karte ändert. |
| **Gegner** | Level, KDA, Items, Todes-Timer, CS und ihr Item-Gold gegenüber deinem Gesamtgold (Items + nicht ausgegeben; rot = Gegner vorn). Dein Lane-Gegner ist markiert; der reichste Gegner ist rot umrandet, wenn er vor dir liegt. |

Datenquellen:

- [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api), vom Spiel während einer Partie unter
  `https://127.0.0.1:2999` bereitgestellt (selbstsigniertes Zertifikat; der Server nutzt `curl.exe -k` von Windows).
- Die `ItemSets.json` des Clients für den Build, egal welche App sie importiert hat.
- Data Dragon für Champion-/Item-/Zauber-Symbole und statische Daten. Der PC lädt jede Datei einmal nach `lol-cache/` und
  liefert sie unter `/lol/dd/…` aus, weil das Tablet kein Internet hat.

Liegt League nicht in `C:\Riot Games\League of Legends`, setze vor dem Start von `slabdeck.exe` die Umgebungsvariable
`LOL_DIR` auf den Ordner.

> [!NOTE]
> Riots Regeln für Apps verbieten, die Abklingzeiten gegnerischer Beschwörerzauber anzuzeigen, daher zeigt das Pult keine
> Flash-Timer. Item-Gold und CS der Gegner stammen aus denselben Anzeigetafel-Daten, die das Spiel mit Tab zeigt.
> Das nicht ausgegebene Gold der Gegner verrät das Spiel nicht, es zählt also nicht mit: Ihr echter Gesamtwert kann
> höher sein.

### Welcher Build angezeigt wird

Der Client speichert alle Item-Sets in `ItemSets.json`, deine wie die von Apps. Das Tablet überspringt leere Sets und
Sets für eine andere Karte (ein ARAM-Set erscheint nicht auf der Kluft) und wählt:

1. **Ein Set, das deinem Champion zugeordnet ist.** Gibt es mehrere, gewinnt das unterste in der Datei.
2. **Sonst eines für „Alle Champions“.** Davon gewinnt das von iTero; ohne iTero das unterste in der Datei.
3. **Gibt es keines**, zeigt die Karte dein Gold.

| Herkunft | Champion zugeordnet? | Was passiert |
|---|---|---|
| Dein Set mit angehaktem Champion | Ja | Erscheint immer für diesen Champion. |
| Dein Set für „Alle Champions“ | Nein | Erscheint nur, wenn nichts anderes da ist, und verliert gegen das von iTero. |
| Blitz, Mobalytics, U.GG, OP.GG, Porofessor | Meist ja | Konkurriert mit deinem für denselben Champion. |
| iTero | Nein | Ersatz für Champions ohne eigenes Set. Es enthält den zuletzt importierten Champion, also vielleicht einen anderen: Das Tablet warnt, wenn es deutlich älter als das Spiel ist. |

Damit immer deines erscheint, behalte **ein Set pro Champion**. Importiert eine App ein weiteres für denselben Champion,
lösche eines. Nutzt du iTero nicht, lösche sein Set im Client.

**Set im Client anlegen:** *Sammlung → Gegenstände → Neues Set erstellen*. Wähle die Karte und hake unter *Champions*
deinen Champion an, nicht „Alle“. Der Name des Sets zählt für die Wahl nicht, der angehakte Champion schon.

**Blocknamen:** Das Tablet liest den Namen jedes Blocks (auf Englisch, wie die von Apps erstellten):

| Name enthält | Angezeigt als | Wirkung |
|---|---|---|
| `Start` (`Starting Items`) | Start | Nur Anzeige. |
| `Build` (`Item Build`) | Build | **Hauptblock:** hebt das nächste Item und das fehlende Gold hervor. |
| `Alternate` (`Alternate Items`) | Options | Situative Items. |
| `Potion` | — | Ausgeblendet. |
| anderes (`New Block`…) | sein Name | Nur Anzeige, kein nächstes Item. |

Ein neuer Block heißt `New Block`: Benenne den Hauptblock in `Build` um, um den Hinweis aufs nächste Item zu bekommen.

Mehrere vollständige Builds für einen Champion (etwa Top und Jungle) lassen sich am Tablet nicht wählen: Der letzte
erscheint. Lege Situatives in einen `Alternate`-Block desselben Sets.

## Benachrichtigungen und KI-Hooks

Siehe [Benachrichtigungen](benachrichtigungen.md): `POST /notify`, der Befehl `deck notify`, die Hooks für Claude Code, Codex
und OpenCode und der Schalter **KI-Hinweise**.

## Editor

Siehe [Konfiguration](konfiguration.md#der-editor): `slabdeck.exe edit`, Drag & Drop, Tastenaufnahme, Testen, Prüfung und
automatische `.bak`.
