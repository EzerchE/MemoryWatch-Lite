# Run from PowerShell 7 on Windows. External sampler only, no files or process changes.
param([Parameter(Mandatory)][int]$MonitorId,[ValidateRange(10,3600)][int]$Seconds=300,
      [ValidateRange(1,60)][int]$Interval=15,[switch]$IncludeChrome)
$ErrorActionPreference='Stop'
if(!('LiveMetrics' -as [type])){
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class LiveMetrics {
 [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint rights,bool inherit,int id);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
 [DllImport("kernel32.dll")] static extern bool K32GetProcessMemoryInfo(IntPtr h,[Out] ulong[] data,uint size);
 [DllImport("kernel32.dll")] static extern bool GetProcessIoCounters(IntPtr h,[Out] ulong[] io);
 public static ulong[] Read(int id) {
  IntPtr h=OpenProcess(4096,false,id);
  if(h==IntPtr.Zero) return null;
  try {
   ulong[] mem=new ulong[12], io=new ulong[6];
   if(!K32GetProcessMemoryInfo(h,mem,96) || !GetProcessIoCounters(h,io)) return null;
   return new ulong[]{mem[10]/1024,mem[9]/1024,io[3],io[4]};
  } finally {CloseHandle(h);}
 }
}
"@
}
$monitor=Get-Process -Id $MonitorId
if($monitor.ProcessName -notin 'Tray','Live','MemoryWatchLite','HintReplayProbe'){throw 'Choose a running monitor.'}
$session=$monitor.SessionId
$watch=[Diagnostics.Stopwatch]::StartNew()
$next=0
$samples=while($true){
    $delay=$next*1000-$watch.ElapsedMilliseconds
    if($delay -gt 0){Start-Sleep -Milliseconds $delay}
    $monitor.Refresh()
    if($monitor.HasExited){throw 'Monitor stopped'}
    $m=[LiveMetrics]::Read($MonitorId)
    if(!$m){throw 'Monitor unavailable'}
    $ws=0L
    $commit=0L
    $miss=0
    $count=0
    if($IncludeChrome){
        foreach($browser in Get-Process -Name chrome -ErrorAction SilentlyContinue){
            if($browser.SessionId -ne $session){continue}
            $count++
            $b=[LiveMetrics]::Read($browser.Id)
            if(!$b){$miss++;continue}
            $ws+=$b[0]
            $commit+=$b[1]
        }
    }
    [pscustomobject]@{Seconds=$next;WSKiB=$m[0];CommitKiB=$m[1];CpuMs=$monitor.TotalProcessorTime.TotalMilliseconds;
        ReadBytes=$m[2];WriteBytes=$m[3];ChromeCount=$count;Unreadable=$miss;ChromeWSKiB=$ws;ChromeCommitKiB=$commit}
    if($next -ge $Seconds){break}
    $next=[math]::Min($Seconds,$next+$Interval)
}
$samples | ConvertTo-Csv
"CPU ms = $($samples[-1].CpuMs-$samples[0].CpuMs), read bytes = $($samples[-1].ReadBytes-$samples[0].ReadBytes), write bytes = $($samples[-1].WriteBytes-$samples[0].WriteBytes)"
"Mean private WS KiB = $(($samples | Measure-Object WSKiB -Average).Average)"
