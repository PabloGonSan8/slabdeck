# Configuration

[README](../../README.md) · **English** · [Español](../es/configuracion.md) · [Français](../fr/configuration.md) · [Deutsch](../de/konfiguration.md)

The whole deck is described by `deck.json` in the repository folder. It is personal (gitignored). If it does not
exist, `deck.example.json` is used, so the app still works.

```powershell
Copy-Item deck.example.json deck.json
target\release\slabdeck.exe edit        # visual editor (server must be running)
```

Edits are live: the tablet re-reads the deck on every `/state` poll (about 1.5 s). No restart, no reinstall.

## The shape of a deck

```json
{
  "location": { "name": "Madrid", "lat": 40.4168, "lon": -3.7038 },
  "focus_close": ["Discord.exe", "WhatsApp.exe"],
  "pages": [
    {
      "name": "Main",
      "cols": 4,
      "buttons": [
        { "label": "Lock PC", "icon": "lock", "color": "#FF6B5E", "hold": true,
          "do": [{ "cmd": "rundll32.exe user32.dll,LockWorkStation" }] }
      ]
    }
  ]
}
```

| Key | Required | Meaning |
|---|---|---|
| `lang` | no | UI language: `"es"`, `"en"`, or `"auto"`/absent to follow the Windows display language. |
| `location` | no | City name + latitude/longitude for the clock's weather (`name`, `lat`, `lon`). |
| `hour12` | no | Clock time format: `true` = 12-hour (6:30 PM), `false` = 24-hour (18:30), absent = what the language uses. Set from the clock's 24H/12H switch or the editor. |
| `show_load` | no | `false` hides CPU and RAM from the top bar. Missing = shown. Also in the editor. |
| `focus_close` | no | Executables closed when a focus session starts, e.g. `Discord.exe`. |
| `pages` | yes | Array of pages. At least one. |
| `page.name` | yes | Label in the tab bar. |
| `page.cols` | no | Columns, 1–8. Default 4. |
| `page.buttons` | yes | Array of buttons/folders. |

The built-in strings (clock, mixer, editor, errors) come from `i18n/<lang>.json`; your `label` texts are never
translated. The editor exposes the same setting under **General settings → Language**. Changing `lang` makes the
tablet reload by itself.

## Buttons

A button is one of three things:

| Kind | How | Result |
|---|---|---|
| **Action** | `"do": [ ... ]` | Runs the steps in order on the PC. |
| **Folder** | `"buttons": [ ... ]` | Opens a sub-menu. Any depth. |
| **Screen** | `"view": "clock" \| "mixer" \| "radios" \| "ghub" \| "lol"` | Opens a tablet screen. |

