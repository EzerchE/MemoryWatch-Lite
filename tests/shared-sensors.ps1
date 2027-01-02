# Private named mapping, never touch a real sensor provider.
$ErrorActionPreference='Stop'
$name='Local\MemoryWatchLite-QA-SM2'
$map=[IO.MemoryMappedFiles.MemoryMappedFile]::CreateNew($name,4096)
$view=$null
$old=$env:MWL_SM_TEST
try {
    $view=$map.CreateViewAccessor()
    function Write-Label([long]$offset,[string]$value){
        $bytes=[Text.Encoding]::ASCII.GetBytes($value)
        $view.WriteArray($offset,$bytes,0,$bytes.Length)
    }
    Write-Label 0 'SiWH'
    $view.Write(4,[int]2)
    $view.Write(12,[DateTimeOffset]::UtcNow.ToUnixTimeSeconds())
    $view.Write(20,[int]48)
    $view.Write(24,[int]392)
    $view.Write(28,[int]4)
    $view.Write(32,[int]1616)
    $view.Write(36,[int]460)
    $view.Write(40,[int]4)
    $labels=@('CPU [#0]','GPU [#0]','NVMe','Motherboard')
    for($i=0;$i -lt 4;$i++){
        Write-Label (56+392*$i) $labels[$i]
        $r=1616+460*$i
        $view.Write($r,[int]1)
        $view.Write(($r+4),[int]$i)
        Write-Label ($r+12) $labels[$i]
        Write-Label ($r+268) 'C'
        $view.Write(($r+284),[double](91.5+$i))
    }
    $env:MWL_SM_TEST='1'
    $result=& "$PSScriptRoot\passive.ps1" -Seconds 10 | Where-Object {$_ -match '^switches='}
    if($result -notmatch 'temp_cpu=915 temp_gpu=925 temp_ssd=935 temp_board=945 hwinfo=[1-9]'){
        throw 'SM2 fixture missing or unexpected source'
    }
    'PASS private SM2 mapping with extended strides, four component groups'
} finally {
    $env:MWL_SM_TEST=$old
    if($view){$view.Dispose()}
    $map.Dispose()
}
