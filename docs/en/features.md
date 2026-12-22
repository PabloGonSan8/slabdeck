# Features and integrations

[README](../../README.md) · **English** · [Español](../es/funciones.md) · [Français](../fr/fonctionnalites.md) · [Deutsch](../de/funktionen.md)

Everything here is optional. The core deck (keys, folders, pages, clock, notifications) works without Discord,
Logitech G HUB or League of Legends.

## The tablet follows the PC

While `slabdeck.exe` runs, the tablet screen follows the Windows session:

| On the PC | On the tablet |
|---|---|
| Lock (Win+L, the *Lock PC* key…) | screen off |
| Unlock | screen on |
| Sleep or shut down | screen off |
| Resume without a password prompt | screen on |
| `slabdeck.exe` closed or cable out for more than 60 s | screen off (Android app v2) |
| Tablet plugged in while the PC is unlocked | screen on |

It works through a hidden top-level window that receives Windows session and power notifications
(`WTSRegisterSessionNotification`, `WM_POWERBROADCAST`, `WM_QUERYENDSESSION`) and runs
`adb shell input keyevent KEYCODE_SLEEP/KEYCODE_WAKEUP`.

Switch it off with a key running `{ "toggle": "lock_sync" }` (*System › Tablet › Follow the PC* in the example
deck). `svc power stayon usb` only prevents the idle timeout; it does not block `KEYCODE_SLEEP`.

## Clock, weather and idle

<p align="center">
  <img src="../assets/deck-clock.png" alt="Clock screen at night: large digits over a starry sky, the date, a sunrise-to-sunset line and the weather with the next hours" width="760">
  <br>
  <img src="../assets/deck-clock-sky.png" alt="The same clock at dawn in fog, at midday and at dusk" width="760">
</p>

- Opens with a `{"view":"clock"}` key, or automatically after 60 seconds without touch. Touch anywhere to return to
  the keys.
- **The time is the screen.** Large monospaced digits (Martian Mono); the ones that change roll over each minute, and
  the seconds sit in a small tile. If the tablet enlarges text, the digits shrink to fit.
- **The sky behind it is real.** Night, dawn, day and dusk follow the forecast's sunrise and sunset (dawn and dusk last
  45 minutes either side); by day a glow travels the sun's arc. Clear nights get stars and the moon in its real phase;
  clouds, fog, rain, snow and storms veil the sky.
- **The day line** under the date runs from midnight to midnight: lit from sunrise to sunset, with a dot at now, and
  “4 h 38 min of daylight left” or “Sunrise in …” beside the date.
- **Weather band:** temperature and condition, max/min, feels like, humidity, wind with its direction, UV index with
  its level, and the next 12 hours in steps of 3 (with the chance of rain when it is 20 % or more).
- **24H / 12H** switch on the screen itself. The choice is saved in `deck.json` (`"hour12"`); without it, the
  language decides.
- During a focus session the digits count the session down in amber. Without the PC, the city chip turns red and
  says so.
- Weather comes from Open-Meteo, fetched **by the PC** (`GET /weather`, every 15 minutes), so the tablet needs no
  Wi-Fi. Only `location` coordinates are sent.
- Bluetooth device batteries are also shown on the clock screen.

## PC load and Bluetooth batteries

The top bar shows CPU and RAM usage sampled every 2 seconds (`GetSystemTimes`, `GlobalMemoryStatusEx`), red at
85 % or more. Next to the time, one chip per connected Bluetooth device that reports a battery, read every minute
through `DEVPKEY_Bluetooth_Battery` (Classic) or the GATT Battery service (Low Energy). Red at 20 % or less.
Nothing is shown when no device reports a battery.

CPU and RAM are stacked one above the other. To remove them: in the editor, *General settings › CPU and RAM on the
tablet › Hide* (saves `"show_load": false` in `deck.json`).

## Focus mode

A key with `{"focus": 25}`:

1. closes the executables in `focus_close` (best effort);
2. starts a 25-minute countdown in the top bar;
3. sends a full-screen notification when it ends;
4. pressing another focus key cancels the session.

The countdown survives UI reloads because the server owns the timer.

## Volume mixer

<p align="center">
  <img src="../assets/deck-mixer.png" alt="Master and per-app volume faders with mute buttons" width="760">
</p>

`{"view":"mixer"}` opens a screen with:

- the master volume;
- one fader per app currently playing sound, grouped by executable (Chrome, Discord, Spotify…);
- a mute button per channel; raising a muted channel unmutes it;
- Windows system sounds as a separate channel.