| Field | Meaning |
|---|---|
| `label` | Text under the key. Required by the editor. |
| `icon` | One of the built-in SVG names, or any text/emoji (shown as-is). |
| `color` | CSS color for the icon, e.g. `"#5AA9FF"`. |
| `hold` | `true` = run only after holding ~0.65 s, with a progress fill. Use for destructive actions. |
| `cols` | Folder only: columns inside the folder (defaults to the page's). |
| `do` | Array of steps. |
| `buttons` | Folder contents. |
| `view` | Opens a dedicated screen. |

### Folders

A folder opens from the key you touched, shows *Volver* as its first key (the tablet adds it, do not put it in the
JSON), and keeps the same number of rows as the page that opened it. The breadcrumb at the top is tappable, and a
right swipe also goes back. The folder LED is on while something inside is on.

```json
{ "label": "Focus", "icon": "focus", "color": "#B08CFF", "buttons": [
  { "label": "15 min", "icon": "timer", "do": [{ "focus": 15 }] },
  { "label": "25 min", "icon": "focus", "do": [{ "focus": 25 }] }
] }
```

### Hold to confirm

```json
{ "label": "Shut down", "icon": "power", "color": "#FF6B5E", "hold": true,
  "do": [{ "cmd": "shutdown /s /t 15" }, { "toast": "Shutting down in 15 s" }] }
```

A short tap only shows “Hold to confirm”. Useful for lock, shutdown, close window, empty recycle bin.

### Screen buttons

```json
{ "label": "Mixer", "icon": "sliders", "color": "#8FD3FF", "view": "mixer" }
{ "label": "Clock", "icon": "clock", "color": "#FFC53D", "view": "clock" }
```

`view` screens: `clock`, `mixer`, `radios`, `ghub`, `lol`. The clock also appears automatically after 60 seconds
without touching the screen.

## Steps

A button's `do` array runs top to bottom. The first error stops the button and shows a toast; the remaining steps
are skipped.

| Step | JSON | What it does |
|---|---|---|
| Key | `{ "key": "ctrl+shift+m" }` | Presses a key combination. |
| Open | `{ "open": "calc" }` | Opens a program, file, folder or URL like Win+R. |
| Command | `{ "cmd": "code D:\\projects" }` | Runs a command through `cmd` (hidden window). |
| ADB | `{ "adb": "shell settings put system screen_brightness 25" }` | Runs `adb` with those arguments. |
| Wait | `{ "wait": 500 }` | Waits milliseconds. |
| Notify | `{ "notify": "Done" }` | Full-screen yellow alert with a beep. |
| Toast | `{ "toast": "Recycle bin emptied" }` | Small self-dismissing message. |
| Focus | `{ "focus": 25 }` | Starts a 25-minute focus session, or cancels the running one. |
| Toggle | `{ "toggle": "ai_alerts" }` | Flips a switch: `ai_alerts` or `lock_sync`. |
| Discord | `{ "discord": "mute" }` | Discord voice action: `mute`, `deafen` or `leave`. |

### Keys

`ctrl`, `shift`, `alt`, `win` can be combined with `+`. Named keys:

```text
enter esc tab space backspace delete home end pageup pagedown
left up right down printscreen insert
play_pause next prev stop vol_up vol_down mute
f1 … f24
. , - plus
letters (a–z) and digits (0–9)
```

Examples: `"win+d"`, `"alt+f4"`, `"win+shift+s"`, `"ctrl+shift+esc"`, `"play_pause"`, `"vol_up"`.
`f13`–`f24` are useful as global shortcuts in Discord or other apps.

### Open, cmd and adb

- `open` uses Windows' `start`, so it accepts `calc`, `notepad`, `shell:Downloads`, `%LOCALAPPDATA%\...` and URLs.
- `cmd` is a real `cmd` line. Use quotes for paths with spaces:

  ```json
  { "cmd": "powershell -NoProfile -Command \"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)\"" }
  ```

- `adb` arguments are split on whitespace. Keep them simple (`shell input keyevent KEYCODE_SLEEP`), not paths with
  spaces.

### Focus mode

`{ "focus": 25 }` starts a 25-minute countdown: it kills the processes listed in `focus_close`, turns the top bar
yellow and shows the remaining time. Pressing a focus key again cancels it. At the end it sends a full-screen
notification (“Focus over. Take a break.”).

### Toggles

| Name | Default | Effect |
|---|---|---|
| `ai_alerts` | on | Off = discard notices sent with `POST /notify?from=ai`; normal notices still arrive. |
| `lock_sync` | on | Off = the tablet stops following the PC's lock/sleep/unlock state. |

Toggles you switch off are saved in `toggles-off.json` (gitignored) and stay off after restarting the server or the
PC. They used to live only in memory and came back on.

A button with a toggle in its `do` gets an LED and an on/off look. The editor and the server reject unknown toggles.

## Icons

Built-in names (line SVGs drawn in the HTML, nothing downloaded):

```text
prev next play_pause mute vol_down vol_up focus timer lock folder globe code calculator
scissors monitor activity bell clock terminal music mic camera video power restart moon
cancel trash tasks desk_prev desk_next snap_left snap_right maximize minimize switch
move_screen cast close notepad clipboard smile search settings bluetooth wifi sliders
download tablet headphones link sun sun_dim mouse gamepad phone discord
```

Anything else is shown as text, so an emoji works: `"icon": "🎮"`.

## Weather

The clock's forecast comes from [Open-Meteo](https://open-meteo.com) (free, no key), fetched by the **PC**
(`GET /weather`), so the tablet needs no Wi-Fi. Only the coordinates in `location` are sent. Without internet on the
PC the clock still works; the weather block is simply empty.

## The editor

`slabdeck.exe edit` (or the **SlabDeck Editor** Start-menu shortcut created by `install-autostart.ps1`) opens the editor
in its own native window (Rust + WebView2). The server must be running.

- Drag pages to reorder them; drag buttons between pages and folders.
- **Capture** records a key combination from your keyboard.
- **Test** runs the selected button on the PC.
- **Save** validates the deck server-side and writes `deck.json`, keeping the previous file as `deck.json.bak`.
- Validation: at least one page, page names, 1–8 columns, known steps/toggles/views, no unknown fields in steps.
- The editor reads the icon table from `web/index.html`; keep the `var ICONS = {` … `};` format if you edit the UI.

The editor is the only client allowed to `PUT /config`: it checks `Host` and `Origin` are `127.0.0.1:8765`,
because a saved deck can run commands.

## Examples

- [`deck.example.json`](../../deck.example.json) — four full pages: media, windows, apps, system, Discord, focus,
  tablet brightness, power.
- [Features and integrations](features.md) — Discord, G HUB, LoL, mixer, radios and the PC-follow behaviour.
- [Notifications](notifications.md) — external triggers and AI hooks.
