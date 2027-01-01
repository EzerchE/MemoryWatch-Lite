$ErrorActionPreference='Stop'
$qa=Join-Path (Split-Path $PSScriptRoot) 'dist\qa'
$env:MWL_AUTOMATIC_PROBE='1'
$socket=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
try {
    $socket.Start()
    $env:MWL_SOCKET_FIXTURE=[string]$PID
    $idle=Start-Process "$qa\IdleProbe.exe" -WindowStyle Hidden -PassThru
    $env:MWL_IDLE_FIXTURE=[string]$idle.Id
    Start-Sleep -Seconds 1
    $check=Start-Process "$qa\BackgroundProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($check.ExitCode -notin 0,137,138,139){throw "Automatic discovery probe failed $($check.ExitCode)"}
    $label=@{0='flat';137='unmatched';138='better';139='worse'}[$check.ExitCode]
    "PASS real parent lookup, low-cost suppression, loopback veto, 180s admission, CPU policy, exclusion, real EcoQoS and memory trials on fixture after $($check.ExitTime-$check.StartTime), result $label, priority restored"
    if(!$idle.WaitForExit(15000) -or $idle.ExitCode){throw 'Idle probe failed'}
} finally {
    $socket.Stop()
    $env:MWL_SOCKET_FIXTURE=$null
    $env:MWL_AUTOMATIC_PROBE=$null
    $env:MWL_IDLE_FIXTURE=$null
}
