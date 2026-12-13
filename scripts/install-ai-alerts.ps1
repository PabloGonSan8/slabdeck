# Makes AI coding tools announce on the tablet when they finish. Safe to run again (idempotent).
#   Claude Code -> Stop hook in ~/.claude/settings.json
#   Codex       -> notify in ~/.codex/config.toml
#   OpenCode    -> plugin in ~/.config/opencode/plugins/
# Each tool calls "slabdeck.exe notify <Name>". Turn the alerts on/off from the tablet ("Avisos de IA" key).
# Build first: cargo build --release
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$built = "$root\target\release\slabdeck.exe"
if (-not (Test-Path $built)) { throw "Missing $built. Run first: cargo build --release" }

# Stable copy, so rebuilding (which locks target\) never breaks the hooks.
$dir = "$env:LOCALAPPDATA\Programs\slabdeck"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item $built "$dir\slabdeck.exe" -Force
$exe = "$dir\slabdeck.exe" -replace '\\', '/'
Write-Host "slabdeck.exe -> $exe"

# Before the rename to SlabDeck the exe was Programs\deck\deck.exe: point old hooks at the new one.
$oldExe = "$env:LOCALAPPDATA\Programs\deck\deck.exe" -replace '\\', '/'
foreach ($f in "$env:USERPROFILE\.claude\settings.json", "$env:USERPROFILE\.codex\config.toml") {
    if ((Test-Path $f) -and ($t = Get-Content $f -Raw -Encoding utf8).Contains($oldExe)) {
        [IO.File]::WriteAllText($f, $t.Replace($oldExe, $exe), [Text.UTF8Encoding]::new($false))
        Write-Host "Old deck.exe path updated in $f"
    }
}
Remove-Item "$env:USERPROFILE\.config\opencode\plugins\deck-notify.js" -ErrorAction SilentlyContinue

# --- Claude Code ---
$claude = "$env:USERPROFILE\.claude\settings.json"
if (Test-Path (Split-Path $claude)) {
    $cmd = "`"$exe`" notify Claude"
    $raw = if (Test-Path $claude) { Get-Content $claude -Raw -Encoding utf8 } else { "{}" }
    if ($raw -match 'deck\.exe\\?" notify') {
        Write-Host "Claude Code: already configured"
    } else {
        if (Test-Path $claude) { Copy-Item $claude "$claude.bak-slabdeck" -Force }
        $j = $raw | ConvertFrom-Json
        if (-not $j.hooks) { $j | Add-Member hooks ([pscustomobject]@{}) }
        $entry = [pscustomobject]@{ hooks = @([pscustomobject]@{ type = "command"; command = $cmd }) }
        $stop = @($j.hooks.Stop) + $entry | Where-Object { $_ }
        $j.hooks | Add-Member Stop $stop -Force
        [IO.File]::WriteAllText($claude, ($j | ConvertTo-Json -Depth 32), [Text.UTF8Encoding]::new($false))
        Write-Host "Claude Code: Stop hook added (backup: settings.json.bak-slabdeck)"
    }
}

# --- Codex (top-level key, so it must come before any [table]) ---
$codexDir = "$env:USERPROFILE\.codex"
if (Test-Path $codexDir) {
    $toml = "$codexDir\config.toml"
    $raw = if (Test-Path $toml) { Get-Content $toml -Raw -Encoding utf8 } else { "" }
    if ($raw -match '(?m)^\s*notify\s*=') {
        Write-Host "Codex: config.toml already has 'notify'; left untouched. Set it by hand: notify = ['$exe', 'notify', 'Codex']"
    } else {
        $line = "notify = ['$exe', 'notify', 'Codex']  # slabdeck`r`n"
        [IO.File]::WriteAllText($toml, $line + $raw, [Text.UTF8Encoding]::new($false))
        Write-Host "Codex: notify added"
    }
}

# --- OpenCode (v2 setup() + v1 server() in one file) ---
$ocDir = "$env:USERPROFILE\.config\opencode"
if (Test-Path $ocDir) {
    New-Item -ItemType Directory -Force "$ocDir\plugins" | Out-Null
    @'
// slabdeck: tells the tablet deck when an OpenCode session goes idle (the agent finished).
const notify = () =>
  fetch("http://127.0.0.1:8765/notify?from=ai", { method: "POST", body: "OpenCode ha terminado" }).catch(() => {})

export default {
  id: "slabdeck-notify",
  setup(ctx) {
    const controller = new AbortController()
    ;(async () => {
      for await (const _ of ctx.event.subscribe({ types: ["session.idle"], signal: controller.signal })) notify()
    })().catch(() => {})
    return () => controller.abort()
  },
  async server() {
    return { event: async ({ event }) => { if (event.type === "session.idle") notify() } }
  },
}
'@ | Set-Content "$ocDir\plugins\slabdeck-notify.js" -Encoding ascii
    Write-Host "OpenCode: plugin installed"
}
