# Build portable x64 binaries with the linker included in Rust for Windows.
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$toolchain = rustc --print sysroot
$lld = Join-Path $toolchain 'lib\rustlib\x86_64-pc-windows-msvc\bin\rust-lld.exe'
if (!(Test-Path -LiteralPath $lld)) { throw 'Install stable Rust for x86_64-pc-windows-msvc.' }
[void](New-Item -ItemType Directory -Path dist -Force)
$common = @('--edition','2021','--target','x86_64-pc-windows-msvc',
    '--remap-path-prefix',"$PSScriptRoot=/src",'--remap-path-prefix',"$toolchain=/rust",
    '-C',"linker=$lld",'-C','linker-flavor=lld-link','-C','panic=abort',
    '-C','opt-level=s','-C','link-arg=/ENTRY:start','-C','link-arg=/NODEFAULTLIB',
    '-C','link-arg=/DYNAMICBASE','-C','link-arg=/NXCOMPAT','-C','link-arg=/Brepro',
    '-C','strip=symbols')
$targets = [ordered]@{ MemoryWatchLite=''; Adaptive='adaptive'; StopWatch='stop'; SelfTest='selftest' }
foreach ($item in $targets.GetEnumerator()) {
    $options = @()
    if ($item.Value) { $options = @('--cfg',$item.Value) }
    rustc @common @options -o "dist\$($item.Key).exe" src\monitor.rs
    if ($LASTEXITCODE) { throw "Failed to build $($item.Key)" }
}
