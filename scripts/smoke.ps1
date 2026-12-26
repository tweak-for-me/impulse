<#
Screenshots of the main states into target\smoke\<label>\, to compare before and after a change. Uses the real data folder;
"hide from capture" would make every shot black, so it is off for the run and settings.json is put back after
(or by the next run, if this one was killed).

  scripts\smoke.ps1 before
  scripts\smoke.ps1 before-fr -Language fr
  scripts\smoke.ps1 mem -Exe target\release\Impulse.exe -Steps 'wait:6000;mem:'
#>
param(
    [Parameter(Mandatory)][string]$Label,
    [string]$Steps,
    [string]$Language,
    [string]$Exe
)
$out = Join-Path $PSScriptRoot "..\target\smoke\$Label"
New-Item -ItemType Directory -Force $out | Out-Null
$out = (Resolve-Path $out).Path
# Client pixels of the 1280x800 window; the account name's width moves the cog and the phone. Only views change:
# nothing is set, started or saved by a click.
if (-not $Steps) {
    $Steps = @(
        'wait:1500', "shot:$out\01-library.png",
        'wheel:760,700,-5', 'wait:500', "shot:$out\02-cheats.png", 'wheel:760,500,5',
        'click:1117,25', 'wait:900', "shot:$out\03-settings.png",
        'click:213,218', 'wait:350', "shot:$out\03b-settings-sources.png",
        'key:40', "shot:$out\04-settings-overlay.png",
        'key:40', "shot:$out\05-settings-hotkeys.png",
        'key:40', "shot:$out\06-settings-sounds.png",
        'key:40', "shot:$out\07-settings-app.png",
        'key:40', 'wait:1500', "shot:$out\08-settings-resources.png",
        'key:40', 'wait:500', "shot:$out\09-settings-sync.png",
        'key:40', "shot:$out\10-settings-plugins.png",
        'key:40', "shot:$out\11-settings-about.png", 'key:27',
        'click:1021,25', 'wait:700', "shot:$out\12-remote.png", 'key:27',
        'click:1069,25', 'wait:500', "shot:$out\13-help.png", 'key:27',
        'click:1235,319', 'wait:3000', "shot:$out\14-map.png", 'key:27', 'wait:700',
        'click:993,785', 'wait:900', "shot:$out\15-log.png", 'click:993,785',
        'click:120,122', 'text:far', "shot:$out\16-filter.png", 'key:8', 'key:8', 'key:8',
        'click:1236,87', 'wait:300', "shot:$out\17-menu.png", 'move:1100,250', 'wait:500', "shot:$out\18-version.png", 'key:27', 'key:27',
        'click:1236,87', 'click:1096,190', 'wait:900', "shot:$out\19-trainers.png", 'key:27',
        'click:1236,87', 'click:1137,220', 'wait:700', "shot:$out\20-import.png", 'key:27', 'wait:500', "shot:$out\21-end.png"
    ) -join ';'
}
$settings = Join-Path $env:LOCALAPPDATA 'Impulse\settings.json'
$window = Join-Path $env:LOCALAPPDATA 'Impulse\window.json'
function Restore-Kept { foreach ($file in $settings, $window) { if (Test-Path "$file.smoke") { Move-Item -Force "$file.smoke" $file } } }
# A run killed before its finally left the user's copies here.
Restore-Kept
try {
    if (Test-Path $settings) {
        Copy-Item $settings "$settings.smoke"
        $text = [IO.File]::ReadAllText($settings) -replace '"hide_from_capture"\s*:\s*true', '"hide_from_capture": false'
        if ($Language) { $text = $text -replace '"language"\s*:\s*(null|"[^"]*")', "`"language`": `"$Language`"" }
        [IO.File]::WriteAllText($settings, $text)
    }
    # The clicks are for 1280x800: another saved size moves them onto other controls.
    if (Test-Path $window) {
        Copy-Item $window "$window.smoke"
        $text = [IO.File]::ReadAllText($window) -replace '"maximized"\s*:\s*true', '"maximized": false'
        $text = $text -replace '("bounds"\s*:\s*\[\s*[^,]+,\s*[^,]+,)[^\]]*\]', '$1 1280.0, 800.0]'
        [IO.File]::WriteAllText($window, $text)
    }
    $run = @{ Steps = $Steps }
    if ($Exe) { $run.Exe = $Exe }
    & (Join-Path $PSScriptRoot 'ui.ps1') @run
} finally {
    Restore-Kept
}
