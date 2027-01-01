$ErrorActionPreference='Stop'
$qa=Join-Path (Split-Path $PSScriptRoot) 'dist\qa'
$env:MWL_AUTOMATIC_PROBE='1'
$socket=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
try {
    $socket.Start()
    $env:MWL_SOCKET_FIXTURE=[string]$PID
    $port=$socket.LocalEndpoint.Port
    $cmd='$c=[Net.Sockets.TcpClient]::new(''127.0.0.1'','+$port+'); try { $c.ReceiveTimeout=45000; $null=$c.GetStream().ReadByte() } finally { $c.Dispose() }'
    $peer=Start-Process powershell.exe -ArgumentList "-NoProfile -NonInteractive -Command ""$cmd""" -WindowStyle Hidden -PassThru
    for($i=0;$i -lt 100 -and !$socket.Pending();$i++){Start-Sleep -Milliseconds 100}
    if(!$socket.Pending()){throw 'Loopback client timeout'}
    $accepted=$socket.AcceptTcpClient()
    $env:MWL_PEER_FIXTURE=[string]$peer.Id
    $idle=Start-Process "$qa\IdleProbe.exe" -WindowStyle Hidden -PassThru
    $env:MWL_IDLE_FIXTURE=[string]$idle.Id
    Start-Sleep -Seconds 1
    $check=Start-Process "$qa\BackgroundProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($check.ExitCode -notin 0,137,138,139){throw "Automatic discovery probe failed $($check.ExitCode)"}
    $label=@{0='flat';137='unmatched';138='better';139='worse'}[$check.ExitCode]
    "PASS real parent lookup, low-cost suppression, two-process loopback match and veto, 180s admission, CPU policy, exclusion, real EcoQoS and memory trials on fixture after $($check.ExitTime-$check.StartTime), result $label, priority restored"
    if(!$idle.WaitForExit(15000) -or $idle.ExitCode){throw 'Idle probe failed'}
} finally {
    if($accepted){$accepted.Dispose()}
    $env:MWL_PEER_FIXTURE=$null
    $socket.Stop()
    $env:MWL_SOCKET_FIXTURE=$null
    $env:MWL_AUTOMATIC_PROBE=$null
    $env:MWL_IDLE_FIXTURE=$null
}
