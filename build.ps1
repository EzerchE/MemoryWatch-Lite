# Build portable x64 binaries with the linker included in Rust for Windows.
param([switch]$WithProbe,[switch]$IsolatedTests,[switch]$ReplayOnly,[switch]$LiveOnly,[switch]$DiscoveryOnly)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$version=(Get-Content VERSION -Raw).Trim()
$env:MWL_VERSION=$version
$env:MWL_TITLE="MemoryWatch Lite v$version"
$toolchain = rustc --print sysroot
$lld = Join-Path $toolchain 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
if (!(Test-Path -LiteralPath $lld)) { throw 'Install stable Rust for x86_64-pc-windows-msvc.' }
[void](New-Item -ItemType Directory -Path dist -Force)
$common = @('--edition','2021','--target','x86_64-pc-windows-msvc',
    '--remap-path-prefix',"$PSScriptRoot=/src",'--remap-path-prefix',"$toolchain=/rust",
    '-C',"linker=$lld",'-C','linker-flavor=lld-link','-C','panic=abort',
    '-C','opt-level=s','-C','link-arg=/ENTRY:start','-C','link-arg=/NODEFAULTLIB',
    '-C','link-arg=/DEPENDENTLOADFLAG:0x800','-C','link-arg=/DYNAMICBASE','-C','link-arg=/NXCOMPAT','-C','link-arg=/Brepro',
    '-C','strip=symbols')
$targets = [ordered]@{ Diagnostic=''; Tray='tray'; Adaptive='adaptive'; Reclaim='adaptive,reclaim'; StopWatch='stop'; SelfTest='selftest'; SeedStateProbe='stateprobe,seed'; ReadStateProbe='stateprobe' }
if($IsolatedTests){
    $targets.Remove('Diagnostic')
    $targets['MemoryWatchLite']=''
    $targets['LauncherProbe']='tray,launcher_probe'
    $targets['SetupProbe']='tray,setup_probe'
    $targets['BackgroundProbe']='tray,bg_probe'
    $targets['HistorySeedProbe']='tray,history_probe,history_seed'
    $targets['HistoryReadProbe']='tray,history_probe'
    $targets['StallProbe']='tray,stall_probe'
    $targets['IdleProbe']='tray,idle_probe'
}
if ($WithProbe) {
    $targets['FullPoolProbe']='probe,poolbench'
    $targets['CompactPoolProbe']='probe,poolbench,treatment'
    $targets['SmallControlProbe']='probe,small'
    $targets['SmallReclaimProbe']='probe,treatment,small'
    $targets['ControlProbe']='probe'
    $targets['ReclaimProbe']='probe,treatment'
}
if($ReplayOnly){
    if(!$IsolatedTests){throw 'Replay requires -IsolatedTests'}
    $targets=[ordered]@{HintReplayProbe='tray,replay'}
}
if($DiscoveryOnly){
    if(!$IsolatedTests -or $LiveOnly){throw 'Discovery probes require isolated tests'}
    $targets=[ordered]@{BackgroundProbe='tray,bg_probe';IdleProbe='tray,idle_probe'}
}
if($LiveOnly){$targets=[ordered]@{Tray='tray';StopWatch='stop'}}
foreach ($item in $targets.GetEnumerator()) {
    $options = @()
    $out='dist'
    if($IsolatedTests){
        $options+=@('--cfg','qa')
        $out='dist\qa'
        [void](New-Item -ItemType Directory -Path $out -Force)
    }
    if ($item.Value) { foreach ($flag in $item.Value.Split(',')) { $options += @('--cfg',$flag) } }
    if ($item.Key -like "*Probe" -or $item.Key -eq "Tray") { $options += @("-A","dead_code") }
    if($item.Key -in 'Tray','SetupProbe'){
        $res=Join-Path $PSScriptRoot "$out\version.res"
        & "$PSScriptRoot\version-resource.ps1" -Version $version -OutputPath $res
        $options+=@('-C',"link-arg=$res")
    }
    rustc @common @options -o "$out\$($item.Key).exe" src\monitor.rs
    if ($LASTEXITCODE) { throw "Failed to build $($item.Key)" }
}
