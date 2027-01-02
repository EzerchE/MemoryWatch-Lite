# Private Core Temp prefix, no real producer or Windows thermal zone required.
$ErrorActionPreference='Stop'
$old=$env:MWL_CORE_TEST
$zone=$env:MWL_ZONE_TEST
$map=[IO.MemoryMappedFiles.MemoryMappedFile]::CreateNew('Local\MemoryWatchLite-QA-Core',4096)
$view=$null
$gpu=$null
$gv=$null
try {
    $view=$map.CreateViewAccessor()
    $view.Write(1536,[int]2)
    $view.Write(1540,[int]1)
    $view.Write(1544,[single]122)
    $view.Write(1548,[single]158)
    $view.Write(2684,[byte]1)
    $gpu=[IO.MemoryMappedFiles.MemoryMappedFile]::CreateNew('Local\MemoryWatchLite-QA-GPU',200204)
    $gv=$gpu.CreateViewAccessor()
    $gv.Write(0,[int]1)
    $gv.Write(8,[Environment]::TickCount)
    $row=131084
    $name=[Text.Encoding]::Unicode.GetBytes('GPU Temperature')
    $gv.WriteArray($row,$name,0,$name.Length)
    $gv.Write(($row+512),[int]67)
    $gv.Write(($row+532),[double]101.5)
    $env:MWL_CORE_TEST='1'
    $env:MWL_ZONE_TEST='2'
    $line=& "$PSScriptRoot\passive.ps1" -Seconds 21 | Where-Object {$_ -match '^switches='}
    if($line -notmatch 'sensor=0 ' -or $line -notmatch 'temp_cpu=700 temp_gpu=1015 ' -or $line -notmatch 'fallback=1 cool_matches=0 cool_applied=0 cool_pairs=0 gpu_samples=' -or $line -notmatch 'heat_limited=0 '){
        $line.Substring($line.Length-365)
        throw 'Missing CPU fallback or invalid thermal limit'
    }
    'PASS GPU-Z, Core Temp Fahrenheit conversion and CPU fallback without a Windows zone'
} finally {
    $env:MWL_CORE_TEST=$old
    $env:MWL_ZONE_TEST=$zone
    if($view){$view.Dispose()}
    if($gv){$gv.Dispose()}
    if($gpu){$gpu.Dispose()}
    $map.Dispose()
}
