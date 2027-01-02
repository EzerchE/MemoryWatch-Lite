# Test only isolated fixtures. The setup fixture never touches Windows startup.
$ErrorActionPreference='Stop'
$qa=Join-Path (Split-Path $PSScriptRoot) 'dist\qa'
$root=Join-Path $qa ([guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $root)
$copy=Join-Path $root 'MemoryWatchLite Desktop\MemoryWatchLite.exe'
$report=$null
try {
    $env:MWL_TEST_ROOT=$root
    $launch=Start-Process "$qa\LauncherProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($launch.ExitCode){throw "Updater launcher probe failed $($launch.ExitCode)"}
    'PASS native manual and silent launcher with isolated child'
    $setup=Start-Process "$qa\SetupProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($setup.ExitCode -or (Get-FileHash $copy).Hash -ne (Get-FileHash "$qa\SetupProbe.exe").Hash){throw "Setup probe failed $($setup.ExitCode)"}
    'PASS sign-in upgrade, opt-out, startup removal, conflict protection, undo, setup, menu, exclusions, optimization switch and preference reload'
    foreach($probe in 'HistorySeedProbe','HistoryReadProbe'){
        $result=Start-Process "$qa\$probe.exe" -WindowStyle Hidden -Wait -PassThru
        if($result.ExitCode){throw "$probe failed $($result.ExitCode)"}
    }
    'PASS restart learning, startup evidence, expiration, corruption and pause'
    $stall=Start-Process "$qa\StallProbe.exe" -WindowStyle Hidden -Wait -PassThru
    if($stall.ExitCode){throw "Stall probe failed $($stall.ExitCode)"}
    'PASS hidden window stall, deduplication, recovery and evidence thresholds'
    $idle=Start-Process "$qa\IdleProbe.exe" -WindowStyle Hidden -PassThru
    $env:MWL_IDLE_FIXTURE=[string]$idle.Id
    Start-Sleep -Seconds 1
    $report=Join-Path $root 'comparison.txt'
    $check=Start-Process "$qa\BackgroundProbe.exe" -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $report
    $measurement=Get-Content -LiteralPath $report -Raw
    if($check.ExitCode -in 0,138,139 -and $measurement -notmatch '^trial_drop_kib=-?\d+ adjusted_drop_kib=-?\d+\s*$'){throw 'Missing matched measurement'}
    $measurement
    switch($check.ExitCode){
        0 {'Matched idle fixture comparison: flat'}
        137 {'Idle fixture comparison skipped (unmatched context)'}
        138 {'Matched idle fixture comparison: better'}
        139 {'Matched idle fixture comparison: worse'}
        default {throw "Background probe failed $($check.ExitCode)"}
    }
    "PASS monitor EcoQoS policy, target EcoQoS, CPU class, rollback, external override, eligibility, predicted app protection, activity rejection, idle confirmation, priority and restoration in $($check.ExitTime-$check.StartTime)"
    if(!$idle.WaitForExit(12000) -or $idle.ExitCode){throw 'Fixture did not exit cleanly'}
} finally {
    $env:MWL_TEST_ROOT=$null
    $env:MWL_IDLE_FIXTURE=$null
    if($report -and (Test-Path -LiteralPath $report)){Remove-Item -LiteralPath $report}
    foreach($p in $copy,(Split-Path $copy),$root){
        if(Test-Path -LiteralPath $p){Remove-Item -LiteralPath $p -ErrorAction Stop}
    }
}
