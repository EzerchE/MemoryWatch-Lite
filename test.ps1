$ErrorActionPreference = 'Stop'
$bin = Join-Path $PSScriptRoot 'dist'
$tmp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("mw-test-" + [guid]::NewGuid().ToString('N')))
function Invoke-Check($name, $expected) {
    $p = Start-Process -FilePath "$tmp\$name.exe" -WindowStyle Hidden -PassThru
    if (!$p.WaitForExit(8000)) { throw "$name timed out" }
    if ($p.ExitCode -ne $expected) { throw "$name returned $($p.ExitCode)" }
}
try {
    foreach ($n in 'SelfTest','MemoryWatchLite','Adaptive','Reclaim','StopWatch') {
        Copy-Item -LiteralPath "$bin\$n.exe" -Destination $tmp
    }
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
        $rows = @(Import-Csv "$tmp\apps-v2.csv")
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
    foreach ($mode in 'Adaptive','Reclaim') {
        $monitor = Start-Process "$tmp\$mode.exe" -PassThru -WindowStyle Hidden
        try {
            Start-Sleep -Seconds 1
            if ($monitor.HasExited) { throw "$mode exited unexpectedly" }
            $sample = @(Import-Csv "$tmp\apps-v2.csv" | Select-Object -Last 4)
            if ($sample.Count -ne 4 -or $sample.Where({$_.trims -ne '0' -or $_.lowered -ne '0'}).Count) { throw 'Startup guard failed' }
        } finally {
            if (!$monitor.HasExited) { Invoke-Check StopWatch 0 }
        }
        if (!$monitor.WaitForExit(5000)) { throw 'Mode stop failed' }
    }
    'PASS: host ancestry, PID reuse, CSV safety, WebView2 totals, largest candidate, leak trajectories, reclaim gates, rebound, startup guard, thresholds, classification, priority round trip, configuration, read-only mode, single instance, shutdown.'
} finally {
    foreach ($name in 'SelfTest.exe','MemoryWatchLite.exe','Adaptive.exe','Reclaim.exe','StopWatch.exe','apps-v2.csv','webview-hosts.csv','selfcheck.csv','extra-apps.txt') {
        $f = Join-Path $tmp $name
        if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f }
    }
    [IO.Directory]::Delete($tmp.FullName,$false)
}
