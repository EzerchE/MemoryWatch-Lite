# Isolated real-desktop observation. Never signal the public instance.
param([ValidateRange(10,3600)][int]$Seconds=300,[switch]$Panel)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$bin=Join-Path $root 'dist\qa'
$report=Join-Path $bin ("aggregate-"+[guid]::NewGuid().ToString('N')+'.txt')
if($Panel -and $Seconds -lt 120){throw 'Panel trial requires 120 seconds'}
if($Panel){$env:MWL_PANEL_TRIAL='1'}
$p=Start-Process -FilePath "$bin\Tray.exe" -WindowStyle Hidden -PassThru -RedirectStandardOutput $report
try {
    $env:MWL_PANEL_TRIAL=$null
    Start-Sleep -Seconds 2
    if($p.HasExited){throw 'Test monitor did not start. Check for another isolated test.'}
    $metrics="$report.metrics"
    try {
        $reader=Start-Process "$bin\Tray.exe" -ArgumentList "--measure $($p.Id) $Seconds" -WindowStyle Hidden -RedirectStandardOutput $metrics -Wait -PassThru
        if($reader.ExitCode){throw "Native measurement failed $($reader.ExitCode)"}
        Get-Content -LiteralPath $metrics
    } finally {
        if(Test-Path -LiteralPath $metrics){Remove-Item -LiteralPath $metrics}
    }
} finally {
    if(!$p.HasExited){Start-Process -FilePath "$bin\StopWatch.exe" -WindowStyle Hidden -Wait}
}
if(!$p.WaitForExit(6000) -or $p.ExitCode){throw 'Observation failed'}
$line=Get-Content -LiteralPath $report -Raw
if($line -notmatch '^switches=\d+ predictions=\d+ hits=\d+ previous_app_hits=\d+ model_bytes=\d+ intervals=\d+ applied=\d+ restored=\d+ fault=0 cpu_baseline=\d+ cpu_alerts=\d+ seen=\d+ checks=\d+ applied_bg=0 tempo=\d+ probes=\d+ stalls=\d+ services=\d+ hosts=\d+ measured=\d+ shared=\d+ linked=\d+ with_links=\d+ commit_mib=\d+ cpu_ms=\d+ context_samples=\d+ ram_forecasts=\d+ guarded=\d+ disk_samples=\d+ disk_forecasts=\d+ build_samples=\d+ disk_checked=\d+ disk_hits=\d+ scans=\d+ minimized=\d+ supported=\d+ learned=\d+ energy_samples=\d+ dc=\d+ rates=\d+ mean_mw=\d+ zones=\d+ max_deci_c=\d+ monitor_eco=\d+ reduced=\d+ link_checks=\d+ link_samples=\d+ link_events=\d+ net_checks=\d+ net_paths=\d+ net_bridges=\d+ net_signals=\d+ vpn_seen=\d+ vpn_busy=\d+ remote_tcp=\d+ routed=\d+ remote_busy=\d+ remote_hits=\d+ energy_adapted=\d+ ac_profile=\d+ dc_profile=\d+\s*$'){throw 'Missing or invalid aggregate'}
$line
Remove-Item -LiteralPath $report
