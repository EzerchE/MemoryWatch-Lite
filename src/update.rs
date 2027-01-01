//! Keep the managed downloader out of the resident process. The command is
//! compiled from this repository, a numeric PID, version and public modulus.
use super::*;
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetSystemDirectoryW(p: *mut u16, len: u32) -> u32;
    fn CreateProcessW(
        app: *const u16,
        cmd: *mut u16,
        pa: H,
        ta: H,
        inherit: i32,
        flags: u32,
        env: H,
        cwd: *const u16,
        si: *mut u64,
        pi: *mut H,
    ) -> i32;
}
pub unsafe fn ready() -> H {
    let mut bytes = [0; 64];
    let mut t = Text {
        buf: &mut bytes,
        len: 0,
    };
    let _ = write!(t, r"Local\MWL.Ready.{}", GetCurrentProcessId());
    let name = tray::wide::<64>(core::str::from_utf8(&t.buf[..t.len]).unwrap());
    CreateEventW(0, 0, 0, name.as_ptr())
}
#[inline(never)]
pub unsafe fn launch(silent: bool) -> bool {
    let mut sys = [0u16; 300];
    let n = GetSystemDirectoryW(sys.as_mut_ptr(), 300) as usize;
    if n == 0 || n > 220 {
        return false;
    }
    let mut exe = sys;
    for (i, c) in r"\WindowsPowerShell\v1.0\powershell.exe"
        .encode_utf16()
        .enumerate()
    {
        exe[n + i] = c;
    }
    let mut bytes = [0; 40];
    let mut pid = Text {
        buf: &mut bytes,
        len: 0,
    };
    let _ = write!(pid, "{}", GetCurrentProcessId());
    let script = include_str!("update.ps1");
    let pin = include_str!("../release.pub").trim();
    let version = env!("MWL_VERSION");
    if script.contains('"')
        || !version.bytes().all(|c| c.is_ascii_digit() || c == b'.')
        || pin.len() != 512
        || !pin
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"+/".contains(&c))
    {
        return false;
    }
    let parts = [
        r#"powershell.exe -NoLogo -NoProfile -NonInteractive -Command ""#,
        script,
        "\ntry { $result=Invoke-Release ",
        core::str::from_utf8(&pid.buf[..pid.len]).unwrap(),
        " '",
        pin,
        "' '",
        version,
        if silent {
            "' } catch { exit 1 }"
        } else {
            r#"' } catch { $result='Update failed or startup was not confirmed. Check your connection, permissions and any .bak file beside the EXE.' }
if($result){Add-Type -AssemblyName System.Windows.Forms;[void][Windows.Forms.MessageBox]::Show($result,'MemoryWatch Lite')}"#
        },
        "\"",
    ];
    #[cfg(qa)]
    let parts = [
        parts[0],
        script,
        "\nfunction Invoke-Release($ownerId,$pin,$version){if($ownerId -le 0 -or $pin.Length -ne 512){exit 22}}\n",
        parts[2],parts[3],parts[4],parts[5],parts[6],parts[7],parts[8],parts[9],
    ];
    if parts.iter().map(|p| p.len()).sum::<usize>() >= 32760 {
        return false;
    }
    let base = pool_alloc(0, 65536, 0x3000, 4);
    if base.is_null() {
        return false;
    }
    let cmd = base.cast::<u16>();
    for (i, c) in parts.iter().flat_map(|p| p.encode_utf16()).enumerate() {
        *cmd.add(i) = c;
    }
    let mut si = [0u64; 13];
    si[0] = 104;
    let mut pi = [0isize; 3];
    let ok = CreateProcessW(
        exe.as_ptr(),
        cmd,
        0,
        0,
        0,
        0x08000000,
        0,
        sys.as_ptr(),
        si.as_mut_ptr(),
        pi.as_mut_ptr(),
    ) != 0;
    VirtualFree(base as usize, 0, 0x8000);
    if !ok {
        return false;
    }
    CloseHandle(pi[1]);
    #[cfg(qa)]
    let ok = {
        #[link(name = "kernel32", kind = "raw-dylib")]
        extern "system" {
            fn GetExitCodeProcess(h: H, result: *mut u32) -> i32;
        }
        let mut code = 99;
        WaitForSingleObject(pi[0], 15000) == 0
            && GetExitCodeProcess(pi[0], &mut code) != 0
            && code == 0
    };
    CloseHandle(pi[0]);
    ok
}
