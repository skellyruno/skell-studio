# Real Skell Studio renderer capture: the same Canvas/App paint path as the DAW.
# Runs skell-studio.exe in its built-in --screenshot mode; never creates mockups.
param(
    [string]$Exe = "target/skell-preview/skell-studio.exe"
)
$ErrorActionPreference = "Stop"
if (-not (Test-Path $Exe)) { throw "Preview executable missing: $Exe" }
New-Item -ItemType Directory -Force -Path "captures" | Out-Null

$views = @(
    @{Name="playlist-1920x1080"; View="playlist"; Size="1920x1080"; Extra=@("--no-rack")},
    @{Name="playlist-with-rack-1920x1080"; View="playlist"; Size="1920x1080"; Extra=@("--rack-all")},
    @{Name="piano-1920x1080"; View="piano"; Size="1920x1080"; Extra=@("--no-rack")},
    @{Name="mixer-1920x1080"; View="mixer"; Size="1920x1080"; Extra=@("--no-rack","--insert","1")},
    @{Name="plugin-palette-1920x1080"; View="playlist"; Size="1920x1080"; Extra=@("--no-rack","--plugin-menu","all")},
    @{Name="playlist-1280x720"; View="playlist"; Size="1280x720"; Extra=@("--no-rack")},
    @{Name="mixer-2560x1440-150pct"; View="mixer"; Size="2560x1440"; Extra=@("--no-rack","--scale","1.5")}
)

# Capture every main dropdown and settings tab, plus common compact/high-DPI menus.
$menuNames = @("file","edit","add","patterns","view","options","tools","help")
for ($i = 0; $i -lt $menuNames.Count; $i++) {
    $views += @{Name="menu-$($menuNames[$i])-1920x1080"; View="playlist"; Size="1920x1080"; Extra=@("--no-rack","--menu","$i")}
}
$tabs = @("midi","audio","recording","general","file","plugins","theme","project","info","debug","about","visibility","menus","controls")
for ($i = 0; $i -lt $tabs.Count; $i++) {
    $views += @{Name="settings-$($tabs[$i])-1920x1080"; View="playlist"; Size="1920x1080"; Extra=@("--no-rack","--settings","$i")}
}
$views += @{Name="plugin-palette-1280x720"; View="playlist"; Size="1280x720"; Extra=@("--no-rack","--plugin-menu","all")}
$views += @{Name="menu-options-2560x1440-150pct"; View="playlist"; Size="2560x1440"; Extra=@("--no-rack","--menu","5","--scale","1.5")}
$views += @{Name="browser-menu-1280x720"; View="playlist"; Size="1280x720"; Extra=@("--no-rack","--browser-menu")}

$manifest = @("SKELL STUDIO | NATIVE UI RENDERER CAPTURES",
    "Source: executable built from this GitHub Actions checkout",
    "Method: Skell Studio built-in --screenshot; renders the real App::paint UI without an OS window",
    "Not an interactive Windows session; real mouse interactions, plugin editors and audio remain unverified",
    "Build: optimized skell-preview (non-release; not a controlled DSP/CPU benchmark)",
    "Plugin palette capture settles the 180 ms open animation and is SHA-256 checked against playlist.", "")
foreach($v in $views) {
    $file = "captures/$($v.Name).png"
    $args = @("--screenshot", $file, "--design", "Skell", "--view", $v.View, "--size", $v.Size) + $v.Extra
    Write-Host "Rendering $file from actual Skell Studio source..."
    # Windows-subsystem GUI executables do not reliably set PowerShell's
    # LASTEXITCODE for an invocation. Wait for the actual process explicitly.
    # Quote each argument because CI/workspace paths can contain spaces.
    $quotedArgs = ($args | ForEach-Object { '"' + ($_ -replace '"', '\\"') + '"' }) -join ' '
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $proc = Start-Process -FilePath (Resolve-Path $Exe).Path -ArgumentList $quotedArgs -PassThru -NoNewWindow
    try {
        if (-not $proc.WaitForExit(60000)) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            throw "Native renderer timed out after 60 seconds: $file"
        }
        if ($proc.ExitCode -ne 0) {
            throw "Native renderer exited with code $($proc.ExitCode) for $file"
        }
    } finally {
        $proc.Dispose()
    }
    if (-not (Test-Path $file)) { throw "Renderer failed to write $file" }
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path $file))
    $sig = @(137,80,78,71,13,10,26,10)
    if ($bytes.Length -lt 16000) { throw "Tiny/possibly blank PNG ($($bytes.Length) bytes): $file" }
    for ($i = 0; $i -lt $sig.Length; $i++) {
        if ($bytes[$i] -ne $sig[$i]) { throw "Invalid PNG signature: $file" }
    }
    $w = ([uint32]$bytes[16] -shl 24) -bor ([uint32]$bytes[17] -shl 16) -bor ([uint32]$bytes[18] -shl 8) -bor [uint32]$bytes[19]
    $h = ([uint32]$bytes[20] -shl 24) -bor ([uint32]$bytes[21] -shl 16) -bor ([uint32]$bytes[22] -shl 8) -bor [uint32]$bytes[23]
    $dims = $v.Size -split "x"
    if ($w -ne [int]$dims[0] -or $h -ne [int]$dims[1]) {
        throw "Wrong PNG dimensions $w x $h; wanted $($v.Size): $file"
    }
    $clock.Stop()
    $manifest += "$file | $w x $h | $($bytes.Length) bytes | render process $($clock.ElapsedMilliseconds) ms"
    Write-Host "PASS: native PNG $w x $h, $($bytes.Length) bytes"
}
$playlistHash = (Get-FileHash "captures/playlist-1920x1080.png" -Algorithm SHA256).Hash
$paletteHash = (Get-FileHash "captures/plugin-palette-1920x1080.png" -Algorithm SHA256).Hash
if ($playlistHash -eq $paletteHash) {
    throw "Plugin palette capture is byte-identical to playlist; expected an open palette."
}
$manifest += "Plugin palette distinct from playlist | SHA-256 $paletteHash"
# A hidden or incorrectly routed settings page used to silently pass as the playlist.
$settingsHashes = @{}
foreach ($tab in $tabs) {
    $file = "captures/settings-$tab-1920x1080.png"
    $hash = (Get-FileHash $file -Algorithm SHA256).Hash
    if ($hash -eq $playlistHash) { throw "Settings $tab rendered the playlist instead of the settings panel" }
    if ($settingsHashes.ContainsKey($hash)) { throw "Settings $tab rendered the same pixels as $($settingsHashes[$hash])" }
    $settingsHashes[$hash] = $tab
}
$manifest += "All $($tabs.Count) settings pages distinct from the playlist and each other."
$manifest | Set-Content "captures/CAPTURE_MANIFEST.txt" -Encoding utf8
