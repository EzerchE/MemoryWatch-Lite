param([switch]$Long,[string]$Sdk="$HOME\.nuget\packages\microsoft.web.webview2\1.0.4443.33")
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
$dest=New-Item -ItemType Directory -Path ("dist\wv-"+[guid]::NewGuid().ToString("N"))
$refs=@("$Sdk\lib\net462\Microsoft.Web.WebView2.Core.dll","$Sdk\lib\net462\Microsoft.Web.WebView2.WinForms.dll")
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /platform:x64 "/out:$dest\ViewProbe.exe" "/reference:$($refs[0])" "/reference:$($refs[1])" tests\ViewProbe.cs webview2\ReloadableView.cs
if($LASTEXITCODE){throw 'compile failed'}
$jobs=foreach($mode in 'control','release'){
    $d=New-Item -ItemType Directory -Path "$dest\$mode"
    Copy-Item -LiteralPath ($refs+@("$Sdk\runtimes\win-x64\native\WebView2Loader.dll","$dest\ViewProbe.exe")) -Destination $d
    $options=@($mode)
    if($Long){$options+='long'}
    $p=Start-Process "$d\ViewProbe.exe" -ArgumentList $options -WindowStyle Hidden -PassThru -RedirectStandardOutput "$d\result.txt" -RedirectStandardError "$d\error.txt"
    [pscustomobject]@{Process=$p;Folder=$d}
}
foreach($j in $jobs){
    if(!$j.Process.WaitForExit(360000)){throw 'WebView timeout'}
    $j.Folder.Name
    Get-Content "$($j.Folder)\result.txt"
    if($j.Process.ExitCode){Get-Content "$($j.Folder)\error.txt";throw 'WebView probe failed'}
}
