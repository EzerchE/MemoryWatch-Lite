param([switch]$IsolatedTests)
$ErrorActionPreference = 'Stop'
if(!$IsolatedTests){throw 'Use -IsolatedTests to keep the public monitor untouched.'}
$bin = Join-Path $PSScriptRoot 'dist'
if($IsolatedTests){$bin=Join-Path $bin 'qa'}
$tmp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("mw-test-" + [guid]::NewGuid().ToString('N')))
function Invoke-Check($name, $expected) {
    $p = Start-Process -FilePath "$tmp\$name.exe" -WindowStyle Hidden -PassThru
    if (!$p.WaitForExit(8000)) { throw "$name timed out" }
    if ($p.ExitCode -ne $expected) { throw "$name returned $($p.ExitCode)" }
}
try {
    foreach ($n in 'SelfTest','Tray','MemoryWatchLite','Adaptive','Reclaim','StopWatch','SeedStateProbe','ReadStateProbe') {
        Copy-Item -LiteralPath "$bin\$n.exe" -Destination $tmp
    }
    Copy-Item -LiteralPath "$PSScriptRoot\View.ps1" -Destination $tmp
    $monitor=Start-Process "$tmp\Tray.exe" -PassThru -WindowStyle Hidden
    try{
        Start-Sleep -Seconds 2
        if($monitor.HasExited){throw 'Tray could not start. Use an isolated test build.'}
        Invoke-Check MemoryWatchLite 3
        if (Get-ChildItem -LiteralPath $tmp -Filter '*.csv'){throw 'Live unexpectedly wrote a log'}
    } finally {if(!$monitor.HasExited){Invoke-Check StopWatch 0}}
    if(!$monitor.WaitForExit(5000) -or $monitor.ExitCode){throw 'Live shutdown failed'}
    Invoke-Check SelfTest 0
    if (@(Import-Csv "$tmp\selfcheck.csv").Count -ne 4) { throw 'Unexpected default groups' }
    "example-app","Example-App","Chrome" | Set-Content "$tmp\extra-apps.txt" -Encoding ascii
    Invoke-Check SelfTest 0
    $rows = @(Import-Csv "$tmp\selfcheck.csv")
    if ($rows.Count -ne 9 -or $rows[-1].app -ne 'example-app') { throw 'Group validation failed' }
    '=bad' | Set-Content "$tmp\extra-apps.txt" -Encoding ascii
    Invoke-Check SelfTest 17
    Remove-Item -LiteralPath "$tmp\extra-apps.txt"
    $monitor = Start-Process "$tmp\MemoryWatchLite.exe" -PassThru -WindowStyle Hidden
    try {
        Start-Sleep -Seconds 2
        if ($monitor.HasExited) { throw 'Close the public monitor before testing.' }
        Invoke-Check Adaptive 3
        Invoke-Check Reclaim 3
        $rows = @(Import-Csv "$tmp\apps-v5.csv")
        foreach($field in 'checks5m','at5mKiB','minRetainedKiB','deferred','priorTrials','scoreKiB'){
            if ($rows.Where({$_.$field -ne '0'}).Count) {throw "Invalid initial learning field $field"}
        }
        $web=$rows[3]
        $hosts=@(Import-Csv "$tmp\webview-hosts.csv")
        if (!$hosts.Count -or $hosts.Where({$_.time -ne $web.time}).Count) {throw 'Missing host sample'}
        foreach($key in 'count','unreadable','privateWSKiB','commitKiB'){
            $sum=($hosts | Measure-Object -Property $key -Sum).Sum
            if ($sum -ne [long]$web.$key) {throw "Host totals differ for $key"}
        }
        if ($rows.Count -ne 4 -or $rows.Where({$_.lowered -ne '0' -or $_.trims -ne '0' -or $_.suspects -ne '0' -or $_.followups -ne '0' -or $_.deltaValid -ne '0'}).Count) { throw 'Read-only check failed' }
    } finally {
        if (!$monitor.HasExited) { Invoke-Check StopWatch 0 }
    }
    if (!$monitor.WaitForExit(5000)) { throw 'Stop failed' }
    $fixture=$rows[0]
    $fixture.candidateApp='example-browser'
    $fixture.scoreKiB='4096'
    $fixture.checks5m='1'
    $fixture.at5mKiB='3584'
    $fixture.minRetainedKiB='3072'
    $fixture | Export-Csv "$tmp\apps-v5.csv" -Append
    $text = & "$tmp\View.ps1" | Out-String -Width 200
    if ($text -notmatch 'example-browser' -or $text -notmatch '3072') {throw 'Decision view failed'}
    $state=Join-Path $tmp 'history-v1.mwl'
    if(Test-Path -LiteralPath $state){throw 'Unexpected state'}
    Invoke-Check SeedStateProbe 0
    Invoke-Check SeedStateProbe 0
    Invoke-Check ReadStateProbe 0
    $bytes=[IO.File]::ReadAllBytes($state)
    $bytes[8]=$bytes[8] -bxor 1
    [IO.File]::WriteAllBytes($state,$bytes)
    Invoke-Check ReadStateProbe 62
    $originalHash=(Get-FileHash -LiteralPath $state).Hash
    $monitor=Start-Process "$tmp\Reclaim.exe" -WindowStyle Hidden -PassThru
    try {
        Start-Sleep -Seconds 1
        if($monitor.HasExited){throw 'Corrupt file prevented safe fallback'}
        $fallback=Import-Csv "$tmp\apps-v5.csv" | Select-Object -Last 1
        if($fallback.stateStatus -ne '2' -or $fallback.restoredProfiles -ne '0'){throw 'Unexpected recovery state'}
    } finally {
        if(!$monitor.HasExited){Invoke-Check StopWatch 0}
    }
    if(!$monitor.WaitForExit(5000) -or (Get-FileHash -LiteralPath $state).Hash -ne $originalHash){throw 'Original file was changed'}
    Invoke-Check SeedStateProbe 0
    foreach ($mode in 'Adaptive','Reclaim') {
        $monitor = Start-Process "$tmp\$mode.exe" -PassThru -WindowStyle Hidden
        try {
            Start-Sleep -Seconds 1
            if ($monitor.HasExited) { throw "$mode exited unexpectedly" }
            $sample = @(Import-Csv "$tmp\apps-v5.csv" | Select-Object -Last 4)
            if($mode -eq 'Reclaim' -and ($sample[-1].stateStatus -ne '1' -or $sample[-1].restoredProfiles -ne '2')){throw 'Restore failed'}
            if($mode -eq 'Adaptive' -and $sample[-1].stateStatus -ne '0'){throw 'Unexpected state access'}
            if ($sample.Count -ne 4 -or $sample.Where({$_.trims -ne '0' -or $_.lowered -ne '0'}).Count) { throw 'Startup guard failed' }
        } finally {
            if (!$monitor.HasExited) { Invoke-Check StopWatch 0 }
        }
        if (!$monitor.WaitForExit(5000)) { throw 'Mode stop failed' }
    }
    'PASS: CPU alert learning, cooldown and burst rejection, self priority rollback, external override, cooldown, adaptive pressure timing, CPU load, power source, app transitions, history reset, habit drift, Live event model, Live start/stop, log-free operation, pool compaction, restart restore, cooldown, expiry, corruption, host ancestry, PID reuse, CSV safety, WebView2 totals, cold start, learned ranking, profile isolation, backoff, recovery, five-minute feedback, leak trajectories, reclaim gates, rebound, startup guard, thresholds, classification, priority round trip, configuration, read-only mode, single instance, shutdown.'
} finally {
    foreach ($name in 'View.ps1','history-v1.mwl','SeedStateProbe.exe','ReadStateProbe.exe','SelfTest.exe','Tray.exe','MemoryWatchLite.exe','Adaptive.exe','Reclaim.exe','StopWatch.exe','apps-v5.csv','webview-hosts.csv','selfcheck.csv','extra-apps.txt') {
        $f = Join-Path $tmp $name
        if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f }
    }
    [IO.Directory]::Delete($tmp.FullName,$false)
}
