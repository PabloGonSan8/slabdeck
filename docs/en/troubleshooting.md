# Troubleshooting

[README](../../README.md) · **English** · [Español](../es/problemas.md) · [Français](../fr/depannage.md) · [Deutsch](../de/fehlerbehebung.md)

Start with the basics:

```powershell
adb devices                         # tablet must say "device"
curl.exe -s http://127.0.0.1:8765/state
adb shell dumpsys window | Select-String mCurrentFocus
```

If `/state` returns JSON and the tablet still shows “Waiting for the PC…”, the problem is the tunnel or the app. If
`/state` fails, the problem is the server.

## Quick table

| Symptom | Likely cause | Fix |
|---|---|---|
| Tablet says “Waiting for the PC…” | no tunnel, server off, or adb missing | start `slabdeck.exe`, check `adb reverse --list`, see below |
| `adb devices` is empty | USB debugging off, charge-only cable, driver | enable debugging, change cable/port |
| `adb devices` says `unauthorized` | the dialog was not accepted | unplug, replug, accept “Always allow” |
| `adb devices` says `offline` | stuck adb or bad hub | `adb kill-server; adb start-server` |
| Keys do nothing | server stopped, config invalid, or error toast | check the tablet toast, `/state`, server console |
| Weather is empty | the PC cannot reach Open-Meteo, or `deck.json` has no `location` | check the PC's connection and `location` |
| `slabdeck.exe` exits immediately | port 8765 already in use | another deck instance; close it or check `netstat` |
| The tablet disconnects when a terminal is closed | `slabdeck.exe` was started from that terminal and died with it | run `scripts\restart.ps1`: it starts the deck detached, like autostart |
| The picture never changes (the clock is stuck) while the PC is fine | the tablet app hung | see [the tablet is frozen](#the-tablet-is-frozen) |
| Double-clicking `slabdeck.exe` opens the editor | a deck is already running | that is intentional: the editor is the second instance |
| Editor does not open | no WebView2 runtime and no Chromium browser | install the WebView2 Runtime (free, Microsoft) or open `http://127.0.0.1:8765/editor` |
| Discord says “not authorized” | missing/incorrect `discord.json` | register the app and restart with Discord open |
| LoL screen waits forever | game not running or `LOL_DIR` wrong | set `LOL_DIR`, start a match |
| G HUB screen says “not open” | `lghub_agent.exe` is not running | open G HUB |
| Tablet does not sleep/wake with the PC | `lock_sync` off or adb not reachable | turn the toggle on, check `adb shell input keyevent` |

## adb and the USB tunnel

`slabdeck.exe` looks for adb at `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe` first, then in `PATH`. If neither
works, the tunnel silently fails every 3 seconds.

```powershell
adb reverse --list
# expected: <serial> tcp:8765 tcp:8765

adb reverse tcp:8765 tcp:8765
```

If `adb reverse` works manually but not from `slabdeck.exe`, adb is probably not where the server expects. Put
platform-tools in `PATH` or install the SDK in the default location.

`unauthorized` is not a server problem: the tablet must accept the RSA fingerprint. Revoke USB debugging
authorizations in Developer options and reconnect if the dialog never appears.

## The tablet does not reconnect

1. Is `slabdeck.exe` running? The console prints `SlabDeck server on http://127.0.0.1:8765`; the autostart copy is hidden.
2. `adb reverse --list` shows the tunnel?
3. Open `http://127.0.0.1:8765/` on the **tablet** with a browser? (It should load the deck.)
4. Force-stop and reopen the SlabDeck app:

   ```powershell
   adb shell am force-stop dev.slabdeck.tablet
   adb shell am start -n dev.slabdeck.tablet/.MainActivity
   ```

   In kiosk mode Android ignores `force-stop`: use the steps in [the tablet is frozen](#the-tablet-is-frozen).

The app retries every 3 seconds. It also shows a native “Waiting for the PC…” page instead of a blank screen.

## The tablet is frozen

The picture never changes (the clock shows an old time and the seconds don't move), even though `/state` answers and
`adb reverse --list` shows the tunnel. It usually comes with `adb logcat` repeating `tile memory limits exceeded`: the
WebView ran out of drawing memory and the app stopped responding.

In kiosk mode the app is the device owner, so Android ignores `am force-stop`, and turning the screen off and on is
not enough either. Crash it on purpose and open it again:

```powershell
adb shell am crash dev.slabdeck.tablet                                # closes the app
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS  # dismisses the crash dialog and the home picker
adb shell am start -n dev.slabdeck.tablet/.Home                       # reopens it; it goes back to kiosk by itself
adb shell cmd package set-home-activity dev.slabdeck.tablet/.Home     # makes it the home screen again
```

Without the PC: hold the tablet's power button and pick **Restart**. If the home screen picker shows up, pick SlabDeck
and **Always**.

## Black screen, Chrome crashes or low memory

The reference tablet has 2 GB and Chrome 79. If the WebView dies:

```powershell
adb shell dumpsys meminfo dev.slabdeck.tablet
adb logcat -d | Select-String lowmemorykiller
```

Close heavy apps, keep the tablet dedicated, or run `setup.ps1` (it disables Google Play Services and removes
unneeded packages). The UI already avoids expensive CSS and limits GPU layers.

## `slabdeck.exe` will not start

- If port 8765 is busy, `Server::http` fails and the binary tries to open the editor. Check:

  ```powershell
  netstat -ano | findstr :8765
  ```

- Launching from Explorer can use the exe's folder as working directory. The app falls back to the build-time
  repository path, which breaks if the repo moved. Launch it from the repo folder, or use the autostart shortcut
  (it sets the working directory).

## A button does nothing

- Watch the tablet: errors are shown as a toast (“Error: …”) and stop the remaining steps.
- Validate the JSON:

  ```powershell
  Get-Content deck.json -Raw | ConvertFrom-Json | Out-Null
  ```

- `deck.json` must be strict JSON: no comments, no trailing commas.
- Check that the step name and key name exist. The editor validates them; hand-edited files may not.
- Remember `/press/0/0` is a **path**, not a command. The tablet cannot send arbitrary commands.

## Editor problems

- The editor needs the server: `slabdeck.exe edit` refuses to open if `127.0.0.1:8765` is not listening.
- It tries Edge, Chrome and Brave in `Program Files`, `Program Files (x86)` and `LOCALAPPDATA`. If none exists, it
  opens the URL in the default browser.
- Icons missing? The editor reads `var ICONS = {…}` from `web/index.html`; keep that exact format.
- Bad save? The server returns a readable validation error and leaves the old file untouched. The previous version
  is in `deck.json.bak`.

## Weather

The PC fetches the forecast from Open-Meteo (`GET /weather`, with Windows' `curl`) and hands it to the tablet: the tablet
needs no Wi-Fi. Only `location.lat`/`lon` are sent. If it fails, the clock still works and omits the weather.

## Notifications

- Nothing appears: is `slabdeck.exe` running? Does `curl` return `{"ok":true}`?
- AI notices are discarded when the **AI alerts** toggle is off. `slabdeck.exe notify` uses `?from=ai`, so it is also
  discarded. Use plain `POST /notify` for alerts that must always show.
- Empty text shows the built-in “Listo”.
- The server keeps only the last 20 notes, in memory; restarting clears them.

See [notifications](notifications.md).

## Discord

| Problem | Fix |
|---|---|
| “Discord is not open” | start the Discord desktop app; the deck reconnects every 5 s |
| Nothing happens | check `discord.json` has `client_id` and `client_secret` |
| No “Authorize” prompt | remove `discord-token.json`, restart `slabdeck.exe` with Discord open |
| A key works for you but not a friend | Discord only allows the app owner and up to 50 testers |
| Your mute state reverts | Discord undoes RPC changes when the deck closes; keep `slabdeck.exe` running |

The token file is personal and gitignored. Never paste its contents anywhere. If a secret was ever committed or
shared, reset it in the Discord Developer Portal.

## League of Legends

- The screen only fills while a match runs. Outside a game it waits.
- `LOL_DIR` must point to the folder that contains `Config\ItemSets.json`, by default
  `C:\Riot Games\League of Legends`.
- The build comes from whatever app imports it into the client (iTero, Blitz, Mobalytics, U.GG, OP.GG…). If it says
  “No build imported”, import one in champion select; until then the card shows your gold instead.
- A build for another champion shows up: it is an untagged set (iTero's) from an earlier import. Import again, or
  use an app that tags the champion.
- The learned skill order only appears after the deck has seen a full match with that champion. Edit
  `lol-skills.json` to force one.
- Icons come from `lol-cache/`. Without internet the PC cannot download new ones; delete the cache to retry.
- Enemy Flash timers are intentionally absent (Riot's rules).

See [features](features.md#league-of-legends).

## G HUB

- Open Logitech G HUB; the screen talks to `lghub_agent.exe` on `ws://127.0.0.1:9010`.
- A G HUB update can rename its internal paths. The screen reports the error; there is no public API to fall back to.
- If no mouse is found, the DPI/polling section is empty; lighting still lists devices if G HUB exposes them.

## Mixer and radios

- The mixer only lists apps that are currently producing sound. Play something to see the channel.
- Master volume is always present; system sounds appear as `system`.
- Radios need a Bluetooth/Wi-Fi adapter. “No adapter” means WinRT cannot see one.
- Changing a radio can take a second; the UI is optimistic and then re-reads the real state.
- Bluetooth device connect/disconnect can take several seconds; it runs on its own thread.

## Kiosk and restore

Exit kiosk mode:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Then reopen the app or reboot. Kiosk policies survive a reinstall with `-r` only after reactivation; if `force-lock`
stops working, remove and set the device owner again:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
adb shell dpm set-device-owner dev.slabdeck.tablet/.DeckAdmin
```

Undo the whole setup:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

If `set-device-owner` fails, the tablet still has accounts or another device admin. Remove accounts first (a
factory reset is the sure way).

## Debugging the WebView

The Android app enables WebView debugging. With the tablet connected:

```powershell
adb forward tcp:9222 localabstract:webview_devtools_remote_<pid>
# pid = adb shell pidof dev.slabdeck.tablet
```

Open `chrome://inspect` in Chrome on the PC. You can inspect the DOM, console, network and performance. This is how
the UI was profiled on the reference tablet.

Useful commands:

```powershell
adb shell top
adb shell dumpsys gfxinfo dev.slabdeck.tablet
adb logcat -d
```

## Still stuck?

Collect this before asking for help:

```powershell
adb devices
adb reverse --list
cargo --version
curl.exe -s http://127.0.0.1:8765/state
Get-Content deck.json -Raw
```

Remove personal paths, Discord secrets and tokens before sharing. The [build log](build-log.md) has the original
problems and fixes in chronological order (Spanish).
