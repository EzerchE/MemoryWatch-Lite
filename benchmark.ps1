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
    if(!$p.WaitForExit(360000)){throw 'Probe timeout'}
    if($p.ExitCode -eq 42){throw 'Less than 512 MiB available. Retry later.'}
    if($p.ExitCode){throw "Probe error $($p.ExitCode)"}
    Import-Csv "$($job.Path)\probe.csv"
}
$results | ConvertTo-Csv -NoTypeInformation
if($results.Count -ne 4){throw 'Invalid sample count'}
$gain=foreach($i in 0,2){
    $c=$results[$i]
    $r=$results[$i+1]
    if($c.treatment -ne '0' -or $r.treatment -ne '1'){throw 'Invalid pairing'}
    $row=[ordered]@{MiB=4+6*$i}
    foreach($key in 'immediateKiB','after60KiB','after120KiB','after300KiB','rewarmedKiB'){
        $row[$key]=([int]$r.beforeKiB-[int]$r.$key)-([int]$c.beforeKiB-[int]$c.$key)
    }
    [pscustomobject]$row
}
'Control-adjusted private working set decreases in KiB. The large pair also re-reads at 120 seconds.'
$gain | Format-Table
$ranked=@($results | Where-Object treatment -eq '1' | Sort-Object { [long]$_.nextScoreKiB } -Descending)
"Highest learned score for a fresh helper with the same footprint = $($ranked[0].nextScoreKiB) KiB at $($ranked[0].beforeKiB) KiB before"
