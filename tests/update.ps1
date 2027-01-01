# Use Windows PowerShell 5.1 like the on-demand helper. No production targets.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
. "$root\src\update.ps1"
Add-Type -AssemblyName System.IO.Compression
$qa=Join-Path $root 'dist\qa'
$work=Join-Path $qa ('upgrade-'+[guid]::NewGuid().ToString('N'))
[void](New-Item -ItemType Directory -Path $work)
$target=Join-Path $work 'MemoryWatchLite.exe'
$fixture=Join-Path $qa 'Tray.exe'
$version=(Get-Item $fixture).VersionInfo.ProductVersion
$imageBytes=[IO.File]::ReadAllBytes($fixture)
$buffer=[IO.MemoryStream]::new()
$zip=[IO.Compression.ZipArchive]::new($buffer,[IO.Compression.ZipArchiveMode]::Create,$true)
$entry=$zip.CreateEntry('MemoryWatchLite.exe').Open()
$entry.Write($imageBytes,0,$imageBytes.Length)
$entry.Dispose()
[void]$zip.CreateEntry('README.md')
$zip.Dispose()
$archiveBytes=$buffer.ToArray()
$testKey=[Security.Cryptography.RSACng]::new(3072)
$testPin=[Convert]::ToBase64String($testKey.ExportParameters($false).Modulus)
$message='MWL1|windows-x64|'+$version+'|'+(Get-Digest $archiveBytes)+'|'+(Get-Digest $imageBytes)
$signature=$testKey.SignData([Text.Encoding]::ASCII.GetBytes($message),[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
$testKey.Dispose()
$manifestBytes=[Text.Encoding]::ASCII.GetBytes($message+'|'+[Convert]::ToBase64String($signature))
function Read-ReleaseBytes($url,$max){
    if($url -ceq 'https://github.com/EzerchE/MemoryWatch-Lite/releases/latest/download/update-v1.txt'){return ,$manifestBytes}
    if($url -ceq ('https://github.com/EzerchE/MemoryWatch-Lite/releases/download/v'+$version+'/MemoryWatch-Lite-v'+$version+'-windows-x64.zip')){return ,$archiveBytes}
    throw 'Unexpected URL'
}
function Assert-Rejected([scriptblock]$action){
    try{& $action|Out-Null}catch{return}
    throw 'Bad input accepted'
}
function Stop-Fixture {
    foreach($p in Get-Process MemoryWatchLite -ErrorAction SilentlyContinue){
        if($p.Path -eq $target){
            $event=Open-Ready $p.Id
            [void]$event.Set()
            $event.Dispose()
            if(!$p.WaitForExit(6000)){throw 'Test process did not exit'}
        }
    }
}
try{
    $meta=Confirm-Manifest $manifestBytes $testPin
    $bad=$manifestBytes.Clone()
    $bad[24]=$bad[24] -bxor 1
    Assert-Rejected {Confirm-Manifest $bad $testPin}
    Assert-Rejected {Confirm-Manifest $manifestBytes (Get-Content "$root\release.pub" -Raw).Trim()}
    $bad=$archiveBytes.Clone()
    $bad[100]=$bad[100] -bxor 1
    Assert-Rejected {Get-Image $bad $meta}
    $wrong=$meta.Clone()
    $wrong.Image='0'*64
    Assert-Rejected {Get-Image $archiveBytes $wrong}
    'PASS manifest pin, signature, archive and image tampering'
    $originalStart=(Get-Command Start-Verified).ScriptBlock
    function Start-Verified($path,$expected){
        if($script:rejectLaunch){$script:rejectLaunch=$false;throw 'Simulated failed launch'}
        & $originalStart $path $expected
    }
    foreach($rollback in $true,$false){
        $script:rejectLaunch=$rollback
        [IO.File]::WriteAllBytes($target,($imageBytes+[byte[]](1,2,3)))
        $before=Get-Digest ([IO.File]::ReadAllBytes($target))
        $app=Start-Process $target -WindowStyle Hidden -PassThru
        Start-Sleep -Milliseconds 900
        if($app.HasExited){throw 'Start failed. Run separately from other QA probes.'}
        foreach($v in $version,'9999.0.0'){
            if(!(Invoke-Release $app.Id $testPin $v) -or $app.HasExited){throw 'Version gate failed'}
        }
        try{Invoke-Release $app.Id $testPin '0.0.1'}catch{
            if(!$rollback -or $_.Exception.Message -ne 'Simulated failed launch'){throw}
        }
        Start-Sleep -Milliseconds 600
        $after=Get-Digest ([IO.File]::ReadAllBytes($target))
        $expected=if($rollback){$before}else{$meta.Image}
        $live=@(Get-Process MemoryWatchLite -ErrorAction SilentlyContinue|Where-Object Path -eq $target)
        if(!$app.HasExited -or $after -cne $expected -or $live.Count -ne 1 -or $live[0].Id -eq $app.Id){throw 'Restart verification failed'}
        Stop-Fixture
        "PASS same and older versions skipped, clean exit and restart, rollback=$rollback"
    }
}finally{
    Stop-Fixture
    if(Test-Path -LiteralPath $target){Remove-Item -LiteralPath $target}
    if(!(Get-ChildItem -LiteralPath $work)){Remove-Item -LiteralPath $work}
}
