# Orchestrate isolated native binaries. Only QA builds accept local test assets.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$qa=Join-Path $root 'dist\qa'
$work=Join-Path $qa ('upgrade-'+[guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $work)
$target=Join-Path $work 'MemoryWatchLite.exe'
$image=[IO.File]::ReadAllBytes("$qa\Tray.exe")
$version=(Get-Item "$qa\Tray.exe").VersionInfo.ProductVersion
$rsa=[Security.Cryptography.RSACng]::new(3072)
$pin=[Convert]::ToBase64String($rsa.ExportParameters($false).Modulus)
[IO.File]::WriteAllText($target+'.pin',$pin)
function Save-Manifest([string]$v){
    $message='MWL2|windows-x64|'+$v+'|'+(Get-FileHash "$qa\Tray.exe").Hash
    $sig=$rsa.SignData([Text.Encoding]::ASCII.GetBytes($message),[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
    [IO.File]::WriteAllText($target+'.mwl-test',$message+'|'+[Convert]::ToBase64String($sig))
}
function Stop-Fixture {
    foreach($p in Get-Process MemoryWatchLite -ErrorAction SilentlyContinue){
        if($p.Path -eq $target){
            $e=[Threading.EventWaitHandle]::OpenExisting('Local\MWL.Ready.'+$p.Id)
            [void]$e.Set()
            $e.Dispose()
            if(!$p.WaitForExit(6000)){throw 'Test process did not exit'}
        }
    }
}
function Check-Worker($mode,$expected) {
    $worker=Start-Process $target -ArgumentList "--auto $($app.Id) $mode" -WindowStyle Hidden -PassThru
    if(!$worker.WaitForExit(25000)){throw "Timeout in $mode"}
    if($worker.ExitCode -ne $expected){throw "Native $mode returned $($worker.ExitCode), expected $expected"}
}
try{
    foreach($mode in 'rollback','install'){
        [IO.File]::WriteAllBytes($target,($image+[byte[]](1,2,3)))
        $before=(Get-FileHash $target).Hash
        $app=Start-Process $target -WindowStyle Hidden -PassThru
        Start-Sleep -Milliseconds 1000
        if($app.HasExited){throw 'Isolated monitor unavailable'}
        Save-Manifest $version
        [IO.File]::WriteAllBytes($target+'.image',$image)
        if($mode -eq 'rollback'){
            Check-Worker 'same' 0
            [IO.File]::WriteAllText($target+'.pin',(Get-Content "$root\release.pub" -Raw).Trim())
            Check-Worker 'pin' 25
            [IO.File]::WriteAllText($target+'.pin',$pin)
            Save-Manifest '0.0.0'
            Check-Worker 'older' 0
            Save-Manifest '9999.0.1'
            Check-Worker 'metadata' 33
            Save-Manifest $version
            $bad=$image.Clone()
            $bad[100]=$bad[100] -bxor 1
            [IO.File]::WriteAllBytes($target+'.image',$bad)
            Check-Worker 'image' 32
            [IO.File]::WriteAllBytes($target+'.image',$image)
            if($app.HasExited -or (Get-FileHash $target).Hash -ne $before){throw 'Rejected update changed monitor'}
            'PASS native version gates, pinned key, metadata and tampered image rejection'
            Check-Worker $mode 35
        }else{Check-Worker $mode 0}
        Start-Sleep -Milliseconds 1000
        $expected=if($mode -eq 'rollback'){$before}else{(Get-FileHash "$qa\Tray.exe").Hash}
        $live=@(Get-Process MemoryWatchLite -ErrorAction SilentlyContinue|Where-Object Path -eq $target)
        if(!$app.HasExited -or (Get-FileHash $target).Hash -ne $expected -or $live.Count -ne 1 -or $live[0].Id -eq $app.Id){throw "Bad restart $mode"}
        if($mode -eq 'install'){Start-Sleep -Seconds 5}
        if(Get-ChildItem -LiteralPath $work -Filter '*.mwl-*'|Where-Object Extension -in '.bak','.new'){throw "Unexpected stage or backup $mode"}
        Stop-Fixture
        "PASS native $mode, clean restart and cleanup"
    }
}finally{
    $rsa.Dispose()
    Stop-Fixture
    foreach($file in $target,($target+'.image'),($target+'.pin'),($target+'.mwl-test')){
        if(Test-Path -LiteralPath $file){Remove-Item -LiteralPath $file}
    }
    if(!(Get-ChildItem -LiteralPath $work)){Remove-Item -LiteralPath $work}
}