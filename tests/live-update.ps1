# Explicit post-release smoke test. Requires no other monitor in the session.
# Starts one signed release copy briefly, without installing or changing startup.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
. "$root\src\update.ps1"
if(Get-Process Tray,MemoryWatchLite -ErrorAction SilentlyContinue){throw 'Use an idle test session'}
$pin=(Get-Content "$root\release.pub" -Raw).Trim()
$version=(Get-Content "$root\VERSION" -Raw).Trim()
$work=Join-Path "$root\dist\qa" ('online-'+[guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $work)
$path=Join-Path $work 'MemoryWatchLite.exe'
try{
    Copy-Item -LiteralPath "$root\dist\qa\Tray.exe" -Destination $path
    $initial=Start-Process -FilePath $path -PassThru -WindowStyle Hidden
    Start-Sleep -Milliseconds 1000
    if($initial.HasExited){throw 'Fixture failed'}
    if(!(Invoke-Release $initial.Id $pin $version)){throw 'Version check failed'}
    'PASS current GitHub version, no restart'
    # Simulate only the older version number. The transport and signed bytes are live.
    Invoke-Release $initial.Id $pin '0.0.1'
    $child=@(Get-Process MemoryWatchLite -ErrorAction SilentlyContinue|Where-Object Path -eq $path)
    if(!$initial.HasExited -or $child.Count -ne 1 -or $child[0].Id -eq $initial.Id){throw 'No replacement'}
    if((Get-Digest ([IO.File]::ReadAllBytes($path))) -cne (Get-Digest ([IO.File]::ReadAllBytes("$root\dist\Tray.exe")))){throw 'Unexpected image'}
    'PASS live signed download, clean replacement and readiness'
    & "$root\live-load.ps1" -MonitorId $child[0].Id -Seconds 15 -Interval 5
}finally{
    foreach($p in Get-Process MemoryWatchLite -ErrorAction SilentlyContinue){
        if($p.Path -eq $path){
            $signal=Open-Ready $p.Id
            [void]$signal.Set()
            $signal.Dispose()
            if(!$p.WaitForExit(6000)){throw 'Fixture did not exit'}
        }
    }
    if(Test-Path -LiteralPath $path){Remove-Item -LiteralPath $path}
    if(!(Get-ChildItem -LiteralPath $work)){Remove-Item -LiteralPath $work}
}
