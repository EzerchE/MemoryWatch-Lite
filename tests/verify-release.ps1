# Read-only check against public GitHub assets, suitable for Windows PowerShell 5.1.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
. "$root\src\update.ps1"
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
$base='https://github.com/EzerchE/MemoryWatch-Lite/releases/'
$pin=(Get-Content "$root\release.pub" -Raw).Trim()
$v=(Get-Content "$root\VERSION" -Raw).Trim()
$manifest=Confirm-Manifest (Read-ReleaseBytes ($base+'latest/download/update-v1.txt') 2048) $pin
if($manifest.Version.ToString() -cne $v){throw 'Unexpected live version'}
$payload=Get-Image (Read-ReleaseBytes ($base+'download/v'+$v+'/MemoryWatch-Lite-v'+$v+'-windows-x64.zip') 4194304) $manifest
if((Get-Digest $payload) -cne (Get-FileHash "$root\dist\Tray.exe").Hash){throw 'Unexpected binary'}
"PASS live signature, version, archive, EXE and local build match v$v"
