# Build the real onboarding view with an isolated database and entry point.
param([string]$Natsu = (Join-Path $PSScriptRoot '..\..\natsu'))
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$fixture = Join-Path $root 'target\host-probe'
$src = Join-Path $fixture 'crates\natsu-gpui'
$rev = 'c96ba351498a8c0320fbda7601de02cf9b9611af'
if (Test-Path $fixture) { throw "Use a clean target directory. Existing fixture: $fixture" }
New-Item -ItemType Directory -Path $fixture | Out-Null
$archive = Join-Path $fixture 'host-probe.tar'
git -C $Natsu archive -o $archive $rev
tar.exe -xf $archive -C $fixture
$manifest = Join-Path $src 'Cargo.toml'
$deps = Get-Content -Raw $manifest
$deps = $deps.Replace('[dependencies]', "[dependencies]" + [Environment]::NewLine + 'natsu-ui = { path = "../../../..", features = ["glass"] }')
$deps = $deps.Replace('package = "gpui-pre", version = "=0.3.9", default-features = false }','package = "gpui-pre", version = "=0.3.9", default-features = false, features = ["test-support"] }')
$deps = $deps.Replace('"runtime_shaders", "x11", "wayland"','"runtime_shaders", "x11", "wayland", "test-support"')
Set-Content -Encoding utf8 $manifest $deps
$page = Join-Path $src 'src\onboarding.rs'
$text = (Get-Content -Raw $page).Replace('{primary_button, secondary_button}', 'secondary_button')
$pattern = '(?s)primary_button\("first-launch-continue", label, waiting\).*?\.child\(label\)'
if ($text -notmatch $pattern) { throw 'Continue action not found' }
Set-Content -Encoding utf8 $page ($text -replace $pattern,'natsu_ui::Button::new("first-launch-continue", label).primary().loading(waiting)')
$main = Join-Path $src 'src\main.rs'
Set-Content -Encoding utf8 $main ((Get-Content -Raw $main).Replace('fn main() {','#[allow(dead_code)] fn unused_application_main() {'))
Add-Content -Encoding utf8 $main (Get-Content -Raw (Join-Path $PSScriptRoot 'host-probe.rs'))
cargo build --manifest-path $manifest --offline -p natsu-gpui --config profile.dev.debug=0 --config profile.dev.incremental=false -j 6 -q
cargo tree --manifest-path $manifest --offline --locked -i gpui-pre --depth 1
Write-Output "Build only. From the library root run $src\target\debug\natsu-gpui.exe for proof/host.png."

