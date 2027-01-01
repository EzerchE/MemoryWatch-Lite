# Read only aggregated data. Run from the extracted release directory.
$ErrorActionPreference = 'Stop'
$log = Join-Path $PSScriptRoot 'apps-v5.csv'
if (!(Test-Path -LiteralPath $log)) { throw 'Start MemoryWatchLite.exe first.' }
$rows = @(Import-Csv -LiteralPath $log)
if (!$rows.Count) { throw 'Waiting for a sample. Try again in 30 seconds.' }
$last = $rows[-1]
switch ($last.stateStatus) {
    '1' { "Profiles restored at startup = $($last.restoredProfiles)" }
    '2' { Write-Warning 'History could not be read. This run uses session-only feedback and preserves the original file.' }
    '3' { Write-Warning 'History write failed. Reclaim will retry.' }
}
"Sample $($last.time) | Available $($last.availableMiB) MiB | Pressure $($last.pressure)"
$rows | Where-Object { $_.time -eq $last.time } | ForEach-Object {
    [pscustomobject]@{
        App = $_.app
        Processes = $_.count
        RAM_MiB = [math]::Round($_.privateWSKiB / 1024, 1)
        Commit_MiB = [math]::Round($_.commitKiB / 1024, 1)
        Delta5m_MiB = if ($_.deltaValid -eq '1') { $_.delta5minMiB } else { '-' }
        Suspects = $_.suspects
        FloorRise_MiB = $_.maxFloorGrowthMiB
        Lowered = $_.lowered
        Status = $_.state
    }
} | Format-Table -AutoSize

$hostFile = Join-Path $PSScriptRoot 'webview-hosts.csv'
if (Test-Path -LiteralPath $hostFile) {
    $details = @(Import-Csv -LiteralPath $hostFile | Where-Object { $_.time -eq $last.time -and [int]$_.count -gt 0 })
    if ($details.Count) {
        'WebView2 by launcher (already included above, may be shared)'
        $details | Sort-Object { [long]$_.privateWSKiB } -Descending | ForEach-Object {
            [pscustomobject]@{
                Launcher = $_.launcher
                Processes = $_.count
                Unreadable = $_.unreadable
                RAM_MiB = [math]::Round($_.privateWSKiB / 1024, 1)
                Commit_MiB = [math]::Round($_.commitKiB / 1024, 1)
            }
        } | Format-Table -AutoSize
    }
}

$decisions = @($rows | Where-Object { [int]$_.deferred -or [int]$_.scoreKiB })
if ($decisions.Count) {
    'Reclaim decisions. Scores are ranking weights.'
    $decisions | Select-Object -Last 10 time,app,candidateApp,priorTrials,scoreKiB,deferred,trims | Format-Table -AutoSize
}
$checks = @($rows | Where-Object { [int]$_.checks5m })
if ($checks.Count) {
    'Five-minute observations by group. Each row covers completed checks only.'
    $checks | Select-Object -Last 10 time,app,checks5m,at5mKiB,minRetainedKiB | Format-Table -AutoSize
}
$events = @($rows | Where-Object { [int]$_.trims -or [int]$_.followups -or [int]$_.errors -or [int]$_.suspects })
if ($events.Count) {
    'Latest events in this file. Follow-ups can overlap and should never be added together.'
    $events | Select-Object -Last 10 time,app,suspects,trims,dropKiB,followups,retainedKiB,reboundKiB,errors | Format-Table -AutoSize
} elseif (!$decisions.Count -and !$checks.Count) {
    'No reclaim events or leak warnings in this file.'
}
