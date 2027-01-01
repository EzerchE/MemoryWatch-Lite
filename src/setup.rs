use super::*;
use tray::wide;
const HKCU: H = -2147483647;
const KEY: &str = if cfg!(qa) {
    r"Software"
} else {
    r"Software\Microsoft\Windows\CurrentVersion\Run"
};
const VALUE: &str = if cfg!(qa) {
    "MemoryWatchLite.Test.v11"
} else {
    "MemoryWatchLite"
};
pub const COFFEE: &str = "https://buymeacoffee.com/ezerche";
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    pub fn GetEnvironmentVariableW(name: *const u16, buf: *mut u16, len: u32) -> u32;
    fn CreateDirectoryW(p: *const u16, sec: usize) -> i32;
    fn CopyFileW(a: *const u16, b: *const u16, fail: i32) -> i32;
    fn GetFileAttributesW(p: *const u16) -> u32;
}
#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn RegGetValueW(
        h: H,
        k: *const u16,
        n: *const u16,
        flags: u32,
        t: usize,
        v: *mut u16,
        size: *mut u32,
    ) -> i32;
    fn RegSetKeyValueW(h: H, k: *const u16, n: *const u16, t: u32, v: *const u16, size: u32)
        -> i32;
    fn RegDeleteKeyValueW(h: H, k: *const u16, n: *const u16) -> i32;
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn MessageBoxW(w: H, body: *const u16, title: *const u16, flags: u32) -> i32;
}
#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn ShellExecuteW(w: H, op: usize, path: *const u16, args: usize, dir: usize, show: i32) -> H;
}
pub unsafe fn message(w: H, body: &str, ask: bool) -> bool {
    MessageBoxW(
        w,
        wide::<384>(body).as_ptr(),
        wide::<64>(env!("MWL_TITLE")).as_ptr(),
        if ask { 0x124 } else { 0x40 },
    ) == 6
}
pub unsafe fn support(w: H) {
    if ShellExecuteW(w, 0, wide::<64>(COFFEE).as_ptr(), 0, 0, 1) <= 32 {
        message(w, COFFEE, false);
    }
}
type Path = [u16; 260];
#[inline(never)]
unsafe fn paths() -> Option<(Path, Path, Path)> {
    let (mut src, mut folder, mut dst) = ([0; 260], [0; 260], [0; 260]);
    let n = GetEnvironmentVariableW(
        wide::<32>(if cfg!(qa) {
            "MWL_TEST_ROOT"
        } else {
            "LOCALAPPDATA"
        })
        .as_ptr(),
        folder.as_mut_ptr(),
        260,
    ) as usize;
    if !(3..200).contains(&n) || folder[1] != 58 || folder[2] != 92 {
        return None;
    }
    let len = GetModuleFileNameW(0, src.as_mut_ptr(), 260);
    if len == 0 || len >= 260 {
        return None;
    }
    let mut i = n;
    for c in r"\MemoryWatchLite".encode_utf16() {
        folder[i] = c;
        i += 1;
    }
    dst.copy_from_slice(&folder);
    for c in r"\MemoryWatchLite.exe".encode_utf16() {
        dst[i] = c;
        i += 1;
    }
    Some((src, folder, dst))
}
unsafe fn install(src: &Path, folder: &Path, dst: &Path) -> bool {
    if src == dst {
        return true;
    }
    if CreateDirectoryW(folder.as_ptr(), 0) == 0 && GetLastError() != 183 {
        return false;
    }
    let attrs = GetFileAttributesW(folder.as_ptr());
    attrs & 0x410 == 16 && CopyFileW(src.as_ptr(), dst.as_ptr(), 1) != 0
}
// Only manage the exact quoted path that this installer uses.
#[inline(never)]
unsafe fn startup(dst: &Path, change: Option<bool>) -> Option<bool> {
    let key = wide::<96>(KEY);
    let name = wide::<48>(VALUE);
    let n = dst.iter().position(|&v| v == 0)?;
    let mut command = [0u16; 264];
    command[0] = 34;
    command[1..n + 1].copy_from_slice(&dst[..n]);
    command[n + 1] = 34;
    let mut buf = [0u16; 264];
    let mut size = 528;
    let enabled = match RegGetValueW(
        HKCU,
        key.as_ptr(),
        name.as_ptr(),
        2,
        0,
        buf.as_mut_ptr(),
        &mut size,
    ) {
        2 => false,
        0 if buf == command && size == ((n + 3) * 2) as u32 => true,
        _ => return None,
    };
    match change {
        Some(true) if !enabled => (RegSetKeyValueW(
            HKCU,
            key.as_ptr(),
            name.as_ptr(),
            1,
            command.as_ptr(),
            ((n + 3) * 2) as u32,
        ) == 0)
            .then_some(true),
        Some(false) if enabled => {
            (RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr()) == 0).then_some(false)
        }
        _ => Some(enabled),
    }
}
#[inline(never)]
pub unsafe fn options(menu: H) {
    let Some((src, _, dst)) = paths() else {
        return;
    };
    if src == dst {
        if let Some(on) = startup(&dst, None) {
            tray::AppendMenuW(
                menu,
                if on { 8 } else { 0 },
                6,
                wide::<48>("Start at Windows sign-in").as_ptr(),
            );
        } else {
            tray::AppendMenuW(menu, 1, 0, wide::<48>("Startup entry unavailable").as_ptr());
        }
    } else {
        tray::AppendMenuW(menu, 0, 5, wide::<48>("Install for this user...").as_ptr());
    }
}
#[inline(never)]
pub unsafe fn action(w: H, item: i32) {
    let Some((src, folder, dst)) = paths() else {
        return;
    };
    if item == 5 && src != dst {
        if !message(
            w,
            r"Copy MemoryWatchLite.exe to %LOCALAPPDATA%\MemoryWatchLite for your account? No administrator access or automatic startup is required.",
            true,
        ) {
            return;
        }
        if !install(&src, &folder, &dst) {
            message(w,"Cannot install. Existing files are never overwritten. For upgrades, exit the old copy and replace its EXE manually.",false);
            return;
        }
        let yes=message(w,"Installed. Start the installed copy at Windows sign-in? This portable session will keep running until you exit.",true);
        if yes && startup(&dst, Some(true)) != Some(true) {
            message(w, "Installed, but startup could not be enabled.", false);
        }
        ShellExecuteW(w, 0, folder.as_ptr(), 0, 0, 1);
    } else if item == 6 && src == dst {
        if let Some(on) = startup(&dst, None) {
            if startup(&dst, Some(!on)) != Some(!on) {
                message(w, "Could not change the startup setting.", false);
            }
        }
    }
}
#[cfg(all(qa, setup_probe))]
#[inline(never)]
pub unsafe fn check() -> bool {
    let Some((src, folder, dst)) = paths() else {
        return false;
    };
    if startup(&dst, None) != Some(false)
        || !install(&src, &folder, &dst)
        || install(&src, &folder, &dst)
    {
        return false;
    }
    if startup(&dst, Some(true)) != Some(true) {
        return false;
    }
    let ok = startup(&dst, None) == Some(true) && startup(&src, Some(false)).is_none();
    let removed = startup(&dst, Some(false)) == Some(false);
    ok && removed && startup(&dst, None) == Some(false)
}
