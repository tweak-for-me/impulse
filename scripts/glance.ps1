<# Measure the shell producer on an interactive desktop. No game or account. #>
param([string[]]$Modes = @('atlas', 'hud', 'hud', 'atlas'))
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$build = cargo test --release -q -p shell --lib --no-run --message-format=json-render-diagnostics |
    ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.executable -and $_.target.name -eq 'shell' }
if ($LASTEXITCODE -ne 0 -or !$build.executable) { throw 'shell test build failed' }
foreach ($mode in $Modes) {
    $start = [Diagnostics.ProcessStartInfo]::new($build.executable, 'glance_frames --ignored --nocapture')
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $start.EnvironmentVariables['GLANCE_BENCH'] = $mode
    $p = [Diagnostics.Process]::Start($start)
    try {
        while ($null -ne ($line = $p.StandardOutput.ReadLine())) {
            switch -Regex ($line) {
                '^MEM ' {
                    $sample = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$($p.Id)"
                    $gpu = (Get-Counter "\GPU Process Memory(pid_$($p.Id)_*)\Dedicated Usage" -ErrorAction SilentlyContinue).CounterSamples
                    $dedicated = ($gpu | Measure-Object CookedValue -Sum).Sum
                    '{0}: private {1:N1} MiB, dedicated {2:N1} MiB' -f $mode, ($sample.WorkingSetPrivate / 1MB), ($dedicated / 1MB)
                }
                '^idle ' { $line }
                '^START ' { $p.Refresh(); $cpu = $p.TotalProcessorTime }
                '^END ' {
                    $p.Refresh()
                    '{0}, CPU {1:N2} ms' -f $line, ($p.TotalProcessorTime - $cpu).TotalMilliseconds
                }
            }
        }
        $p.WaitForExit()
        if ($p.ExitCode -ne 0) { throw "$mode failed ($($p.ExitCode))" }
    } finally { $p.Dispose() }
}
