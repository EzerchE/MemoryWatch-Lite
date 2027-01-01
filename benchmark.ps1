$ErrorActionPreference='Stop'
$bin=Join-Path $PSScriptRoot 'dist'
$jobs=@()
foreach ($name in 'ControlProbe','ReclaimProbe'){
    $folder=New-Item -ItemType Directory -Path (Join-Path $bin ("$name-"+[guid]::NewGuid().ToString('N')))
    Copy-Item -LiteralPath "$bin\$name.exe" -Destination $folder
    $p=Start-Process -FilePath "$folder\$name.exe" -WindowStyle Hidden -PassThru
    $jobs+=[pscustomobject]@{Process=$p;Path=$folder.FullName}
}
$results=foreach($job in $jobs){
    $p=$job.Process
    if(!$p.WaitForExit(90000)){throw 'Probe timeout'}
    if($p.ExitCode -eq 42){throw 'Less than 512 MiB available. Retry later.'}
    if($p.ExitCode){throw "Probe error $($p.ExitCode)"}
    Import-Csv "$($job.Path)\probe.csv"
}
$results | Format-Table
if($results.Count -ne 2 -or $results[0].treatment -ne '0' -or $results[1].treatment -ne '1'){throw 'Invalid results'}
$baseline=[int]$results[0].beforeKiB-[int]$results[0].after60KiB
$observed=[int]$results[1].beforeKiB-[int]$results[1].after60KiB
"Control-adjusted private working set change at 60s (KiB): $($observed-$baseline)"
"These are synthetic pages. Re-access can bring them back."
