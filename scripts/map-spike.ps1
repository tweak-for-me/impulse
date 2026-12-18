<#
  scripts\map-spike.ps1            # static probe in target\map-probe\map
  scripts\map-spike.ps1 -Embed     # also build the panel with a Map button before cargo build
#>
param([switch]$Embed)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$manifest = 'web/map/Cargo.toml'
$target = 'wasm32-unknown-unknown'
$out = 'target/map-probe/map'
$bindgen = 'target/map-tools/bin/wasm-bindgen.exe'
$deps = cargo tree --locked --manifest-path $manifest --target $target -p map-web --depth 1 --prefix none
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$version = ($deps -match '^wasm-bindgen v' -replace '^wasm-bindgen v', '').Trim()
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Missing wasm-bindgen version' }
if (!(Test-Path $bindgen) -or (& $bindgen --version) -ne "wasm-bindgen $version") {
    cargo install wasm-bindgen-cli --locked --version $version --root target/map-tools --quiet
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
cargo build --locked --release --quiet --manifest-path $manifest --target-dir web/map/target --target $target -p map-web
if ($LASTEXITCODE) { exit $LASTEXITCODE }
if ($Embed) {
    $staging = "target/map-panel-$([guid]::NewGuid())"
    pnpm --dir web/panel build --mode map-probe --outDir "../../$staging"
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $out = "$staging/map"
}
& $bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-name map --out-dir $out "web/map/target/$target/release/map_web.wasm"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cargo run --locked --release --quiet --manifest-path $manifest -p map-terrain -- "$out/tiles"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Copy-Item web/map/index.html $out
$wasm = [IO.File]::ReadAllBytes((Resolve-Path "$out/map_bg.wasm").Path)
$compressed = [IO.MemoryStream]::new()
$gzip = [IO.Compression.GZipStream]::new($compressed, [IO.Compression.CompressionMode]::Compress, $true)
try { $gzip.Write($wasm, 0, $wasm.Length) } finally { $gzip.Dispose() }
"${out}: $($wasm.Length) bytes, $($compressed.Length) gzip"
$compressed.Dispose()

if ($Embed) {
    $dist = 'web/panel/dist'
    if (Test-Path $dist) { Move-Item $dist "$staging-old" }
    try { Move-Item $staging $dist } catch {
        if (Test-Path "$staging-old") { Move-Item "$staging-old" $dist }
        throw
    }
    if (Test-Path "$staging-old") { Remove-Item "$staging-old" -Recurse -Force }
}
