# Package only the binaries and documents listed below.
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$release = 'MemoryWatch-Lite-v0.10.0-windows-x64.zip'
$files = @(
    'webview2', 'dist\Tray.exe', 'dist\MemoryWatchLite.exe', 'dist\Adaptive.exe', 'dist\Reclaim.exe',
    'dist\StopWatch.exe', 'dist\SelfTest.exe', 'View.ps1', 'live-load.ps1',
    'LICENSE', 'README.md', 'README.tr.md', 'BENCHMARK.md',
    'CHANGELOG.md', 'extra-apps.example.txt'
)
$path = Join-Path $PSScriptRoot "dist\$release"
Compress-Archive -LiteralPath $files -DestinationPath $path -Force
$hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
"$hash  $release" | Set-Content -LiteralPath dist\SHA256SUMS.txt -Encoding ascii
Get-Content -LiteralPath dist\SHA256SUMS.txt
