# Maintainer only. Private key material stays in the current user's CNG store.
param([switch]$Initialize)
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$name='MemoryWatchLite.Release.v1'
$public=Join-Path $PSScriptRoot 'release.pub'
if($Initialize -and ![Security.Cryptography.CngKey]::Exists($name)){
    if(Test-Path $public){throw 'Pinned key already exists. Do not rotate silently.'}
    $params=[Security.Cryptography.CngKeyCreationParameters]::new()
    $params.ExportPolicy=[Security.Cryptography.CngExportPolicies]::None
    $params.KeyUsage=[Security.Cryptography.CngKeyUsages]::Signing
    $params.Parameters.Add([Security.Cryptography.CngProperty]::new('Length',[BitConverter]::GetBytes([int]3072),0))
    [Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::Rsa,$name,$params).Dispose()
}
$key=[Security.Cryptography.CngKey]::Open($name)
$rsa=[Security.Cryptography.RSACng]::new($key)
try {
    $modulus=[Convert]::ToBase64String($rsa.ExportParameters($false).Modulus)
    if($rsa.KeySize -ne 3072 -or [Convert]::ToBase64String($rsa.ExportParameters($false).Exponent) -ne 'AQAB'){throw 'Unexpected key parameters'}
    if($Initialize -and !(Test-Path $public)){[IO.File]::WriteAllText($public,$modulus)}
    if($modulus -cne (Get-Content $public -Raw).Trim()){throw 'Wrong signing key'}
    if($Initialize){"Pinned RSA $($rsa.KeySize) public key. Export policy $($key.ExportPolicy)";return}
    $version=(Get-Content VERSION -Raw).Trim()
    $zip="dist\MemoryWatch-Lite-v$version-windows-x64.zip"
    $bin='dist\Tray.exe'
    if((Get-Item $bin).VersionInfo.ProductVersion -ne $version){throw 'Rebuild release'}
    $payload="MWL1|windows-x64|$version|$((Get-FileHash $zip).Hash)|$((Get-FileHash $bin).Hash)"
    $sig=$rsa.SignData([Text.Encoding]::ASCII.GetBytes($payload),[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
    [IO.File]::WriteAllText((Join-Path $PSScriptRoot 'dist\update-v1.txt'),$payload+'|'+[Convert]::ToBase64String($sig))
}finally{$rsa.Dispose();$key.Dispose()}
