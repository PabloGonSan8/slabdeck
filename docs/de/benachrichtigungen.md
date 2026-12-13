# Benachrichtigungen und KI-Hooks

[README](../README/README.de.md) · [English](../en/notifications.md) · [Español](../es/avisos.md) · [Français](../fr/notifications.md) · **Deutsch**

Das Tablet ist ein guter Ort für Hinweise von Builds, Backups, langen Skripten und KI-Coding-Tools. Eine Benachrichtigung
färbt den Bildschirm gelb, blinkt, piept und wartet auf eine Berührung.

<p align="center">
  <img src="../assets/notify-en.png" alt="Vollbild-Benachrichtigung auf dem Tablet" width="760">
</p>

## Eine Benachrichtigung senden

Von jedem lokalen Prozess:

```powershell
curl.exe -s -X POST --data "Backup fertig" http://127.0.0.1:8765/notify
```

Oder mit JSON:

```powershell
curl.exe -s -X POST -H "Content-Type: application/json" --data '{\"text\":\"Rendern fertig\"}' http://127.0.0.1:8765/notify
```

| Detail | Wert |
|---|---|
| Methode | `POST /notify` |
| Body | Klartext oder JSON mit einem `text`-String |
| Grenze | 200 Zeichen pro Notiz; der Server behält die letzten 20 im Speicher |
| Standard | Leerer Text zeigt das eingebaute „Listo“ |
| Persistenz | Keine: ein Neustart von `slabdeck.exe` löscht den Verlauf |
| KI-Kennung | `POST /notify?from=ai` beachtet den Schalter **KI-Hinweise** |

Das Tablet zeigt die neueste Notiz im Vollbild. Antippen zum Schließen. Neue Notizen ersetzen die sichtbare.

## Eingebaute KI-Hooks

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

Das Skript kopiert `slabdeck.exe` nach `%LOCALAPPDATA%\Programs\slabdeck\` (damit ein Neubau nie einen Hook kaputtmacht,
der auf eine gesperrte Datei zeigt) und richtet jedes gefundene Tool ein:

| Tool | Wo | Was es hinzufügt |
|---|---|---|
| **Claude Code** | `~/.claude/settings.json` | einen `Stop`-Hook → `slabdeck.exe notify Claude` (Sicherung in `settings.json.bak-slabdeck`) |
| **Codex** | `~/.codex/config.toml` | `notify = ['…/slabdeck.exe', 'notify', 'Codex']` |
| **OpenCode** | `~/.config/opencode/plugins/deck-notify.js` | ein Plugin, das auf `session.idle` hört und `/notify?from=ai` aufruft |

Es ist idempotent: Erneutes Ausführen dupliziert keine Hooks. Ist ein Tool nicht installiert, wird es übersprungen. Hat
Codex schon eine `notify`-Zeile, lässt das Skript sie in Ruhe und gibt die Zeile zum manuellen Ergänzen aus.

### Claude-Code-Hook

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "\"C:/Users/du/AppData/Local/Programs/slabdeck/slabdeck.exe\" notify Claude" } ] }
    ]
  }
}
```

### Codex

```toml
notify = ['C:/Users/du/AppData/Local/Programs/slabdeck/slabdeck.exe', 'notify', 'Codex']
```

### OpenCode

Das Skript schreibt `~/.config/opencode/plugins/deck-notify.js`; es ruft bei `session.idle`
`fetch("http://127.0.0.1:8765/notify?from=ai", …)` auf. Enthalten sind die v2-API `setup()` und ein v1-Fallback `server()`.

## Jedes andere Tool

```powershell
target\release\slabdeck.exe notify MeinTool
```

Das ist ein winziger HTTP-Client mit 2 Sekunden Timeout. Er scheitert nie laut: Läuft das Pult nicht, arbeitet das KI-Tool
einfach weiter. Zusätzliche Argumente werden absichtlich ignoriert (Codex hängt eine JSON-Nutzlast an seinen `notify`-Befehl).

Oder den HTTP-Endpunkt direkt aufrufen:

```powershell
curl.exe -s -X POST --data "MeinTool fertig" "http://127.0.0.1:8765/notify?from=ai"
```

## Der Schalter KI-Hinweise

Füge eine Taste wie diese zu `deck.json` hinzu:

```json
{ "label": "KI-Hinweise", "icon": "bell", "color": "#FFC53D", "do": [{ "toggle": "ai_alerts" }] }
```

- **An** (Standard): KI-Hinweise werden angezeigt.
- **Aus**: `POST /notify?from=ai` wird still verworfen. Ein einfaches `POST /notify` (ohne `from=ai`) kommt weiter an.

> [!NOTE]
> `slabdeck.exe notify <Name>` sendet `?from=ai` und folgt daher ebenfalls dem Schalter. Nimm ein einfaches `curl` ohne
> `from=ai` für Hinweise, die immer erscheinen müssen.
>
> Der `notify`-**Schritt** in einer Taste ist kein KI-Hinweis; er erscheint immer.

## Testen

1. `slabdeck.exe` starten.
2. Ausführen:

   ```powershell
   curl.exe -s -X POST --data "Test" http://127.0.0.1:8765/notify
   ```

3. Die Taste **KI-Hinweise** ausschalten und ausführen:

   ```powershell
   curl.exe -s -X POST --data "Versteckt" "http://127.0.0.1:8765/notify?from=ai"
   ```

   Es sollte nichts erscheinen. Wieder einschalten und wiederholen; jetzt sollte es erscheinen.

4. Mit ausgeschaltetem Schalter `target\release\slabdeck.exe notify Test` ausführen; auch das wird verworfen.

## Sicherheit

- `slabdeck.exe` lauscht nur auf `127.0.0.1`.
- Ein POST mit einem anderen `Origin` als `http://127.0.0.1:8765` wird mit 403 abgelehnt; eine Webseite kann das Tablet also
  weder zuspammen noch Tasten drücken. `curl` und `slabdeck.exe notify` senden keinen `Origin` und funktionieren weiter.
- Jedes lokale Programm kann `/notify` und `/press` aufrufen. Das ist so gewollt; führe keinen nicht vertrauenswürdigen
  lokalen Code mit Zugriff auf deine Sitzung aus.
- Schreib niemals Discord-Secrets oder -Tokens in eine Benachrichtigung, ein Log oder einen Screenshot.
