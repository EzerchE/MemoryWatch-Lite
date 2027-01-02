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
    pub fn RegGetValueW(
        h: H,
        k: *const u16,
        n: *const u16,
        flags: u32,
        t: usize,
        v: *mut u16,
        size: *mut u32,
    ) -> i32;
    pub fn RegSetKeyValueW(
        h: H,
        k: *const u16,
        n: *const u16,
        t: u32,
        v: *const u16,
        size: u32,
    ) -> i32;
    pub fn RegDeleteKeyValueW(h: H, k: *const u16, n: *const u16) -> i32;
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn MessageBoxExW(w: H, body: *const u16, title: *const u16, flags: u32, lang: u16) -> i32;
}
#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    pub fn ShellExecuteW(
        w: H,
        op: usize,
        path: *const u16,
        args: usize,
        dir: usize,
        show: i32,
    ) -> H;
}
#[inline(never)]
pub unsafe fn MessageBoxW(w: H, body: *const u16, title: *const u16, flags: u32) -> i32 {
    let result = MessageBoxExW(w, body, title, flags, loc!(1033, 1055));
    if result == 0 {
        MessageBoxExW(w, body, title, flags, 0)
    } else {
        result
    }
}
pub unsafe fn message(w: H, body: &str, ask: bool) -> bool {
    MessageBoxW(
        w,
        wide::<768>(body).as_ptr(),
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
    for c in r"\MemoryWatchLite Desktop".encode_utf16() {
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
    manage(dst, change, false)
}
// Read only our own exact command. Preserve foreign entries and explicit opt-out.
const AUTO: &str = " --signin";
const LOCAL: &str = " --offline";
#[inline(never)]
unsafe fn mode(dst: &Path, write: Option<&str>) -> Option<u8> {
    let key = wide::<96>(KEY);
    let name = wide::<48>(VALUE);
    let n = dst.iter().position(|&v| v == 0)?;
    let mut cmd = [0u16; 280];
    cmd[0] = 34;
    cmd[1..n + 1].copy_from_slice(&dst[..n]);
    cmd[n + 1] = 34;
    let mut buf = [0u16; 280];
    let mut size = 560;
    let result = RegGetValueW(
        HKCU,
        key.as_ptr(),
        name.as_ptr(),
        2,
        0,
        buf.as_mut_ptr(),
        &mut size,
    );
    let mut state = match result {
        2 => 0,
        0 if buf == cmd && size == (n + 3) as u32 * 2 => 1,
        0 if size as usize == 2 * (n + 3 + AUTO.len())
            && buf[..n + 2] == cmd[..n + 2]
            && eq(&buf[n + 2..n + 2 + AUTO.len()], AUTO)
            && buf[n + 2 + AUTO.len()] == 0 =>
        {
            2
        }
        0 if size as usize == 2 * (n + 3 + LOCAL.len())
            && buf[..n + 2] == cmd[..n + 2]
            && eq(&buf[n + 2..n + 2 + LOCAL.len()], LOCAL)
            && buf[n + 2 + LOCAL.len()] == 0 =>
        {
            3
        }
        0 if write == Some("migrate")
            && legacy(dst, &buf[..264])
            && buf[264..].iter().all(|&v| v == 0) =>
        {
            0
        }
        _ => return None,
    };
    if let Some(option) = write {
        if option == "remove" {
            if state != 0 && RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr()) != 0 {
                return None;
            }
            return Some(0);
        }
        let suffix = match option {
            "enable" | "migrate" if state == 0 => AUTO,
            "upgrade" if state == 1 => AUTO,
            "toggle" if state == 2 => LOCAL,
            "toggle" if state == 3 => AUTO,
            _ => return Some(state),
        };
        for (i, v) in suffix.encode_utf16().enumerate() {
            cmd[n + 2 + i] = v;
        }
        if RegSetKeyValueW(
            HKCU,
            key.as_ptr(),
            name.as_ptr(),
            1,
            cmd.as_ptr(),
            ((n + 3 + suffix.len()) * 2) as u32,
        ) != 0
        {
            return None;
        }
        state = if suffix == AUTO { 2 } else { 3 };
    }
    Some(state)
}
unsafe fn manage(dst: &Path, change: Option<bool>, migrate: bool) -> Option<bool> {
    mode(
        dst,
        match change {
            Some(false) => Some("remove"),
            Some(true) if migrate => Some("migrate"),
            Some(true) => Some("enable"),
            None => None,
        },
    )
    .map(|v| v != 0)
}
#[inline(never)]
pub unsafe fn sign_in_launch() -> bool {
    let p = GetCommandLineW();
    let cmd = core::slice::from_raw_parts(p, lstrlenW(p) as usize);
    ends(cmd, AUTO) || ends(cmd, LOCAL)
}
#[inline(never)]
pub unsafe fn automatic(upgrade: bool) -> bool {
    if cfg!(qa) {
        return false;
    }
    let Some((src, _, dst)) = paths() else {
        return false;
    };
    if src != dst || mode(&dst, if upgrade { Some("upgrade") } else { None }) != Some(2) {
        return false;
    }
    let p = GetCommandLineW();
    ends(core::slice::from_raw_parts(p, lstrlenW(p) as usize), AUTO)
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn DialogBoxParamW(
        instance: H,
        template: usize,
        parent: H,
        cb: unsafe extern "system" fn(H, u32, usize, H) -> H,
        param: H,
    ) -> H;
    fn EndDialog(w: H, result: H) -> i32;
    fn CheckRadioButton(w: H, first: i32, last: i32, selected: i32) -> i32;
    fn IsDlgButtonChecked(w: H, id: i32) -> u32;
    fn GetDlgItem(w: H, id: i32) -> H;
    fn SetDlgItemTextW(w: H, id: i32, text: *const u16) -> i32;
    fn EnableWindow(w: H, enable: i32) -> i32;
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleW(name: usize) -> H;
    fn GetCommandLineW() -> *const u16;
    fn lstrlenW(s: *const u16) -> i32;
}
unsafe fn translate_dialog(w: H) {
    for (id, label) in [
        (
            100,
            loc!(
                "How would you like to run MemoryWatch Lite?",
                "MemoryWatch Lite nasıl çalışsın?"
            ),
        ),
        (10, loc!("Portable", "Taşınabilir")),
        (
            101,
            loc!(
                "Run here without installing or changing startup.",
                "Kurulum yapmadan, başlangıcı değiştirmeden çalıştır."
            ),
        ),
        (11, loc!("Install for this user", "Bu kullanıcı için kur")),
        (
            12,
            loc!(
                "Start at sign-in with automatic updates",
                "Oturum açılınca başlat ve otomatik güncelle"
            ),
        ),
        (13, loc!("Türkçe", "English")),
        (1, loc!("Continue", "Devam")),
        (2, loc!("Cancel", "İptal")),
    ] {
        SetDlgItemTextW(w, id, wide::<96>(label).as_ptr());
    }
}
unsafe extern "system" fn dialog(w: H, msg: u32, a: usize, b: H) -> H {
    if msg == 0x110 {
        translate_dialog(w);
        CheckRadioButton(w, 10, 11, 10);
        EnableWindow(GetDlgItem(w, 12), 0);
        #[cfg(qa)]
        if b == 101 {
            #[link(name = "user32", kind = "raw-dylib")]
            extern "system" {
                fn GetDlgItemTextW(w: H, id: i32, buf: *mut u16, n: i32) -> u32;
            }
            let mut ok = true;
            for tr in [true, false] {
                dialog(w, 0x111, 13, 0);
                let mut text = [0; 32];
                GetDlgItemTextW(w, 10, text.as_mut_ptr(), 32);
                ok &= text == wide::<32>(if tr { "Taşınabilir" } else { "Portable" });
            }
            let ok = ok
                && (1..=2).chain(10..=13).all(|i| GetDlgItem(w, i) != 0)
                && IsDlgButtonChecked(w, 10) == 1;
            EndDialog(w, if ok { 42 } else { 0 });
        }
        let _ = b;
        return 1;
    }
    if msg == 0x10 {
        EndDialog(w, 0);
        return 1;
    }
    if msg != 0x111 {
        return 0;
    }
    match a & 65535 {
        13 => {
            ui::toggle();
            translate_dialog(w);
        }
        i @ (10 | 11) => {
            CheckRadioButton(w, 10, 11, i as i32);
            EnableWindow(GetDlgItem(w, 12), (i == 11) as i32);
        }
        1 => {
            EndDialog(
                w,
                if IsDlgButtonChecked(w, 11) == 1 {
                    2 + IsDlgButtonChecked(w, 12) as H
                } else {
                    1
                },
            );
        }
        2 => {
            EndDialog(w, 0);
        }
        _ => return 0,
    }
    1
}
unsafe fn select_mode(test: H) -> H {
    DialogBoxParamW(GetModuleHandleW(0), 101, 0, dialog, test)
}
fn legacy(dst: &Path, command: &[u16]) -> bool {
    let Some(n) = dst.iter().position(|&c| c == 0) else {
        return false;
    };
    let suffix = r"\MemoryWatchLite Desktop\MemoryWatchLite.exe";
    if !ends(&dst[..n], suffix) {
        return false;
    }
    let prefix = &dst[..n - suffix.len()];
    [
        r"\MemoryWatchLite\Live\Tray.exe",
        r"\MemoryWatchLite\MemoryWatchLite.exe",
    ]
    .iter()
    .any(|tail| {
        let len = prefix.len() + tail.len() + 2;
        command[0] == 34
            && command[1..1 + prefix.len()] == *prefix
            && ends(&command[..len - 1], tail)
            && command[len - 1] == 34
            && command[len..].iter().all(|&v| v == 0)
    })
}
unsafe fn enable(w: H, dst: &Path) {
    if startup(dst,None).is_none() && message(w,loc!("Replace the sign-in entry only if it points to a recognized older MemoryWatch Lite copy? This leaves the old files intact.","Başlangıç kaydı yalnızca tanınan eski bir MemoryWatch Lite sürümünü gösteriyorsa değiştirilsin mi? Eski dosyalar korunur."),true) && manage(dst,Some(true),true)==Some(true){return;}
    if startup(dst, Some(true)) != Some(true) {
        message(w,loc!("Startup is already managed by another entry or Windows blocked the change. Check Startup apps. No other entry was overwritten.","Başlangıcı başka bir kayıt yönetiyor veya Windows değişikliği engelledi. Başlangıç uygulamalarını kontrol edin. Diğer kayıtlar korunuyor."),false);
    }
}
#[inline(never)]
pub unsafe fn first_run() -> i32 {
    let p = GetCommandLineW();
    if ends(
        core::slice::from_raw_parts(p, lstrlenW(p) as usize),
        " --resume",
    ) {
        return 1;
    }
    let paths = paths();
    if paths.as_ref().is_some_and(|(src, _, dst)| src == dst) {
        return 1;
    }
    loop {
        match select_mode(0) {
            0 => return 0,
            1 => return 1,
            i @ (2 | 3) => {
                if let Some((src, folder, dst)) = &paths {
                    if install(src, folder, dst) {
                        if i == 3 {
                            enable(0, dst);
                        }
                        return 2;
                    }
                }
                message(0,loc!("Installation unavailable or a copy already exists. Open the installed copy or choose Portable. No file was overwritten.","Kurulum yapılamadı veya bir kopya zaten var. Kurulu sürümü açın ya da Taşınabilir seçeneğini kullanın. Mevcut dosyalar korundu."),false);
            }
            _ => {
                return message(
                    0,
                    loc!(
                        "Setup dialog unavailable. Run portable instead?",
                        "Kurulum penceresi açılamadı. Taşınabilir olarak çalıştırılsın mı?"
                    ),
                    true,
                ) as i32;
            }
        }
    }
}
#[inline(never)]
pub unsafe fn start_installed() -> u32 {
    if let Some((_, folder, dst)) = paths() {
        if ShellExecuteW(0, 0, dst.as_ptr(), 0, folder.as_ptr() as usize, 1) > 32 {
            return 0;
        }
    }
    message(
        0,
        loc!(
            "Could not launch the installed copy. Please open it from LocalAppData.",
            "Kurulu kopya başlatılamadı. LocalAppData klasöründen açın."
        ),
        false,
    );
    48
}
#[inline(never)]
pub unsafe fn options(menu: H) {
    let Some((src, _, dst)) = paths() else {
        tray::AppendMenuW(
            menu,
            1,
            0,
            wide::<64>(loc!(
                "Start at sign-in unavailable",
                "Başlangıç ayarı kullanılamıyor"
            ))
            .as_ptr(),
        );
        return;
    };
    if src == dst {
        if let Some(on) = startup(&dst, None) {
            tray::AppendMenuW(
                menu,
                if on { 8 } else { 0 },
                6,
                wide::<48>(loc!(
                    "Start at Windows sign-in",
                    "Oturum açıldığında başlat"
                ))
                .as_ptr(),
            );
            if on {
                tray::AppendMenuW(
                    menu,
                    if mode(&dst, None) == Some(2) { 8 } else { 0 },
                    17,
                    wide::<48>(loc!(
                        "Auto-update at sign-in",
                        "Oturum açıldığında otomatik güncelle"
                    ))
                    .as_ptr(),
                );
            }
        } else {
            tray::AppendMenuW(
                menu,
                0,
                13,
                wide::<48>(loc!("Startup conflict...", "Başlangıç kaydı çakışması...")).as_ptr(),
            );
        }
    } else {
        tray::AppendMenuW(
            menu,
            0,
            5,
            wide::<48>(loc!("Install for this user...", "Bu kullanıcı için kur...")).as_ptr(),
        );
        tray::AppendMenuW(
            menu,
            0,
            14,
            wide::<64>(loc!(
                "Install and start at sign-in...",
                "Kur ve oturum açıldığında başlat..."
            ))
            .as_ptr(),
        );
    }
}
#[inline(never)]
pub unsafe fn action(w: H, item: i32) -> bool {
    let Some((src, folder, dst)) = paths() else {
        return false;
    };
    if (item == 5 || item == 14) && src != dst {
        if !message(
            w,
            if item == 5 {
                loc!(
                    "Install for this user and switch to the installed copy?",
                    "Bu kullanıcı için kurup kurulu kopyaya geçilsin mi?"
                )
            } else {
                loc!(
                    "Install, start at Windows sign-in and switch to the installed copy?",
                    "Kurulsun, oturum açıldığında başlatılsın ve kurulu kopyaya geçilsin mi?"
                )
            },
            true,
        ) {
            return false;
        }
        if !install(&src, &folder, &dst) {
            message(
                w,
                loc!(
                    "Cannot install. Existing files are never overwritten.",
                    "Kurulum yapılamadı. Mevcut dosyaların üzerine yazılmaz."
                ),
                false,
            );
            return false;
        }
        if item == 14 {
            enable(w, &dst);
        }
        return true;
    } else if item == 17 && src == dst {
        if !matches!(mode(&dst, Some("toggle")), Some(2 | 3)) {
            message(
                w,
                loc!(
                    "Could not change update preference.",
                    "Güncelleme tercihi değiştirilemedi."
                ),
                false,
            );
        }
    } else if item == 6 && src == dst {
        if let Some(on) = startup(&dst, None) {
            if startup(&dst, Some(!on)) != Some(!on) {
                message(
                    w,
                    loc!(
                        "Could not change startup.",
                        "Başlangıç ayarı değiştirilemedi."
                    ),
                    false,
                );
            }
        }
    } else if item == 13 {
        enable(w, &dst);
    }
    false
}
#[cfg(all(qa, setup_probe))]
#[inline(never)]
pub unsafe fn check() -> bool {
    let Some((src, folder, dst)) = paths() else {
        return false;
    };
    if prefs(None) != Some(0) {
        return false;
    }
    let ok = history::test_trim()
        && background::Target::test_settings()
        && prefs(Some(0x80000021)) == Some(0x80000021)
        && prefs(None) == Some(0x80000021);
    let deleted = RegDeleteKeyValueW(
        HKCU,
        wide::<32>("Software").as_ptr(),
        wide::<64>("MemoryWatchLite.Test.Background.v1").as_ptr(),
    ) == 0;
    if !ok || !deleted || prefs(None) != Some(0) {
        return false;
    }
    let sample = wide::<260>(r"D:\Test\MemoryWatchLite Desktop\MemoryWatchLite.exe");
    if !legacy(
        &sample,
        &wide::<264>(r#""D:\Test\MemoryWatchLite\Live\Tray.exe""#),
    ) || legacy(
        &sample,
        &wide::<264>(r#""D:\Other\MemoryWatchLite\Live\Tray.exe""#),
    ) || !tray::test_menu()
        || select_mode(101) != 42
        || startup(&dst, None) != Some(false)
        || !install(&src, &folder, &dst)
        || install(&src, &folder, &dst)
    {
        return false;
    }
    let mut previous = [0u16; 264];
    let n = dst.iter().position(|&v| v == 0).unwrap();
    previous[0] = 34;
    previous[1..n + 1].copy_from_slice(&dst[..n]);
    previous[n + 1] = 34;
    if RegSetKeyValueW(
        HKCU,
        wide::<96>(KEY).as_ptr(),
        wide::<48>(VALUE).as_ptr(),
        1,
        previous.as_ptr(),
        ((n + 3) * 2) as u32,
    ) != 0
        || mode(&dst, None) != Some(1)
        || mode(&dst, Some("upgrade")) != Some(2)
    {
        return false;
    }
    if startup(&dst, Some(true)) != Some(true) {
        return false;
    }
    let ok = startup(&dst, None) == Some(true)
        && startup(&src, Some(false)).is_none()
        && mode(&dst, None) == Some(2)
        && mode(&dst, Some("toggle")) == Some(3)
        && mode(&dst, Some("upgrade")) == Some(3)
        && mode(&dst, Some("toggle")) == Some(2)
        && mode(&dst, None) == Some(2);
    let removed = startup(&dst, Some(false)) == Some(false);
    ok && removed && startup(&dst, None) == Some(false)
}

#[inline(never)]
pub unsafe fn license(w: H) {
    static mut TEXT: [u16; 4096] = [0; 4096];
    let ptr = core::ptr::addr_of_mut!(TEXT).cast::<u16>();
    for (i, c) in loc!(
        include_str!("../LICENSE"),
        include_str!("../LICENSE.tr.txt")
    )
    .encode_utf16()
    .take(4095)
    .enumerate()
    {
        *ptr.add(i) = c;
    }
    *ptr.add(
        loc!(
            include_str!("../LICENSE"),
            include_str!("../LICENSE.tr.txt")
        )
        .encode_utf16()
        .count()
        .min(4095),
    ) = 0;
    MessageBoxW(
        w,
        ptr,
        wide::<48>(loc!(
            "Noncommercial license",
            "Ticari olmayan kullanım lisansı"
        ))
        .as_ptr(),
        0x40,
    );
}

// Store only a versioned bit mask. Never persist window handles, PIDs or names.
pub unsafe fn prefs(change: Option<u32>) -> Option<u32> {
    setting(change, "BackgroundV1", "MemoryWatchLite.Test.Background.v1")
}
pub unsafe fn language(change: Option<u32>) -> Option<u32> {
    if cfg!(qa) {
        return Some(change.unwrap_or(1));
    }
    setting(change, "LanguageV1", "MemoryWatchLite.Test.Language")
}
unsafe fn setting(change: Option<u32>, key: &str, fixture: &str) -> Option<u32> {
    let path = wide::<64>(if cfg!(qa) {
        r"Software"
    } else {
        r"Software\MemoryWatchLite"
    });
    let value = wide::<64>(if cfg!(qa) { fixture } else { key });
    if let Some(mask) = change {
        if RegSetKeyValueW(
            HKCU,
            path.as_ptr(),
            value.as_ptr(),
            4,
            (&mask as *const u32).cast(),
            4,
        ) != 0
        {
            return None;
        }
    }
    let mut saved = 0u32;
    let mut len = 4;
    match RegGetValueW(
        HKCU,
        path.as_ptr(),
        value.as_ptr(),
        16,
        0,
        (&mut saved as *mut u32).cast(),
        &mut len,
    ) {
        2 if change.is_none() => Some(0),
        0 if len == 4 => Some(saved),
        _ => None,
    }
}
