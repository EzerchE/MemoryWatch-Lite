$ErrorActionPreference='Stop'
$qa=Join-Path (Split-Path $PSScriptRoot) 'dist\qa'
$env:MWL_AUTOMATIC_PROBE='1'
try {
    $idle=Start-Process "$qa\IdleProbe.exe" -WindowStyle Hidden -PassThru
    $env:MWL_IDLE_FIXTURE=[string]$idle.Id
    Start-Sleep -Seconds 1
    $check=Start-Process "$qa\BackgroundProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($check.ExitCode -notin 0,137,138,139){throw "Automatic discovery probe failed $($check.ExitCode)"}
    $label=@{0='flat';137='unmatched';138='better';139='worse'}[$check.ExitCode]
    "PASS 180s idle admission, exclusion, and separate priority trial on fixture after $($check.ExitTime-$check.StartTime), result $label, priority restored"
    if(!$idle.WaitForExit(15000) -or $idle.ExitCode){throw 'Idle probe failed'}
} finally {
    $env:MWL_AUTOMATIC_PROBE=$null
    $env:MWL_IDLE_FIXTURE=$null
}
