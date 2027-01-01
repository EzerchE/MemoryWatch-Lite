# Embedded as literal code by the native launcher. Downloaded bytes are never scripts.
function Read-ReleaseBytes([string]$url,[int]$max) {
    $request=[Net.HttpWebRequest]::Create($url)
    $request.UserAgent='MemoryWatch-Lite'
    $request.Timeout=20000
    $request.ReadWriteTimeout=15000
    $request.MaximumAutomaticRedirections=5
    $response=$request.GetResponse()
    try {
        if($response.ResponseUri.Scheme -ne 'https' -or $response.ContentLength -gt $max){throw 'Unexpected response'}
        $stream=$response.GetResponseStream()
        $buf=[byte[]]::new(16384)
        $data=[IO.MemoryStream]::new()
        while(($n=$stream.Read($buf,0,$buf.Length)) -gt 0){
            if($data.Length+$n -gt $max){throw 'Size limit exceeded'}
            $data.Write($buf,0,$n)
        }
        return ,$data.ToArray()
    }finally{$response.Dispose()}
}
function Confirm-Manifest([byte[]]$raw,[string]$pin){
    $text=[Text.Encoding]::ASCII.GetString($raw)
    if($text -cnotmatch '\A(MWL1\|windows-x64\|((?:0|[1-9]\d{0,3})\.(?:0|[1-9]\d{0,3})\.(?:0|[1-9]\d{0,3}))\|([A-F0-9]{64})\|([A-F0-9]{64}))\|([a-zA-Z0-9+/]{512})\z'){throw 'Invalid release format'}
    $parts=$Matches
    $params=New-Object Security.Cryptography.RSAParameters
    $params.Modulus=[Convert]::FromBase64String($pin)
    $params.Exponent=[byte[]](1,0,1)
    $rsa=[Security.Cryptography.RSACng]::new()
    try{
        $rsa.ImportParameters($params)
        if(!$rsa.VerifyData([Text.Encoding]::ASCII.GetBytes($parts[1]),[Convert]::FromBase64String($parts[5]),[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)){throw 'Release signature rejected'}
    }finally{$rsa.Dispose()}
    return @{Version=[version]$parts[2];Archive=$parts[3];Image=$parts[4]}
}
function Get-Digest($inputData){
    $sha=[Security.Cryptography.SHA256]::Create()
    try{return [BitConverter]::ToString($sha.ComputeHash($inputData)).Replace('-','')}finally{$sha.Dispose()}
}
function Get-Image([byte[]]$bytes,$manifest){
    if((Get-Digest $bytes) -cne $manifest.Archive){throw 'Archive mismatch'}
    Add-Type -AssemblyName System.IO.Compression
    $zip=[IO.Compression.ZipArchive]::new([IO.MemoryStream]::new($bytes))
    try{
        $entry=$zip.GetEntry('MemoryWatchLite.exe')
        if($zip.Entries.Count -ne 2 -or !$zip.GetEntry('README.md') -or !$entry -or $entry.Length -gt 4194304 -or $entry.Length -lt 1024){throw 'Unexpected archive layout'}
        $output=[IO.MemoryStream]::new()
        $entry.Open().CopyTo($output)
        $image=$output.ToArray()
        if($image.Length -ne $entry.Length -or (Get-Digest $image) -cne $manifest.Image){throw 'Image mismatch'}
        return ,$image
    }finally{$zip.Dispose()}
}
function Open-Ready([int]$id){
    return [Threading.EventWaitHandle]::OpenExisting('Local\MWL.Ready.'+$id)
}
function Start-Verified([string]$path,[string]$expected){
    $guard=[IO.File]::OpenRead($path)
    try{
        if((Get-Digest $guard) -cne $expected){throw 'Changed executable'}
        $info=[Diagnostics.ProcessStartInfo]::new($path)
        $info.UseShellExecute=$false
        $info.WorkingDirectory=[IO.Path]::GetDirectoryName($path)
        return [Diagnostics.Process]::Start($info)
    }finally{$guard.Dispose()}
}
function Install-Image($owner,[byte[]]$image,$manifest){
    $path=$owner.MainModule.FileName
    if([IO.Path]::GetFileName($path) -ine 'MemoryWatchLite.exe' -or $path.StartsWith('\\') -or ([IO.File]::GetAttributes($path) -band [IO.FileAttributes]::ReparsePoint)){throw 'Unsupported location'}
    $old=Get-Digest ([IO.File]::ReadAllBytes($path))
    $prefix=$path+'.'+[guid]::NewGuid().ToString('N')
    $stage=$prefix+'.new'
    $backup=$prefix+'.bak'
    $created=$false
    $stopped=$false
    $replaced=$false
    $child=$null
    try{
        $file=[IO.File]::Open($stage,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
        $created=$true
        try{$file.Write($image,0,$image.Length);$file.Flush($true)}finally{$file.Dispose()}
        if((Get-Digest ([IO.File]::ReadAllBytes($stage))) -cne $manifest.Image -or [Diagnostics.FileVersionInfo]::GetVersionInfo($stage).ProductVersion -cne $manifest.Version.ToString()){throw 'Staging failed'}
        $ready=Open-Ready $owner.Id
        try{
            if($owner.HasExited){throw 'Session ended'}
            [void]$ready.Set()
            if(!$owner.WaitForExit(15000) -or $owner.ExitCode -ne 0){throw 'Monitor did not exit cleanly'}
            $stopped=$true
        }finally{$ready.Dispose()}
        if((Get-Digest ([IO.File]::ReadAllBytes($path))) -cne $old){throw 'Original changed'}
        [IO.File]::Replace($stage,$path,$backup)
        $replaced=$true
        $child=Start-Verified $path $manifest.Image
        for($i=0;$i -lt 100;$i++){
            if($child.WaitForExit(100)){throw 'New process stopped'}
            try{$signal=Open-Ready $child.Id}catch{continue}
            $signal.Dispose()
            if($child.WaitForExit(750)){throw 'Startup failed'}
            $stopped=$false
            [IO.File]::Delete($backup)
            return
        }
        throw 'Startup unconfirmed'
    }catch{
        if($stopped -and (!$child -or $child.HasExited)){
            if($replaced){
                if((Get-Digest ([IO.File]::ReadAllBytes($backup))) -cne $old){throw 'Backup changed'}
                [IO.File]::Replace($backup,$path,$prefix+'.failed')
                [IO.File]::Delete($prefix+'.failed')
            }
            [void](Start-Verified $path $old)
        }
        throw
    }finally{
        if($created -and !$replaced -and [IO.File]::Exists($stage)){[IO.File]::Delete($stage)}
    }
}
function Invoke-Release([int]$ownerId,[string]$pin,[version]$localVersion){
    $ErrorActionPreference='Stop'
    $base='https://github.com/EzerchE/MemoryWatch-Lite/releases/'
    $owner=[Diagnostics.Process]::GetProcessById($ownerId)
    [void]$owner.Handle
    $mutex=[Threading.Mutex]::new($false,'Local\MWL.Update.'+$ownerId)
    if(!$mutex.WaitOne(0)){return}
    try{
        [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
        $manifest=Confirm-Manifest (Read-ReleaseBytes ($base+'latest/download/update-v1.txt') 2048) $pin
        $v=$manifest.Version
        if($v -le $localVersion){return 'No newer signed release is available.'}
        $url=$base+'download/v'+$v+'/MemoryWatch-Lite-v'+$v+'-windows-x64.zip'
        $image=Get-Image (Read-ReleaseBytes $url 4194304) $manifest
        Install-Image $owner $image $manifest
    }finally{$mutex.ReleaseMutex();$mutex.Dispose()}
}
