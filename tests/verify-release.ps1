# Run the release executable itself. No process replacement or tray registration.
$ErrorActionPreference='Stop'
$exe=Join-Path (Split-Path $PSScriptRoot) 'dist\MemoryWatchLite.exe'
$p=Start-Process $exe -ArgumentList '--verify-release' -WindowStyle Hidden -Wait -PassThru
if($p.ExitCode){throw "Native live verification failed $($p.ExitCode)"}
"PASS native signature, version and EXE match $((Get-Item $exe).VersionInfo.ProductVersion)"
