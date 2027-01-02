# Measure the normal-priority control using only the private idle fixture.
$ErrorActionPreference='Stop'
$qa=Join-Path (Split-Path $PSScriptRoot) 'dist\qa'
$root=Join-Path $qa ([guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $root)
$report=Join-Path $root 'comparison.txt'
try {
 $env:MWL_KEEP_PROBE='1'
 $env:MWL_TEST_ROOT=$root
 $idle=Start-Process "$qa\IdleProbe.exe" -WindowStyle Hidden -PassThru
 $env:MWL_IDLE_FIXTURE=[string]$idle.Id
 Start-Sleep -Seconds 1
 $check=Start-Process "$qa\BackgroundProbe.exe" -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $report
 Get-Content -LiteralPath $report
 if($check.ExitCode -eq 0){"PASS normal memory priority throughout the comparison window in $($check.ExitTime-$check.StartTime)"}
 if($check.ExitCode -ne 0){throw 'comparison failed'}
 if(!$idle.WaitForExit(12000) -or $idle.ExitCode){throw 'Fixture did not exit cleanly'}
} finally {
 $env:MWL_KEEP_PROBE=$null
 $env:MWL_TEST_ROOT=$null
 $env:MWL_IDLE_FIXTURE=$null
 if(Test-Path -LiteralPath $report){Remove-Item -LiteralPath $report}
 Remove-Item -LiteralPath $root
}
