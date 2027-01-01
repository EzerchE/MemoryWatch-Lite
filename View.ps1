# Read only aggregated data. Run from the extracted release directory.
$ErrorActionPreference = 'Stop'
$log = Join-Path $PSScriptRoot 'apps.csv'
if (!(Test-Path -LiteralPath $log)) { throw 'Start MemoryWatchLite.exe first.' }
$rows = @(Import-Csv -LiteralPath $log)
if (!$rows.Count) { throw 'Waiting for a sample. Try again in 30 seconds.' }
$last = $rows[-1]
"Sample $($last.time) | Available $($last.availableMiB) MiB | Pressure $($last.pressure)"
$rows | Where-Object { $_.time -eq $last.time } | ForEach-Object {
    [pscustomobject]@{
        App = $_.app
        Processes = $_.count
        RAM_MiB = [math]::Round($_.privateWSKiB / 1024, 1)
        Commit_MiB = [math]::Round($_.commitKiB / 1024, 1)
        Delta5m_MiB = if ($_.deltaValid -eq '1') { $_.delta5minMiB } else { '-' }
        Lowered = $_.lowered
        Status = $_.state
    }
} | Format-Table -AutoSize
