$ErrorActionPreference='Stop'
$qa=Join-Path (Split-Path $PSScriptRoot) 'dist\qa'
$env:MWL_DELAYED_PROBE='1'
try {
    $idle=Start-Process "$qa\IdleProbe.exe" -WindowStyle Hidden -PassThru
    $env:MWL_IDLE_FIXTURE=[string]$idle.Id
    Start-Sleep -Seconds 1
    $check=Start-Process "$qa\BackgroundProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($check.ExitCode -notin 150,151,152,153,157){throw "Delayed memory probe failed $($check.ExitCode)"}
    $label=@('retained','rebound','flat','adverse','','','','unmatched')[$check.ExitCode-150]
    "PASS delayed fixture after $($check.ExitTime-$check.StartTime), result $label, priority restored"
    if(!$idle.WaitForExit(15000) -or $idle.ExitCode){throw 'Idle probe failed'}
} finally {
    $env:MWL_DELAYED_PROBE=$null
    $env:MWL_IDLE_FIXTURE=$null
}
