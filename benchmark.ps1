$ErrorActionPreference='Stop'
$bin=Join-Path $PSScriptRoot 'dist'
$jobs=@()
foreach ($name in 'SmallControlProbe','SmallReclaimProbe','ControlProbe','ReclaimProbe'){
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
if($results.Count -ne 4){throw 'Invalid sample count'}
$gain=foreach($i in 0,2){
    $c=$results[$i]
    $r=$results[$i+1]
    if($c.treatment -ne '0' -or $r.treatment -ne '1'){throw 'Invalid pairing'}
    ([int]$r.beforeKiB-[int]$r.after60KiB)-([int]$c.beforeKiB-[int]$c.after60KiB)
}
"Control-adjusted private working set decrease after 60s (KiB) for 4 and 16 MiB probes = $gain"
"Difference (KiB) = $($gain[1]-$gain[0]). Synthetic pages can return on access."
