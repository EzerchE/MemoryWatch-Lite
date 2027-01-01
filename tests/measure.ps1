param([int]$BrowserId)
$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class WatchCounters {
 [DllImport("kernel32.dll")] public static extern IntPtr OpenProcess(uint rights,bool inherit,int id);
 [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
 [DllImport("kernel32.dll")] public static extern bool K32GetProcessMemoryInfo(IntPtr h,[Out] ulong[] data,uint size);
}
"@
$tree=Get-CimInstance Win32_Process -Filter "ParentProcessId=$BrowserId"
$ids=@($BrowserId)+@($tree | ForEach-Object {$_.ProcessId})
$ws=0
$commit=0
foreach($item in (Get-Process -Id $ids -ErrorAction SilentlyContinue)){
    $data=[uint64[]]::new(12)
    $handle=[WatchCounters]::OpenProcess(4096,$false,$item.Id)
    if($handle -eq [IntPtr]::Zero){
        if(Get-Process -Id $item.Id -ErrorAction SilentlyContinue){throw 'Unreadable process'}
        continue
    }
    try {if(![WatchCounters]::K32GetProcessMemoryInfo($handle,$data,96)){throw 'Read failed'}}
    finally {[void][WatchCounters]::CloseHandle($handle)}
    $ws+=$data[10]
    $commit+=$data[9]
}
"private WS / commit KiB = $($ws/1KB) / $($commit/1KB)"
