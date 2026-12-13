# Starts slabdeck.exe at Windows sign-in, with no console window.
#   install-autostart.ps1          -> copies slabdeck.exe, starts it with Windows and adds "SlabDeck Editor" to the Start menu
#   install-autostart.ps1 -Remove  -> deletes both shortcuts
# Build first: cargo build --release
param([switch]$Remove)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$lnk = Join-Path ([Environment]::GetFolderPath("Startup")) "SlabDeck.lnk"
$editLnk = Join-Path ([Environment]::GetFolderPath("Programs")) "SlabDeck Editor.lnk"

# Shortcuts from before the rename to SlabDeck: always removed.
$old = (Join-Path ([Environment]::GetFolderPath("Startup")) "Deck.lnk"), (Join-Path ([Environment]::GetFolderPath("Programs")) "Deck Editor.lnk")
foreach ($l in $old) { if (Test-Path $l) { Remove-Item $l; Write-Host "Old shortcut deleted: $l" } }

if ($Remove) {
    foreach ($l in $lnk, $editLnk) {
        if (Test-Path $l) { Remove-Item $l; Write-Host "Shortcut deleted: $l" }
    }
    return
}

$built = "$root\target\release\slabdeck.exe"
if (-not (Test-Path $built)) { throw "Missing $built. Run first: cargo build --release" }

# Stable copy, so rebuilding (which locks target\) never breaks autostart. Same path as install-ai-alerts.ps1.
$dir = "$env:LOCALAPPDATA\Programs\slabdeck"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item $built "$dir\slabdeck.exe" -Force

# slabdeck.exe is a console app: a shortcut's WindowStyle 7 (minimized) still leaves it on the taskbar,
# so launch it through powershell -WindowStyle Hidden instead. Start-Process -WindowStyle Hidden hides deck's own console.
# WorkingDirectory = repo root, because deck.json is read from the current directory.
$ps = "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
$s.TargetPath = $ps
$s.Arguments = "-NoProfile -WindowStyle Hidden -Command `"Start-Process -FilePath '$dir\slabdeck.exe' -WorkingDirectory '$root' -WindowStyle Hidden`""
$s.WorkingDirectory = $root
$s.WindowStyle = 7
$s.Description = "SlabDeck"
$s.Save()
Write-Host "Done: $lnk -> $dir\slabdeck.exe (working folder: $root)"

# Editor (Stream Deck style) in its own window: "slabdeck edit" opens it against the running deck.
$e = (New-Object -ComObject WScript.Shell).CreateShortcut($editLnk)
$e.TargetPath = "$dir\slabdeck.exe"
$e.Arguments = "edit"
$e.WorkingDirectory = $root
$e.WindowStyle = 7
$e.Description = "Edit the tablet keys"
$e.Save()
Write-Host "Start menu: $editLnk (open it to configure the deck)"
