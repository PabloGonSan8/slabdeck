# Undoes setup.ps1: reinstalls the system packages from packages.txt, removes the SlabDeck app, restores settings.
# Third-party apps (malware section) are gone for good; that's intended.
$adb = (Get-Command adb -ErrorAction SilentlyContinue).Source
if (-not $adb) { $adb = "$env:LOCALAPPDATA\Android\Sdk\platform-tools\adb.exe" }

& $adb shell dpm remove-active-admin dev.slabdeck.tablet/.DeckAdmin   # leaves kiosk mode (works because the app is testOnly)
& $adb uninstall dev.slabdeck.tablet
& $adb shell pm enable com.google.android.gms
& $adb shell locksettings set-disabled false
& $adb shell svc power stayon false
& $adb shell am clear-debug-app                          # set by early versions of setup
& $adb shell settings delete global policy_control       # set by early versions of setup
& $adb shell settings put global heads_up_notifications_enabled 1
& $adb shell settings put global window_animation_scale 1
& $adb shell settings put global transition_animation_scale 1
& $adb shell settings put global animator_duration_scale 1
& $adb shell settings put system screen_off_timeout 60000

Get-Content "$PSScriptRoot\packages.txt" | Where-Object { $_ -and $_ -notmatch '^\s*#' } | ForEach-Object {
    $p = $_.Trim()
    "{0,-50} {1}" -f $p, (& $adb shell cmd package install-existing $p)
}
