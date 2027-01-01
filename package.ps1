# Ship the tray binary only. Version or purpose drift must fail packaging.
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$version=(Get-Content VERSION -Raw).Trim()
$release='MemoryWatchLite.exe'
$exe=Get-Item -LiteralPath dist\Tray.exe
$en=Get-Content README.md -Raw
$tr=Get-Content README.tr.md -Raw
$notes=Get-Content CHANGELOG.md -Raw
foreach($text in $en,$tr){
    if(!$text.StartsWith("# MemoryWatch Lite v$version"+[char]10) -and !$text.StartsWith("# MemoryWatch Lite v$version"+[char]13)){throw 'Update README version'}
    if(!$text.Contains('https://buymeacoffee.com/ezerche') -or !$text.Contains('MemoryWatchLite.exe')){throw 'Missing release links or instructions'}
}
if(!$notes.Contains("## $version") -or $exe.VersionInfo.ProductVersion -ne $version -or !$exe.VersionInfo.FileDescription){throw 'Refresh release metadata and rebuild'}
$path=Join-Path $PSScriptRoot "dist\$release"
Copy-Item -LiteralPath $exe.FullName -Destination $path -Force
if((Get-FileHash $path).Hash -ne (Get-FileHash $exe.FullName).Hash){throw 'Binary mismatch'}
$hash=(Get-FileHash -LiteralPath $path).Hash
"$hash  $release" | Set-Content -LiteralPath dist\SHA256SUMS.txt -Encoding ascii
Get-Content -LiteralPath dist\SHA256SUMS.txt
