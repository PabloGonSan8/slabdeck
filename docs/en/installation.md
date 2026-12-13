# Installation

[README](../../README.md) · **English** · [Español](../es/instalacion.md) · [Français](../fr/installation.md) · [Deutsch](../de/installation.md)

This guide takes a stock Android tablet and a Windows PC to a working deck. It is the same path used for the
reference tablet (Logoss L7-ET, Android 9, 1024×600).

<p align="center">
  <img src="../assets/deck-principal.png" alt="The finished deck on the reference tablet" width="760">
</p>

## Before you start

| Where | What | Check |
|---|---|---|
| PC | Windows 10 or 11 | `winver` |
| PC | Rust stable | `rustc --version`, `cargo --version` |
| PC | Android platform-tools (`adb` in `PATH`) | `adb version` |
| PC | Android SDK build-tools + one platform | only needed to build the APK |
| PC | JDK 17 or newer | `javac -version`; the build script can derive `JAVA_HOME` |
| Tablet | Android 5.0+ | Settings → About |
| Tablet | USB debugging enabled | `adb devices` → `device` |
| Cable | USB **data** cable, not charge-only | the tablet appears in `adb devices` |

> [!NOTE]
> The PC side is Windows-only: it uses `keybd_event`, WASAPI, WinRT radios and Windows session notifications.
> The Android app is a plain WebView; it does not need Google services or an internet connection to reach the PC.

## 1. Prepare the tablet

1. Settings → About tablet → tap **Build number** seven times.
2. Settings → Developer options → enable **USB debugging**.
3. Connect the tablet to the PC and unlock it.
4. Accept **“Allow USB debugging?”** and check *Always allow from this computer*.
5. Verify:

   ```powershell
   adb devices
   ```

   You want:

   ```text
   List of devices attached
   0123456789ABCDEF        device
   ```

   `unauthorized` means the dialog was not accepted (or was dismissed). Unplug, plug again and repeat step 4.
   `offline` usually means a bad cable/hub or a stuck adb server: `adb kill-server; adb start-server`.

## 2. Build the Android app

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-apk.ps1
```

The script uses the SDK tools directly — no Gradle, no Android Studio project. It:

1. compiles the manifest and resources with `aapt2`;
2. compiles the Java sources with `javac` and converts them with `d8`;
3. aligns and signs the APK with the standard Android debug key;
4. writes `build\slabdeck.apk`.

If it fails, check `ANDROID_HOME` (defaults to `%LOCALAPPDATA%\Android\Sdk`), that `build-tools` and at least one
`platforms\android-*` exist, and that `javac` works. The script sets `JAVA_HOME` for its own process when needed.

## 3. Install on the tablet

### Option A — full setup (recommended for a dedicated tablet)

```powershell
powershell -ExecutionPolicy Bypass -File scripts\setup.ps1
```

It does three things:

| Step | What it changes | Reversible? |
|---|---|---|
| Debloat | backs up the package list to `backup\`, removes every package in `scripts\packages.txt`, disables Google Play Services | yes, with `restore.ps1` (except third-party malware, intentionally gone) |
| Home app | installs `build\slabdeck.apk`, enables its `.Home` alias and makes it the home activity | yes |
| Kiosk | makes the app device owner, hides status bar / recents / lock screen, keeps the screen on over USB, sets brightness and animations | yes, with `restore.ps1` or a factory reset |

> [!CAUTION]
> `scripts\packages.txt` is tailored to the reference tablet and includes preinstalled apps that behave like
> malware on that device. **Read the list before running `setup.ps1`.** If your tablet is a different model,
> remove lines you do not recognise or use Option B.

### Option B — app only (keep the current Android)

```powershell
adb install -r -t build\slabdeck.apk
```

SlabDeck is then just another app: it shows up in the app drawer, Back or Home leave it, and the phone or tablet
stays as it was (launcher, notifications, lock screen). Use this if the device is also for everyday use.
`-t` is required because the app is marked `testOnly` (so Option A's kiosk mode can be undone).

## 4. Run the PC server

```powershell
cargo run --release
```

or, after building:

```powershell
target\release\slabdeck.exe
```

Run it **from the repository folder**: `deck.json` and `deck.example.json` are read from the current directory.
If no `deck.json` exists, the example is used, so the deck works out of the box.

The server:

- listens on `127.0.0.1:8765` only;
- recreates the `adb reverse tcp:8765 tcp:8765` tunnel every 3 seconds;
- starts the Discord, League of Legends, CPU/RAM, Bluetooth-battery and Windows-session workers.

Plug the tablet in. The app reconnects by itself and shows the keys. If it stays on “Waiting for the PC…”,
see [troubleshooting](troubleshooting.md).

### Start it hidden at login

```powershell
cargo build --release
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1
```

It copies `slabdeck.exe` to `%LOCALAPPDATA%\Programs\slabdeck\` (so `cargo build` never fights a locked exe), creates a
hidden `SlabDeck.lnk` in the Startup folder and a **SlabDeck Editor** shortcut in the Start menu. Remove both with:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install-autostart.ps1 -Remove
```

## 5. Verify

1. The tablet shows the key grid, the time and CPU/RAM.
2. Press a harmless key (for example *Next* or *Volume up*) and check that the PC responds.
3. Send a notification:

   ```powershell
   curl.exe -s -X POST --data "It works" http://127.0.0.1:8765/notify
   ```

   The tablet should turn yellow. Touch it to dismiss.
4. Open `http://127.0.0.1:8765/state` in a PC browser. It must return JSON with `pages`, `notes`, `load`,
   `batteries`, `focus` and `lol`.
5. Optional: `target\release\slabdeck.exe edit` opens the editor.

## Kiosk mode

With `setup.ps1`, the app becomes **device owner** and pins itself:

- no status bar, no home, no recents, no lock screen;
- the tablet is only the deck;
- the Home button does nothing outside the app.

To leave kiosk mode without uninstalling everything:

```powershell
adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin
```

Then reopen the app (or reboot). To undo the whole setup:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\restore.ps1
```

`restore.ps1` removes the admin, uninstalls the app, re-enables Play Services and the system packages from
`packages.txt`, and restores the Android settings changed by `setup.ps1`.

## Updating

| What changed | What to run |
|---|---|
| Rust server (`src/`) | stop the running deck, `cargo build --release`, start it again |
| Tablet UI (`web/`) | same: the HTML is embedded in `slabdeck.exe` with `include_str!`, so rebuild the server |
| Android app (`android/`) | `scripts\build-apk.ps1`, then `adb install -r -t build\slabdeck.apk` (dedicated tablet: `setup.ps1` again, or at least `adb shell pm enable dev.slabdeck.tablet/.Home`) |
| Autostart copy | rerun `scripts\install-autostart.ps1` after rebuilding |

`deck.json` is read on every request, so edits (hand or editor) do not need a restart or a reinstall.

## Next steps

- [Configure buttons, folders and steps](configuration.md)
- [Set up Discord, LoL and G HUB](features.md)
- [Send notifications and install AI hooks](notifications.md)
- [Understand the architecture and HTTP API](architecture.md)
