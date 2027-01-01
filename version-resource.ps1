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
    Comments='Adaptive Windows performance with automatic AC and battery balancing and bilingual controls | https://buymeacoffee.com/ezerche'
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
# Entry dialog (RT_DIALOG 101). Stored as a resource, no UI toolkit.
$stream.Position=$stream.Length
$header=$stream.Position
Write-Dword 0
Write-Dword 32
foreach($v in 65535,5,65535,101){Write-Word $v}
Write-Dword 0
Write-Word 48
Write-Word 1033
Write-Dword 0
Write-Dword 0
$start=$stream.Position
Write-Dword 0x80C808C0L
Write-Dword 0
foreach($v in 8,0,0,246,120,0,0){Write-Word $v}
Write-Wide "MemoryWatch Lite  $Version"
Write-Word 9
Write-Wide 'Segoe UI'
function Write-Control($id,$class,$bits,$x,$y,$width,$height,$title){
    Align-Block
    Write-Dword (0x50000000 -bor $bits)
    Write-Dword 0
    foreach($v in $x,$y,$width,$height,$id,65535,$class){Write-Word $v}
    Write-Wide $title
    Write-Word 0
}
Write-Control 100 130 0 12 9 224 12 'How would you like to run MemoryWatch Lite?'
Write-Control 10 128 65545 12 27 220 12 'Portable'
Write-Control 101 130 0 24 40 213 12 'Run here without installing or changing startup.'
Write-Control 11 128 65545 12 55 220 12 'Install for this user'
Write-Control 12 128 65539 24 70 208 12 'Start at sign-in with automatic updates'
Write-Control 13 128 65536 12 94 85 17 "Language"
Write-Control 1 128 65537 116 94 56 17 'Continue'
Write-Control 2 128 65536 178 94 56 17 'Cancel'
$length=$stream.Position-$start
Align-Block
$stream.Position=$header
Write-Dword $length
[IO.File]::WriteAllBytes($OutputPath,$stream.ToArray())
$w.Dispose()
