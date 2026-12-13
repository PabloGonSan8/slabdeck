# One-time tablet setup (tablet plugged in, USB debugging on):
#   1. backs up the package list and removes everything in packages.txt for user 0
#   2. installs the SlabDeck app and makes it the home screen
#   3. applies dashboard settings (no lock screen, screen always on while on USB, no animations)
# Undo with restore.ps1 (or a factory reset). Build the app first: scripts\build-apk.ps1
$adb = (Get-Command adb -ErrorAction SilentlyContinue).Source
if (-not $adb) { $adb = "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" }
$root = Split-Path $PSScriptRoot
$apk = "$root\build\slabdeck.apk"
if (-not (Test-Path $apk)) { throw "Missing $apk. Run scripts\build-apk.ps1 first" }

& $adb wait-for-device

# --- 1. debloat ---
New-Item -ItemType Directory -Force "$root\backup" | Out-Null
& $adb shell pm list packages -f | Out-File -Encoding utf8 "$root\backup\packages-$(Get-Date -Format yyyyMMdd-HHmmss).txt"
Get-Content "$PSScriptRoot\packages.txt" | Where-Object { $_ -and $_ -notmatch '^\s*#' } | ForEach-Object {
    $p = $_.Trim()
    "{0,-50} {1}" -f $p, (& $adb shell pm uninstall -k --user 0 $p)
}
# Play Services can't be uninstalled while it is device admin (Find My Device), but it can be disabled.
& $adb shell pm disable-user --user 0 com.google.android.gms

# --- 2. the app is the home screen ---
# The app was dev.deck.tablet before the rename to SlabDeck: only one device owner fits, so drop the old one.
& $adb shell dpm remove-active-admin dev.deck.tablet/.DeckAdmin 2>$null
& $adb uninstall dev.deck.tablet 2>$null
& $adb install -r -t $apk                                                       # -t: the app is testOnly (see restore.ps1)
# The HOME alias ships disabled so a plain `adb install` stays a normal app; only this script turns it on.
& $adb shell pm enable dev.slabdeck.tablet/.Home
& $adb shell cmd package set-home-activity dev.slabdeck.tablet/.Home
# Kiosk: as device owner the app pins itself (no status bar, home, recents or lock screen).
# Fails if the tablet still has accounts it can see; then it stays a normal home screen.
& $adb shell dpm set-device-owner dev.slabdeck.tablet/.DeckAdmin

# --- 3. dashboard settings ---
& $adb shell locksettings set-disabled true                                     # only works without a PIN
& $adb shell svc power stayon usb                                               # screen on while plugged in
& $adb shell settings put secure immersive_mode_confirmations confirmed          # no "full screen mode" tip
& $adb shell settings put global heads_up_notifications_enabled 0               # no popups over the deck
& $adb shell settings put global window_animation_scale 0
& $adb shell settings put global transition_animation_scale 0
# 1, not 0: the UI uses CSS motion, and 0 can make the WebView report prefers-reduced-motion.
& $adb shell settings put global animator_duration_scale 1
& $adb shell settings put system screen_off_timeout 2147483647
& $adb shell settings put system screen_brightness_mode 0
& $adb shell settings put system screen_brightness 120

& $adb shell input keyevent KEYCODE_HOME
Write-Host "Done. Start slabdeck.exe on the PC and the tablet will show the deck."
