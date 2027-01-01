# Encode a Win32 VERSIONINFO resource directly for rust-lld. No SDK required.
param([version]$Version,[string]$OutputPath)
$ErrorActionPreference='Stop'
$stream=[IO.MemoryStream]::new()
$w=[IO.BinaryWriter]::new($stream)
function Write-Word([int]$v){$w.Write([uint16]$v)}
function Write-Dword([long]$v){$w.Write([uint32]$v)}
function Align-Block {while($stream.Position%4){$w.Write([byte]0)}}
function Write-Wide([string]$s){$w.Write([Text.Encoding]::Unicode.GetBytes($s));Write-Word 0}
function Start-Block([string]$name,[int]$length,[int]$kind){
    Align-Block
    $stream.Position
    Write-Word 0
    Write-Word $length
    Write-Word $kind
    Write-Wide $name
    Align-Block
}
function End-Block([long]$offset){
    $end=$stream.Position
    $stream.Position=$offset
    Write-Word ($end-$offset)
    $stream.Position=$end
}
foreach($type in 0,16){
    Write-Dword 0
    Write-Dword 32
    Write-Word 65535
    Write-Word $type
    Write-Word 65535
    Write-Word ([int]($type -ne 0))
    Write-Dword 0
    Write-Word ($type*3)
    Write-Word (1033*[int]($type -ne 0))
    Write-Dword 0
    Write-Dword 0
}
$root=Start-Block 'VS_VERSION_INFO' 52 0
Write-Dword 4277077181
Write-Dword 65536
foreach($i in 1,2){
    Write-Dword ($Version.Major*65536+$Version.Minor)
    Write-Dword ($Version.Build*65536)
}
foreach($value in 63,0,262148,1,0,0,0){Write-Dword $value}
$strings=Start-Block 'StringFileInfo' 0 1
$table=Start-Block '040904B0' 0 1
$values=[ordered]@{
    ProductName='MemoryWatch Lite'
    FileDescription='Adaptive Windows performance assistant'
    FileVersion="$Version"
    ProductVersion="$Version"
    OriginalFilename='MemoryWatchLite.exe'
    CompanyName='MemoryWatch Lite contributors'
    Comments='Learned CPU alerts and signed GitHub updates | https://buymeacoffee.com/ezerche'
    LegalCopyright='Copyright MemoryWatch Lite contributors. Noncommercial use.'
}
foreach($pair in $values.GetEnumerator()){
    $block=Start-Block $pair.Key ($pair.Value.Length+1) 1
    Write-Wide $pair.Value
    End-Block $block
}
End-Block $table
End-Block $strings
$vars=Start-Block 'VarFileInfo' 0 1
$translation=Start-Block 'Translation' 4 0
Write-Word 1033
Write-Word 1200
End-Block $translation
End-Block $vars
End-Block $root
$size=$stream.Position-64
Align-Block
$stream.Position=32
Write-Dword $size
[IO.File]::WriteAllBytes($OutputPath,$stream.ToArray())
$w.Dispose()
