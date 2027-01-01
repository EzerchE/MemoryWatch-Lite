# Ship the tray binary only. Version or purpose drift must fail packaging.
$ErrorActionPreference='Stop'
Set-Location -LiteralPath $PSScriptRoot
$version=(Get-Content VERSION -Raw).Trim()
$release="MemoryWatch-Lite-v$version-windows-x64.zip"
$exe=Get-Item -LiteralPath dist\Tray.exe
$en=Get-Content README.md -Raw
$tr=Get-Content README.tr.md -Raw
$notes=Get-Content CHANGELOG.md -Raw
foreach($text in $en,$tr){
    if(!$text.StartsWith("# MemoryWatch Lite v$version"+[char]10) -and !$text.StartsWith("# MemoryWatch Lite v$version"+[char]13)){throw 'Update README version'}
    if(!$text.Contains('https://buymeacoffee.com/ezerche') -or !$text.Contains('MemoryWatchLite.exe')){throw 'Missing release links or instructions'}
}
if(!$notes.Contains("## $version") -or $exe.VersionInfo.ProductVersion -ne $version -or !$exe.VersionInfo.FileDescription){throw 'Refresh release metadata and rebuild'}
$readme=$en+[Environment]::NewLine+'---'+[Environment]::NewLine+$tr+[Environment]::NewLine+'## License'+[Environment]::NewLine+[Environment]::NewLine+(Get-Content LICENSE -Raw)
$path=Join-Path $PSScriptRoot "dist\$release"
$file=[IO.File]::Create($path)
try{
    $zip=[IO.Compression.ZipArchive]::new($file,[IO.Compression.ZipArchiveMode]::Create)
    try{
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,$exe.FullName,'MemoryWatchLite.exe')
        $writer=[IO.StreamWriter]::new($zip.CreateEntry('README.md').Open(),[Text.UTF8Encoding]::new($false))
        try{$writer.Write($readme)}finally{$writer.Dispose()}
    }finally{$zip.Dispose()}
}finally{$file.Dispose()}
$hash=(Get-FileHash -LiteralPath $path).Hash
"$hash  $release" | Set-Content -LiteralPath dist\SHA256SUMS.txt -Encoding ascii
Get-Content -LiteralPath dist\SHA256SUMS.txt
