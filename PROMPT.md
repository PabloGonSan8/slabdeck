# AI install prompt

A paste-ready prompt for **Claude Code**, **Codex**, **OpenCode** or any agent with shell access to a Windows PC.

Before pasting, replace `<REPO_URL>` with this repository's clone URL (the HTTPS or SSH URL from the GitHub
**Code** button). If the agent is already running inside the repository, it can skip the clone step.

---

You are installing **SlabDeck** on this Windows PC. SlabDeck turns an old Android tablet into a USB control deck:
a Rust server (`slabdeck.exe`) runs on the PC, and a tiny Android app shows a full-screen WebView. The tablet talks
to the PC through `adb reverse` over the USB cable. Nothing is exposed to the LAN.

Work step by step. After each phase, run the verification command and show me the result before continuing.

## Rules

- **Ask before anything destructive.** In particular, never run `scripts\setup.ps1` without my explicit approval:
  it removes the packages listed in `scripts\packages.txt`, disables Google Play Services and makes the app the
  device owner (kiosk mode).
- **Never print, copy, commit or paste secrets.** `discord.json`, `discord-token.json`, `.env`, `deck.json` and
  `lol-skills.json` are personal and gitignored. If you find a secret, do not echo it; tell me it exists and move on.
- **Do not overwrite an existing `deck.json`.** If it exists, back it up before changing anything.
- **Stop on failure.** If a command fails, report the exact error and the command instead of guessing or skipping
  ahead.
- **Use PowerShell** for the commands below. Run them from the repository root.
- **Do not install new global tools** unless a phase cannot continue without them. Tell me what is missing first.

## Phase 0 — Inspect the machine

Run and report:

```powershell
$PSVersionTable.PSVersion
[Environment]::OSVersion.VersionString
Get-Location
Get-ChildItem
rustc --version
cargo --version
adb version
java -version
echo $env:ANDROID_HOME
echo $env:JAVA_HOME
```

Confirm:

- Windows 10 or 11.
- Rust stable is installed and `cargo` works.
- `adb` is in `PATH` (or `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe` exists).
- Android SDK **build-tools** and at least one **platform** are installed (only needed to build the APK).
- JDK 17+ is available (only needed to build the APK).

If the current folder does not contain `Cargo.toml` with `name = "slabdeck"`, clone the repo into a short path
without spaces (for example `C:\dev\slabdeck`) and `Set-Location` into it:

```powershell
git clone <REPO_URL> C:\dev\slabdeck
Set-Location C:\dev\slabdeck
```

Do not continue until `Get-Location` is the repository root.

## Phase 1 — Build and smoke-test the server

```powershell
cargo build --release
Test-Path .\target\release\slabdeck.exe
```

Then start it **from the repository root** and leave it running in the background:

```powershell
Start-Process -FilePath .\target\release\slabdeck.exe -WorkingDirectory (Get-Location) -WindowStyle Hidden
Start-Sleep -Seconds 2
curl.exe -s http://127.0.0.1:8765/state
```

`/state` must return JSON containing `pages`, `notes`, `load` and `batteries`. If port 8765 is already in use, stop
and tell me; do not kill processes without asking.

If `deck.json` does not exist, create it from the example:

```powershell
if (-not (Test-Path .\deck.json)) { Copy-Item .\deck.example.json .\deck.json }
```

## Phase 2 — Prepare the tablet (no changes yet)

1. On the tablet: Settings → About tablet → tap **Build number** 7 times.
2. Settings → Developer options → enable **USB debugging**.
3. Connect it to the PC, unlock it and accept **“Allow USB debugging?”** (check *Always allow from this computer*).
4. Verify:

```powershell
adb devices
```

The tablet must appear as `device`. `unauthorized` means the dialog was not accepted; `offline` usually means a bad
cable/hub or a stuck adb server (`adb kill-server; adb start-server`).

## Phase 3 — Build and install the Android app

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-apk.ps1
Test-Path .\build\slabdeck.apk
```

If the build fails, report whether `aapt2`, `d8`, `apksigner`, a platform and `javac` were found. Do not install
anything until the APK exists.

You have two installation modes. **Ask me which one I want.**

### Option A — app only (safe default)

A normal app: keeps the current Android launcher, notifications and lock screen:

```powershell
adb install -r -t .\build\slabdeck.apk
```

### Option B — full kiosk setup (destructive)

Only after I explicitly approve it:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1
```

