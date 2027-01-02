//! Session-only candidate slots. A name can veto a trial, never authorize one.
use super::*;
pub(super) const EXTRA: usize = 8;
pub(super) const GROUP: u32 = 1 << 30;
pub(super) const FLOOR: u32 = 32;
#[derive(Clone, Copy)]
pub(super) struct Candidate {
    pub name: [u8; 64],
    pub id: u32,
    pub born: u64,
    pub at: u64,
    pub excluded: bool,
}
impl Candidate {
    pub fn matches(&self, id: u32, born: u64) -> bool {
        self.id == id && self.born == born && id != 0 && born != 0
    }
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn IsProcessCritical(h: H, critical: *mut i32) -> i32;
    fn IsProcessInJob(h: H, job: H, result: *mut i32) -> i32;
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    pub(super) fn GetShellWindow() -> H;
}

// Restrict generic candidates to installed desktop programs. Reject packaged,
// shared, OS and common sensitive workloads even if they happen to be idle.
pub(super) fn location(path: &[u16], name: &[u8; 64]) -> bool {
    let n = label(name);
    if index(n).is_some() || !workload::general(n) || stem(path) != Some(*name) {
        return false;
    }
    let Some(root) = [r"C:\Program Files\", r"C:\Program Files (x86)\"]
        .into_iter()
        .find(|r| starts(path, r))
    else {
        return false;
    };
    let rest = &path[root.len()..];
    if !rest.contains(&92)
        || rest
            .split(|&v| v == 92)
            .any(|s| s.is_empty() || eq(s, ".") || eq(s, ".."))
    {
        return false;
    }
    let mut ascii = [0u8; 260];
    if rest.len() > ascii.len() {
        return false;
    }
    for (b, &w) in ascii.iter_mut().zip(rest) {
        if !(32..127).contains(&w) || w == 58 || w == 47 {
            return false;
        }
        *b = (w as u8).to_ascii_lowercase();
    }
    let text = core::str::from_utf8(&ascii[..rest.len()]).unwrap_or("");
    ![
        "common files",
        "windows",
        "microsoft",
        "browser",
        "chrome",
        "mozilla",
        "webview",
        "electron",
        "terminal",
        "shell",
        "studio",
        "editor",
        "python",
        "java",
        "node",
        "build",
        "compiler",
        "server",
        "agent",
        "host",
        "service",
        "driver",
        "helper",
        "launcher",
        "update",
        "install",
        "setup",
        "download",
        "sync",
        "backup",
        "cloud",
        "drive",
        "torrent",
        "transfer",
        "remote",
        "vpn",
        "tailscale",
        "wireguard",
        "zerotier",
        "tunnel",
        "proxy",
        "whatsapp",
        "gemini",
        "messenger",
        "telegram",
        "signal",
        "opera",
        "slack",
        "security",
        "protect",
        "antivirus",
        "password",
        "vault",
        "auth",
        "crypt",
        "wallet",
        "chat",
        "meet",
        "audio",
        "video",
        "media",
        "music",
        "player",
        "record",
        "stream",
        "game",
        "steam",
        "render",
        "virtual",
        "docker",
        "database",
        "office",
        "cad",
        "adobe",
        "memorywatch",
    ]
    .iter()
    .any(|s| text.contains(s))
}

#[inline(never)]
pub(super) unsafe fn inspect(h: H, key: &[u8; 64]) -> Option<u64> {
    let mut path = [0u16; 512];
    let mut len = 512;
    let (mut critical, mut job) = (1, 1);
    if QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut len) == 0
        || !location(&path[..len as usize], key)
        || IsProcessCritical(h, &mut critical) == 0
        || critical != 0
        || IsProcessInJob(h, 0, &mut job) == 0
        || job != 0
        || GetPriorityClass(h) != NORMAL
        || !discovery::same_login(h)
    {
        return None;
    }
    Some(times(h)?.0)
}
impl Target {
    pub(super) fn lookup(&self, key: &[u8; 64], id: u32) -> Option<usize> {
        index(label(key)).or_else(|| {
            self.extra
                .iter()
                .position(|x| x.id == id && x.name == *key)
                .map(|j| COUNT + j)
        })
    }
    pub(super) fn register(
        &mut self,
        key: [u8; 64],
        id: u32,
        born: u64,
        now: u64,
    ) -> Option<usize> {
        if !self.enabled()
            || self.prefs & GROUP != 0
            || id == 0
            || born == 0
            || key[0] == 0
            || index(label(&key)).is_some()
        {
            return None;
        }
        let reusable = |j: usize| {
            let x = &self.extra[j];
            let start = self.policy.apps[COUNT + j].trial.start;
            !x.excluded
                && self.policy.active != COUNT + j + 1
                && (start == 0 || now.saturating_sub(start) > 1800000)
                && (x.id == 0 || now.saturating_sub(x.at) > 90000)
        };
        let j = if let Some(j) = self.extra.iter().position(|x| x.name == key) {
            let x = &self.extra[j];
            if x.excluded {
                return None;
            }
            if x.matches(id, born) {
                self.extra[j].at = now;
                return Some(COUNT + j);
            }
            if !reusable(j) {
                return None;
            }
            j
        } else {
            (0..EXTRA).find(|&j| reusable(j))?
        };
        let i = COUNT + j;
        self.survey.forget(i);
        self.seen[i] = Seen::default();
        self.policy.apps[i] = Return::default();
        self.extra[j] = Candidate {
            name: key,
            id,
            born,
            at: now,
            excluded: false,
        };
        Some(i)
    }
    pub(super) unsafe fn check_id(&self, h: H, i: usize, id: u32) -> Option<u64> {
        if i < COUNT {
            return identity(h, i);
        }
        let x = &self.extra[i - COUNT];
        let born = inspect(h, &x.name)?;
        x.matches(id, born).then_some(born)
    }
    pub(super) unsafe fn extra_menu(&self, sub: H) {
        tray::AppendMenuW(
            sub,
            if self.prefs & GROUP != 0 { 8 } else { 0 },
            418,
            wide::<64>(loc!(
                "All other discovered apps",
                "Keşfedilen diğer tüm uygulamalar"
            ))
            .as_ptr(),
        );
        for (j, x) in self.extra.iter().enumerate() {
            if x.id != 0 {
                let mut buf = [0; 96];
                let mut t = Text {
                    buf: &mut buf,
                    len: 0,
                };
                let _ = local_write!(t, "{} (session)", "{} (oturum)", label(&x.name));
                let name = core::str::from_utf8(&t.buf[..t.len]).unwrap_or("");
                tray::AppendMenuW(
                    sub,
                    if x.excluded { 8 } else { 0 },
                    430 + j,
                    wide::<96>(name).as_ptr(),
                );
            }
        }
    }
}
#[cfg(bg_probe)]
pub(super) unsafe fn tests(t: &mut Target, h: H) -> bool {
    if !discovery::same_login(h) {
        return false;
    }
    for (s, ok) in [
        (r"C:\Program Files\Sample\Reader.exe", true),
        (r"C:\Program Files (x86)\Tools\Sketch.exe", true),
        (r"C:\Temp\Sample\Reader.exe", false),
        (r"C:\Program Files\Tools\tailscale-ipn.exe", false),
        (r"C:\Program Files\Tools\WhatsApp.exe", false),
        (r"C:\Program Files\Tools\Gemini.exe", false),
        (r"C:\Program Files\Tools\ChatClient.exe", false),
        (r"C:\Program Files\Tools\Steam.exe", false),
        (r"C:\Program Files\Tools\Opera.exe", false),
        (r"C:\Program Files\Sample\chrome.exe", false),
        (r"C:\Program Files\Sample\notepad.exe", false),
        (r"C:\Program Files\Sample\Backup.exe", false),
        (r"C:\Program Files\WindowsApps\Reader.exe", false),
        (r"C:\Program Files\..\Temp\Reader.exe", false),
    ] {
        let path = wide::<96>(s);
        let p = &path[..s.len()];
        if location(p, &stem(p).unwrap()) != ok {
            return false;
        }
    }
    let mut key = [0; 64];
    key[..6].copy_from_slice(b"reader");
    t.prefs = 0;
    if t.register(key, 12, 34, 1) != Some(COUNT)
        || t.register(key, 12, 35, 2).is_some()
        || t.lookup(&key, 12) != Some(COUNT)
    {
        return false;
    }
    t.change(0, 430);
    if t.accepts(COUNT) || t.register(key, 12, 34, 300000).is_some() {
        return false;
    }
    t.change(0, 430);
    t.prefs = GROUP;
    if t.register(key, 12, 34, 300001).is_some() {
        return false;
    }
    t.prefs = 0;
    t.clear();
    true
}
