$ErrorActionPreference='Stop'
$jobs=foreach($name in 'FullPoolProbe','CompactPoolProbe'){
    $folder=New-Item -ItemType Directory -Path (Join-Path $PSScriptRoot ("dist\$name-"+[guid]::NewGuid().ToString('N')))
    Copy-Item -LiteralPath "$PSScriptRoot\dist\$name.exe" -Destination $folder
    $p=Start-Process -FilePath "$folder\$name.exe" -WindowStyle Hidden -PassThru
    [pscustomobject]@{Process=$p;Path=$folder.FullName;Name=$name}
}
foreach($job in $jobs){
    if(!$job.Process.WaitForExit(360000) -or $job.Process.ExitCode){throw "Failed $($job.Name)"}
    $rows=@(Import-Csv "$($job.Path)\probe.csv")
    if(($rows.seconds -join ',') -ne '0,1,60,300,301'){throw 'Incomplete measurements'}
    $drop=[int]$rows[0].poolKiB-[int]$rows[3].poolKiB
    if(($job.Name -eq 'CompactPoolProbe' -and $drop -le 0) -or ($job.Name -eq 'FullPoolProbe' -and $drop -ne 0) -or $rows[4].poolKiB -ne $rows[0].poolKiB){throw 'Unexpected pool size'}
    $job.Name
    $rows | Format-Table
}
