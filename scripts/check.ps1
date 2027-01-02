<#
The gate before work is called done: formatting, clippy with warnings denied, every test, and the panel's types, lint
and tests once it is installed (scripts\panel.ps1). Stops at the first failure.

  scripts\check.ps1
#>
Set-Location (Join-Path $PSScriptRoot '..')
# A missing cargo leaves $LASTEXITCODE at 0, so it would pass.
Get-Command cargo -ErrorAction Stop | Out-Null
# Translations follow English: what they lack shows as English to translate, a changed English text marks them.
if (-not $env:CI) {
    '> sync locales/ to en.ftl, docs/wiki/<language>/ to docs/wiki/'
    $env:IMPULSE_BLESS = '1'
    # The wiki first: its texts are built into the count `checks` writes to README.md.
    & cargo test --quiet -p wiki follow_english
    if ($LASTEXITCODE -eq 0) { & cargo test --quiet -p checks follow_english }
    $synced = $LASTEXITCODE
    Remove-Item Env:IMPULSE_BLESS
    if ($synced -ne 0) { exit $synced }
}
$steps = @(
    @('fmt', '--all', '--', '--check'),
    @('clippy', '--all-targets', '--', '-D', 'warnings'),
    @('clippy', '-p', 'impulse', '--no-default-features', '--', '-D', 'warnings'),
    @('test', '--quiet')
)
foreach ($step in $steps) {
    "> cargo $($step -join ' ')"
    & cargo @step
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
if (Get-Command node -ErrorAction SilentlyContinue) {
    '> test the JavaScript bridge'
    node --test --test-reporter=dot crates/plugins/quickjs/test.mjs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
if (Test-Path 'web\panel\node_modules') {
    '> pnpm verify (web\panel)'
    pnpm --dir web/panel verify
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} else {
    'panel not installed: its checks skipped (scripts\panel.ps1)'
}
'all checks passed'
