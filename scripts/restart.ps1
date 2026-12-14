# Restarts the deck server so it survives closing the terminal.
#   restart.ps1   -> stops slabdeck.exe, installs the latest release build (if any), starts it hidden
# A process started from a terminal belongs to that terminal and dies with it. Here explorer.exe opens the
# autostart shortcut, so the server's parent is explorer, exactly as after a Windows sign-in.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$lnk = Join-Path ([Environment]::GetFolderPath("Startup")) "SlabDeck.lnk"
$exe = "$env:LOCALAPPDATA\Programs\slabdeck\slabdeck.exe"
$built = "$root\target\release\slabdeck.exe"

Get-Process slabdeck -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500 # let Windows release the exe and port 8765

if (-not (Test-Path $lnk)) { & "$PSScriptRoot\install-autostart.ps1" } # first run: creates shortcut + copy
elseif ((Test-Path $built) -and (-not (Test-Path $exe) -or (Get-Item $built).LastWriteTime -gt (Get-Item $exe).LastWriteTime)) {
    Copy-Item $built $exe -Force
}

& explorer.exe $lnk
foreach ($i in 1..20) {
    Start-Sleep -Milliseconds 500
    try { Invoke-RestMethod http://127.0.0.1:8765/state -TimeoutSec 2 | Out-Null; Write-Host "SlabDeck running (detached from this terminal)"; return } catch {}
}
throw "SlabDeck did not answer on http://127.0.0.1:8765/state"
