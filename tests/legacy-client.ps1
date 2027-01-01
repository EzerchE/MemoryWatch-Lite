# Read-only v0.19 protocol compatibility test. No installation or process control.
param([switch]$ManifestOnly)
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
    if($text -cnotmatch '\A(MWL2\|windows-x64\|((?:0|[1-9]\d{0,3})\.(?:0|[1-9]\d{0,3})\.(?:0|[1-9]\d{0,3}))\|([A-F0-9]{64}))\|([a-zA-Z0-9+/]{512})\z'){throw 'Invalid release format'}
    $parts=$Matches
    $params=New-Object Security.Cryptography.RSAParameters
    $params.Modulus=[Convert]::FromBase64String($pin)
    $params.Exponent=[byte[]](1,0,1)
    $rsa=[Security.Cryptography.RSACng]::new()
    try{
        $rsa.ImportParameters($params)
        if(!$rsa.VerifyData([Text.Encoding]::ASCII.GetBytes($parts[1]),[Convert]::FromBase64String($parts[4]),[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)){throw 'Release signature rejected'}
    }finally{$rsa.Dispose()}
    return @{Version=[version]$parts[2];Image=$parts[3]}
}
function Get-Digest($inputData){
    $sha=[Security.Cryptography.SHA256]::Create()
    try{return [BitConverter]::ToString($sha.ComputeHash($inputData)).Replace('-','')}finally{$sha.Dispose()}
}
function Get-Image([byte[]]$bytes,$manifest){
    if($bytes.Length -lt 1024 -or $bytes.Length -gt 4194304 -or (Get-Digest $bytes) -cne $manifest.Image){throw 'Image mismatch'}
    return ,$bytes
}
# Read-only check against public GitHub assets, suitable for Windows PowerShell 5.1.
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot

[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
$base='https://github.com/EzerchE/MemoryWatch-Lite/releases/'
$pin=(Get-Content "$root\release.pub" -Raw).Trim()
$v=(Get-Content "$root\VERSION" -Raw).Trim()
$manifest=Confirm-Manifest (Read-ReleaseBytes ($base+'latest/download/update-v2.txt') 2048) $pin
if($ManifestOnly){return}
if($manifest.Version.ToString() -cne $v){throw 'Unexpected live version'}
$payload=Get-Image (Read-ReleaseBytes ($base+'download/v'+$v+'/MemoryWatchLite.exe') 4194304) $manifest
if((Get-Digest $payload) -cne (Get-Digest ([IO.File]::ReadAllBytes("$root\dist\Tray.exe")))){throw 'Unexpected binary'}
"PASS live signature, version, EXE and local build match v$v"
