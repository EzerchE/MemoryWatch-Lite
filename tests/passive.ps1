# Isolated real-desktop observation. Never signal the public instance.
param([ValidateRange(10,3600)][int]$Seconds=300,[switch]$Panel,[switch]$SignInTrial)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$bin=Join-Path $root 'dist\qa'
$report=Join-Path $bin ("aggregate-"+[guid]::NewGuid().ToString('N')+'.txt')
if($Panel -and $Seconds -lt 120){throw 'Panel trial requires 120 seconds'}
if($Panel){$env:MWL_PANEL_TRIAL='1'}
$extra=@{}
if($SignInTrial){$extra.ArgumentList='--offline'}
$p=Start-Process @extra -FilePath "$bin\Tray.exe" -WindowStyle Hidden -PassThru -RedirectStandardOutput $report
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
if(!$p.WaitForExit(6000)){throw 'Observation shutdown timed out'}
if($p.ExitCode){throw "Observation failed with exit code $($p.ExitCode)"}
$line=Get-Content -LiteralPath $report -Raw
if($line -notmatch '^switches=\d+ predictions=\d+ hits=\d+ previous_app_hits=\d+ model_bytes=\d+ intervals=\d+ applied=\d+ restored=\d+ fault=0 cpu_baseline=\d+ cpu_alerts=\d+ seen=\d+ checks=\d+ applied_bg=0 tempo=\d+ probes=\d+ stalls=\d+ services=\d+ hosts=\d+ measured=\d+ shared=\d+ linked=\d+ with_links=\d+ commit_mib=\d+ cpu_ms=\d+ context_samples=\d+ ram_forecasts=\d+ guarded=\d+ disk_samples=\d+ disk_forecasts=\d+ build_samples=\d+ disk_checked=\d+ disk_hits=\d+ scans=\d+ minimized=\d+ supported=\d+ learned=\d+ energy_samples=\d+ dc=\d+ rates=\d+ mean_mw=\d+ zones=\d+ max_deci_c=\d+ monitor_eco=\d+ reduced=\d+ link_checks=\d+ link_samples=\d+ link_events=\d+ net_checks=\d+ net_paths=\d+ net_bridges=\d+ net_signals=\d+ vpn_seen=\d+ vpn_busy=\d+ remote_tcp=\d+ routed=\d+ remote_busy=\d+ remote_hits=\d+ energy_adapted=\d+ ac_profile=\d+ dc_profile=\d+ health_samples=\d+ startup_samples=\d+ cpu_events=\d+ memory_events=\d+ settle_seconds=\d+ settled=\d slow=\d evidence_scans=\d+ matched_processes=\d+ codec_samples=\d+ codec_ns=\d+ return_probes=\d+ last_reply_ms=\d+ store_reads=\d+ store_pairs=\d+ store_sum_tenths=\d+ store_peak_kib=\d+ commit_pct=\d+ commit_left_mib=\d+ page_used_mib=\d+ page_size_mib=\d+ extra_wait_s=\d+ io_pairs=\d+ read_us=\d+ usual_us=\d+ pages_sec=\d+ cost_ms_sec=\d+ io_delays=\d+ priority_pairs=\d+ priority_skips=\d+ cadence_slower=\d+ cadence_skipped=\d+ cadence_resets=\d+ sensor=\d+ power_events=\d+ cost_context=\d+ cost_discovery=\d+ cost_service=\d+ cost_heat=\d+ cost_saved=\d+ cost_signals=\d+ cost_runs=\d+ temp_cpu=\d+ temp_gpu=\d+ temp_ssd=\d+ temp_board=\d+ hwinfo=\d+ reason_checks=\d+ heat_risk=\d+ heat_limited=\d+ heat_limit=\d+ heat_events=\d+ heat_hits=\d+ heat_false=\d+ heat_missed=\d+ heat_skipped=\d+ heat_filtered=\d+ clock_samples=\d+ clock_min=\d+ clock_max=\d+ heat_compared=\d+ heat_rejected=\d+ heat_censored=\d+ heat_ready=\d+ fallback=\d+ cool_matches=\d+ cool_applied=0 cool_pairs=\d+ gpu_samples=\d+ gpu_peak=\d+ pressure_mask=\d+ combined=\d+ app_pauses=\d+ gpu_peak_kib=\d+ app_intervals=\d+ app_cpu=\d+ app_gpu=\d+ app_read=\d+ app_ram=\d+ app_gpu_valid=\d+ app_io_valid=\d+ groups=\d+ group_max=\d+ group_mib=\d+ group_fg=\d+ group_gpu=\d+ group_updates=\d+ group_profiles=\d+ group_leaks=\d+ group_risks=\d+ group_growth_scored=\d+ group_growth_hits=\d+ group_freeze_scored=\d+ group_freeze_hits=\d+ group_growth_missed=\d+ group_freeze_missed=\d+ group_growth_trials=\d+ group_freeze_trials=\d+ group_selected=\d+\s*$'){throw 'Missing or invalid aggregate'}
if($SignInTrial -and $line -notmatch 'startup_samples=[1-9]'){throw 'No startup samples'}
if($SignInTrial -and $Seconds -ge 60 -and $line -match 'settle_seconds=0 '){throw 'No sign-in observation'}
if($SignInTrial -and $Seconds -ge 60 -and $line -notmatch 'matched_processes=[1-9]'){throw 'No process coverage'}
if(!$SignInTrial -and $line -notmatch 'settle_seconds=0 settled=0 slow=0'){throw 'Manual launch trained'}
if(!$SignInTrial -and $line -notmatch 'startup_samples=0 '){throw 'Manual launch mislabeled'}
$line
Remove-Item -LiteralPath $report
