# Package the gallery and the licenses. No network or user data is needed at runtime.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (-not [Environment]::Is64BitOperatingSystem -or [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
        throw 'Build this artifact on Windows x64.'
    }
    cargo build --locked --release --example gallery --features liquid
    if ($LASTEXITCODE -ne 0) { throw 'Gallery build failed' }
    $dir = Join-Path (Get-Location) 'dist'
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $dir 'licenses')
    $exe = Join-Path $dir 'Natsu UI Gallery.exe'
    $zip = Join-Path $dir 'Natsu-UI-Windows-x64.zip'
    Copy-Item -LiteralPath 'target\release\examples\gallery.exe' -Destination $exe
    Copy-Item -LiteralPath 'NOTICE','LICENSE' -Destination $dir
    Copy-Item -LiteralPath 'licenses\GPUI-APACHE.txt','licenses\Hugeicons-MIT.txt' -Destination (Join-Path $dir 'licenses')
    Copy-Item -LiteralPath 'docs\gallery.txt' -Destination (Join-Path $dir 'README.txt')
    $files = 'Natsu UI Gallery.exe','NOTICE','LICENSE','README.txt','licenses' | ForEach-Object { Join-Path $dir $_ }
    Compress-Archive -LiteralPath $files -DestinationPath $zip -Force
    # sha256sum -c expects plain line feeds.
    $sums = Get-FileHash -Algorithm SHA256 -LiteralPath $exe,$zip | ForEach-Object {
        "{0}  {1}`n" -f $_.Hash.ToLowerInvariant(),(Split-Path -Leaf $_.Path)
    }
    Set-Content -Encoding ascii -NoNewline -LiteralPath (Join-Path $dir 'SHA256SUMS') -Value ($sums -join '')
    Get-Content -LiteralPath (Join-Path $dir 'SHA256SUMS')
} finally {
    Pop-Location
}