Backend: WASAPI (`IAudioEndpointVolume` + `ISimpleAudioVolume` session API), no extra dependencies. The page is
embedded in `slabdeck.exe` and polls every 1.5 s.

## Bluetooth and Wi-Fi

<p align="center">
  <img src="../assets/deck-radios.png" alt="Bluetooth and Wi-Fi switches" width="760">
</p>

`{"view":"radios"}` shows two large switches for the PC's radios, using WinRT `Windows.Devices.Radios`:

- Bluetooth on/off;
- Wi-Fi on/off;
- a sheet of paired Bluetooth devices to connect/disconnect, with icons for headphones, mouse, keyboard,
  gamepad and phone.

If a radio has no adapter it shows “No adapter” and the switch is disabled. A test that reads the radios without
changing anything: `cargo test radios -- --ignored --nocapture`.

## Logitech G HUB

<p align="center">
  <img src="../assets/deck-ghub.png" alt="G HUB DPI, polling rate and lighting controls" width="760">
</p>

`{"view":"ghub"}` controls a Logitech mouse without leaving the deck:

- DPI levels of the active profile;
- polling rate (1000/500/250/125 Hz);
- lighting brightness per device, with an off/on button.

It talks to `lghub_agent.exe` over its local websocket (`ws://127.0.0.1:9010`, subprotocol `json`). G HUB has no
public API: the paths were read from its `resources\app.asar` and may change after a G HUB update. **G HUB must be
running.** If it is closed, the screen shows “G HUB is not open”.

## Discord voice

<p align="center">
  <img src="../assets/deck-folder.png" alt="A folder with Discord controls" width="760">
</p>

Keys with `{"discord":"mute" | "deafen" | "leave"}` control Discord voice through its local RPC pipe
(`\\.\pipe\discord-ipc-N`) and show the live state on the tablet:

- microphone crossed out in red while muted;
- headphones crossed out while deafened;
- red phone while in a voice channel, grey when not;
- the tablet flips the icon immediately on touch and confirms with the server.

### One-time Discord setup

Discord only lets the app's own developer control voice (plus up to 50 testers), so each user registers a free app:

1. Open <https://discord.com/developers/applications> → **New Application** (for example “SlabDeck”).
2. **OAuth2** → copy the **Client ID**.
3. **Reset Secret** → copy the **Client Secret**.
4. In **Redirects**, add `http://localhost` and save.
5. Create `discord.json` in the deck folder (it is gitignored):

   ```json
   { "client_id": "123456789012345678", "client_secret": "your-secret" }
   ```

6. Restart `slabdeck.exe` with Discord open. Discord asks **Authorize** once; the token is cached in
   `discord-token.json` (also gitignored) and renewed automatically.

Limitations: Discord undoes RPC voice changes when the connection closes, so the deck keeps one open. If the deck
stops, Discord restores your previous mute/deafen state. Only the app owner and its testers can use the keys.

### Call screen

While you are in a voice channel, the top bar shows a **Back to Discord** pill. It opens `/discord/ui`, a screen of its
own on the tablet:

