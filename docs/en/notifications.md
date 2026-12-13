# Notifications and AI hooks

[README](../../README.md) · **English** · [Español](../es/avisos.md) · [Français](../fr/notifications.md) · [Deutsch](../de/benachrichtigungen.md)

The tablet is a good place to see alerts from builds, backups, long scripts and AI coding tools. A notification
turns the screen yellow, blinks, beeps and waits for a touch.

<p align="center">
  <img src="../assets/notify-en.png" alt="Full-screen notification on the tablet" width="760">
</p>

## Send a notification

From any local process:

```powershell
curl.exe -s -X POST --data "Backup finished" http://127.0.0.1:8765/notify
```

Or with JSON:

```powershell
curl.exe -s -X POST -H "Content-Type: application/json" --data '{\"text\":\"Rendering done\"}' http://127.0.0.1:8765/notify
```

| Detail | Value |
|---|---|
| Method | `POST /notify` |
| Body | Plain text, or JSON with a `text` string |
| Limit | 200 characters per note; the server keeps the latest 20 in memory |
| Default | Empty text shows the built-in “Listo” |
| Persistence | Not persisted: restarting `slabdeck.exe` clears the history |
| AI flag | `POST /notify?from=ai` respects the **AI alerts** toggle |

The tablet shows the newest note full screen. Touch it to dismiss. New notes replace the visible one.

## Built-in AI hooks

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-ai-alerts.ps1
```

The script copies `slabdeck.exe` to `%LOCALAPPDATA%\Programs\slabdeck\` (so rebuilding never breaks a hook that points at
a locked file) and configures every tool it finds:

| Tool | Where | What it adds |
|---|---|---|
| **Claude Code** | `~/.claude/settings.json` | a `Stop` hook → `slabdeck.exe notify Claude` (backs up to `settings.json.bak-slabdeck`) |
| **Codex** | `~/.codex/config.toml` | `notify = ['…/slabdeck.exe', 'notify', 'Codex']` |
| **OpenCode** | `~/.config/opencode/plugins/deck-notify.js` | a plugin that listens to `session.idle` and calls `/notify?from=ai` |

It is idempotent: running it again does not duplicate hooks. If a tool is not installed, it is skipped. If Codex
already has a `notify` line, the script leaves it alone and prints the line to add manually.

### Claude Code hook

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [ { "type": "command", "command": "\"C:/Users/you/AppData/Local/Programs/slabdeck/slabdeck.exe\" notify Claude" } ] }
    ]
  }
}
```

### Codex

```toml
notify = ['C:/Users/you/AppData/Local/Programs/slabdeck/slabdeck.exe', 'notify', 'Codex']
```

### OpenCode

The script writes `~/.config/opencode/plugins/deck-notify.js`; it calls
`fetch("http://127.0.0.1:8765/notify?from=ai", …)` on `session.idle`. It includes both the v2 `setup()` API and a
v1 `server()` fallback.

## Any other tool

```powershell
target\release\slabdeck.exe notify MyTool
```

This is a tiny HTTP client with a 2-second timeout. It never fails loudly: if the deck is not running, the AI tool
keeps working. Extra arguments are ignored on purpose (Codex appends a JSON payload to its `notify` command).

Or call the HTTP endpoint directly:

```powershell
curl.exe -s -X POST --data "MyTool finished" "http://127.0.0.1:8765/notify?from=ai"
```

## The AI alerts switch

Add a key like this to `deck.json`:

```json
{ "label": "AI alerts", "icon": "bell", "color": "#FFC53D", "do": [{ "toggle": "ai_alerts" }] }
```

- **On** (default): AI notices are shown.
- **Off**: `POST /notify?from=ai` is silently discarded. A plain `POST /notify` (no `from=ai`) still arrives.

> [!NOTE]
> `slabdeck.exe notify <Name>` sends `?from=ai`, so it follows the toggle too. Use a plain `curl` without `from=ai`
> for alerts that must always appear.
>
> The `notify` **step** inside a button is not an AI notice; it always shows.

## Test it

1. Start `slabdeck.exe`.
2. Run:

   ```powershell
   curl.exe -s -X POST --data "Test" http://127.0.0.1:8765/notify
   ```

3. Turn the **AI alerts** key off and run:

   ```powershell
   curl.exe -s -X POST --data "Hidden" "http://127.0.0.1:8765/notify?from=ai"
   ```

   Nothing should appear. Turn it on and repeat; it should appear.

4. With the toggle off, run `target\release\slabdeck.exe notify Test`; it is also discarded.

## Security

- `slabdeck.exe` listens only on `127.0.0.1`.
- A POST with an `Origin` other than `http://127.0.0.1:8765` is rejected with 403, so a web page cannot spam the
  tablet or press keys. `curl` and `slabdeck.exe notify` send no `Origin` and keep working.
- Any local program can call `/notify` and `/press`. That is by design; do not run untrusted local code with access
  to your session.
- Never put Discord secrets or tokens in a notification, a log or a screenshot.