Before asking, **read `scripts\packages.txt` aloud** (package names only), explain that those apps will be removed,
that Google Play Services will be disabled and that the app becomes device owner. Tell me how to undo it:
`scripts\restore.ps1` or a factory reset. Then wait for my answer.

Verify in both modes:

```powershell
adb shell dumpsys window | Select-String mCurrentFocus
adb shell pm list packages dev.slabdeck.tablet
```

## Phase 4 — Verify the USB tunnel and the deck

```powershell
adb reverse --list
curl.exe -s -X POST --data "Install check" http://127.0.0.1:8765/notify
```

- `adb reverse --list` must show `<serial> tcp:8765 tcp:8765`. The server recreates it every 3 seconds.
- The tablet must turn yellow with the “Install check” notice. Touch it to dismiss.
- The tablet must show the key grid with the time and CPU/RAM.

If the tablet says “Waiting for the PC…”, troubleshoot in this order:

```powershell
Get-Process slabdeck -ErrorAction SilentlyContinue
adb reverse tcp:8765 tcp:8765
curl.exe -s http://127.0.0.1:8765/state
adb shell am force-stop dev.slabdeck.tablet
adb shell am start -n dev.slabdeck.tablet/.MainActivity
```

Do not change firewall rules or bind the server to `0.0.0.0`. The tunnel is the supported path.

## Phase 5 — Optional: start at login

Ask first. It copies the exe to `%LOCALAPPDATA%\Programs\slabdeck\` and creates a hidden Startup shortcut plus a
**SlabDeck Editor** Start-menu shortcut:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install-autostart.ps1
```

Undo with `.\scripts\install-autostart.ps1 -Remove`.

## Phase 6 — Optional: AI alerts

Ask first. This configures Claude Code, Codex and OpenCode **if they are installed**:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install-ai-alerts.ps1
```

Then verify:

```powershell
curl.exe -s -X POST --data "AI alert test" "http://127.0.0.1:8765/notify?from=ai"
```

The notice must appear while the **AI alerts** key is on. If it is off, `?from=ai` notices are intentionally
discarded; a plain `POST /notify` still works.

## Phase 7 — Optional integrations

Do these only if I ask for them. Each one has a manual step that cannot be automated safely.

### Discord voice keys

I must create a Discord application myself:

1. <https://discord.com/developers/applications> → **New Application**.
2. **OAuth2** → copy the **Client ID**.
3. **Reset Secret** → copy the **Client Secret**.
4. **Redirects** → add `http://localhost` and save.
5. Create `discord.json` in the repo root:

   ```json
   { "client_id": "YOUR_CLIENT_ID", "client_secret": "YOUR_CLIENT_SECRET" }
   ```

Do **not** ask me to paste the secret into the chat. Let me create the file. Restart `slabdeck.exe` with Discord
open; the first connection asks for authorization. Never commit `discord.json` or `discord-token.json`.

### League of Legends

If the game is not in `C:\Riot Games\League of Legends`, set `LOL_DIR` to its folder before starting the server.
The LoL screen only fills while a match is running. Do not try to read Riot credentials; the deck uses the local
Live Client Data API.

### Logitech G HUB

Logitech G HUB must be open. The deck talks to `lghub_agent.exe` on `ws://127.0.0.1:9010`. If the screen says G HUB
is not open, open G HUB and retry; there is no public API to fall back to.

## Phase 8 — Final verification

Run every check and report the output:

```powershell
adb devices
adb reverse --list
curl.exe -s http://127.0.0.1:8765/state
curl.exe -s -X POST --data "Final check" http://127.0.0.1:8765/notify
Get-Content .\deck.json -Raw | ConvertFrom-Json | Out-Null; "deck.json OK"
```

Then confirm on the tablet:

- Keys, folders and pages respond to touch.
- The clock appears after 60 seconds without touch.
- The notification shows and dismisses.
- `target\release\slabdeck.exe edit` opens the editor (the server must be running).

## Phase 9 — Report

Finish with a short report:

- What was installed and where.
- Which mode was used (app only or kiosk) and how to undo it.
- Any manual steps left (Discord app, `LOL_DIR`, G HUB).
- Any command that failed and what you did about it.
- Confirmation that no secret or personal file was printed, committed or added to the repo.

Do not commit anything unless I ask. Do not publish, push or open a pull request.