- everyone in the call with their picture, name and “You” on yours; whoever talks lights up with a green ring
  (Discord's `SPEAKING_START`/`SPEAKING_STOP` events) and a red icon marks who muted or deafened themselves;
- per-person volume from 0 to 200 % (100 % = Discord's default) and a button to mute just that person. As in
  Discord, this only changes what you hear;
- big **Mic**, **Deafen** and **Hang up** keys with their live state.

After hanging up it goes back to the deck by itself in about 3 seconds. The tablet has no internet, so the PC
downloads the pictures (`/discord/avatar/…`) and keeps them in `discord-cache/` (gitignored; delete it to empty it).

Performance: the screen asks the PC every 0.8 s only while it is open and has no animations; the green ring
switches instantly. If a League match is running at the same time, only the **Back to LoL** pill shows.

## League of Legends

<p align="center">
  <img src="../assets/deck-lol.png" alt="LoL screen with imported build, abilities, objectives and enemies" width="760">
  <br>
  <sub>Sample match data, rendered by the real screen at 1024×600.</sub>
</p>

When a match starts, the tablet opens the LoL screen by itself (if `deck.json` has a `{"view":"lol"}` key) and
returns to the panel when the match ends. You can also open it with a key.

What it shows:

| Section | Data |
|---|---|
| **Build** | The item set your build app imports into the client (`<League>\Config\ItemSets.json`): iTero, Blitz, Mobalytics, U.GG, OP.GG, Porofessor or one you made by hand. A set tagged with your champion wins; otherwise an untagged one (iTero's is untagged) is used, with a warning if it is older than the match. Sets for other maps are skipped. Marks items you already own, highlights the next one and shows the gold still needed, counting components in your inventory. Long builds wrap onto more lines. |
| **Your gold** (no build) | With no build for your champion the card still shows your items, their gold value, your total gold (items + unspent) against the item gold of your lane rival and of the average enemy, and the gold you have to spend. |
| **Abilities** | Q/W/E/R with rank pips and a **“Level up Q”** hint when you have unspent points. |
| **Skill order** | Build apps do not leave the order in the client, so the deck learns yours from each match and saves it per champion in `lol-skills.json` (`{"Ahri":"QEWQQRQ…"}`). Edit that file to force an order. It only learns if it sees the match from the start; the current match overrides the saved order up to the point it has seen. |
| **Objectives** | Dragon, elder dragon, baron and inhibitor countdowns, calculated from the live event feed. Timings are constants at the top of `web/lol.html`; update them if Riot changes the map. |
| **Enemies** | Level, KDA, items, death timer, CS, and their item gold against your total gold (items + unspent; red = they are ahead). Your lane rival is tagged; the richest enemy is ringed in red if they are ahead of you. |

Data sources:

- [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api), served by the game at
  `https://127.0.0.1:2999` while a match runs (self-signed certificate; the server uses Windows' `curl.exe -k`).
- The client's `ItemSets.json` for the build, whichever app imported it.
- Data Dragon for champion/item/spell icons and static data. The PC downloads each file once into `lol-cache/`
  and serves it at `/lol/dd/…`, because the tablet has no internet.

If League is not in `C:\Riot Games\League of Legends`, set the `LOL_DIR` environment variable to its folder before
starting `slabdeck.exe`.

> [!NOTE]
> Riot's rules for apps forbid showing enemy summoner spell cooldowns, so the deck does not show Flash timers.
> Enemy item gold and CS come from the same scoreboard data the game shows with Tab.
> The game does not reveal enemies' unspent gold, so it is not counted: their real total may be higher.

### Which build shows

The client keeps every item set in `ItemSets.json`, yours or an app's. The tablet skips empty sets and sets for another
map (an ARAM set does not show on the Rift) and picks:

1. **One tagged with your champion.** If several are, the one lowest in the file wins.
2. **Otherwise one for "All champions".** iTero's wins among those; without iTero, the one lowest in the file.
3. **If there is none**, the card shows your gold.

| Source | Tagged with a champion? | What happens |
|---|---|---|
| Your set with the champion ticked | Yes | Always shows for that champion. |
| Your set for "All champions" | No | Shows only if nothing else does, and loses to iTero's. |
| Blitz, Mobalytics, U.GG, OP.GG, Porofessor | Usually yes | Competes with yours for the same champion. |
| iTero | No | Fallback for champions without their own set. It holds the last champion you imported, so it may be another one: the tablet warns if it predates the match by a lot. |

To always get yours, keep **one set per champion**. If an app imports another for the same champion, delete one of them.
If you don't use iTero and don't want another champion's build by mistake, delete its set in the client.

**Making a set in the client:** *Collection → Items → Create new item set*. Pick the map and tick your champion under
*Champions*, not "All". The set's name does not matter for picking it; the ticked champion does.

**Block names:** the tablet reads each block's name (in English, like the ones apps create):

| Name contains | Shown as | Effect |
|---|---|---|
| `Start` (`Starting Items`) | Start | Display only. |
| `Build` (`Item Build`) | Build | **Main block:** highlights the next item and the gold still needed. |
| `Alternate` (`Alternate Items`) | Options | Situational items. |
| `Potion` | — | Hidden. |
| anything else (`New Block`…) | its name | Display only, no next item. |

A new block is called `New Block`: rename the main one to `Build` to get the next-item hint.

Several full builds for one champion (say top and jungle) cannot be chosen from the tablet: the last one shows. Put the
situational items in an `Alternate` block of the same set.

## Notifications and AI hooks

Covered in [notifications](notifications.md): `POST /notify`, the `deck notify` command, Claude Code, Codex and
OpenCode hooks, and the **AI alerts** toggle.

## Editor

Covered in [configuration](configuration.md#the-editor): `slabdeck.exe edit`, drag & drop, key capture, test, validation
and automatic `.bak`.
