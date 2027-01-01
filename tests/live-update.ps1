# Read-only live worker benchmark. Actual replacement and rollback are in tests/update.ps1.
param([ValidateRange(1,10)][int]$Runs=3)
$ErrorActionPreference='Stop'
$exe=Join-Path (Split-Path $PSScriptRoot) 'dist\MemoryWatchLite.exe'
for($i=1;$i -le $Runs;$i++){
    $p=Start-Process $exe -ArgumentList '--check-only' -WindowStyle Hidden -PassThru
    $peak=0L
    $private=0L
    while(!$p.WaitForExit(20)){
        $p.Refresh()
        $peak=[Math]::Max($peak,$p.PeakWorkingSet64)
        $private=[Math]::Max($private,$p.PrivateMemorySize64)
    }
    if($p.ExitCode){throw "Manifest check failed $($p.ExitCode)"}
    [pscustomobject]@{Run=$i;PeakTotalWSKiB=$peak/1024;MaxSampledCommitKiB=$private/1024;CpuMs=$p.TotalProcessorTime.TotalMilliseconds;ElapsedMs=[int]($p.ExitTime-$p.StartTime).TotalMilliseconds}
}
