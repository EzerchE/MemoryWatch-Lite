//! One explicitly selected process instance, never a persistent name rule.
use super::*;
use tray::wide;
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetForegroundWindow() -> H;
    fn GetWindowThreadProcessId(w: H, p: *mut u32) -> u32;
    fn IsIconic(w: H) -> i32;
    fn IsWindowVisible(w: H) -> i32;
    fn EnumWindows(cb: unsafe extern "system" fn(H, H) -> i32, data: H) -> i32;
}
unsafe fn pid(w: H) -> u32 {
    let mut p = 0;
    GetWindowThreadProcessId(w, &mut p);
    p
}
unsafe extern "system" fn hidden(w: H, p: H) -> i32 {
    (IsWindowVisible(w) == 0 || pid(w) != p as u32 || IsIconic(w) != 0) as i32
}
fn allowed(name: &str) -> bool {
    matches!(
        name,
        "notepad"
            | "mspaint"
            | "paint"
            | "calculatorapp"
            | "win32calc"
            | "photos"
            | "sumatrapdf"
            | "i_view64"
            | "i_view32"
            | "charmap"
    )
}
unsafe fn priority(h: H) -> Option<u32> {
    let mut v = 0;
    (GetProcessInformation(h, 0, &mut v, 4) != 0).then_some(v)
}
unsafe fn activity(h: H) -> Option<[u64; 4]> {
    let mut io = [0u64; 6];
    if GetProcessIoCounters(h, io.as_mut_ptr()) == 0 {
        return None;
    }
    Some([times(h)?.1, io[0], io[1], io[2]])
}
pub struct Target {
    handle: H,
    window: H,
    id: u32,
    name: [u8; 64],
    next: u64,
    until: u64,
    cooldown: u64,
    baseline: [u64; 4],
    armed: u64,
    failed: bool,
    count: u32,
}
impl Target {
    pub fn restored(&self) -> bool {
        self.until == 0
    }
    pub fn deadline(&self) -> Option<u64> {
        (self.next != 0).then_some(self.next)
    }
    pub unsafe fn menu(&self, m: H) {
        let mut buf = [0; 160];
        let mut text = Text {
            buf: &mut buf,
            len: 0,
        };
        if self.handle != 0 {
            let _ = write!(
                text,
                "{} {} (PID {}) | {} hints",
                if self.failed {
                    "Retry restore for"
                } else {
                    "Remove"
                },
                label(&self.name),
                self.id,
                self.count
            );
        } else if self.armed > GetTickCount64() {
            let _ = write!(text, "Cancel background app selection");
        } else {
            let _ = write!(text, "Choose a background app...");
        }
        tray::AppendMenuW(
            m,
            0,
            7,
            wide::<160>(core::str::from_utf8(&text.buf[..text.len]).unwrap_or("Background app"))
                .as_ptr(),
        );
    }
    pub unsafe fn choose(&mut self, w: H) {
        if self.handle != 0 || self.armed > GetTickCount64() {
            self.clear();
            return;
        }
        if setup::message(w,"Switch within 30 seconds to a supported viewer or utility such as Notepad, Paint or SumatraPDF. You will be asked to confirm the exact process. Only choose an idle app without ongoing work. Continue?",true){
            self.armed=GetTickCount64()+30000;
        }
    }
    pub unsafe fn consider(&mut self, window: H, id: u32, name: [u8; 64]) {
        if self.handle != 0
            || self.armed <= GetTickCount64()
            || !allowed(label(&name))
            || window != GetForegroundWindow()
        {
            return;
        }
        self.armed = 0;
        let h = OpenProcess(0x1400 | 0x200 | 0x100000, 0, id);
        if h == 0 || pid(window) != id || priority(h) != Some(5) {
            if h != 0 {
                CloseHandle(h);
            }
            setup::message(0, "Cannot safely manage this instance.", false);
            return;
        }
        let mut buf = [0; 370];
        let mut text = Text {
            buf: &mut buf,
            len: 0,
        };
        let _=write!(text,"Allow temporary lower memory priority for {}.exe (PID {}) for this session? Only when minimized and idle under memory pressure. This affects the whole process. A forced monitor exit may leave it lowered until that app exits.",label(&name),id);
        if setup::message(
            0,
            core::str::from_utf8(&text.buf[..text.len]).unwrap_or(""),
            true,
        ) && pid(window) == id
            && times(h).is_some()
        {
            self.handle = h;
            self.window = window;
            self.id = id;
            self.name = name;
        } else {
            CloseHandle(h);
        }
    }
    unsafe fn minimized(&self) -> bool {
        pid(self.window) == self.id
            && IsIconic(self.window) != 0
            && IsWindowVisible(self.window) != 0
            && pid(GetForegroundWindow()) != self.id
            && EnumWindows(hidden, self.id as H) != 0
    }
    pub unsafe fn restore(&mut self) {
        self.next = 0;
        if self.until == 0 {
            return;
        }
        let h = self.handle;
        match priority(h) {
            Some(4) => {
                if SetProcessInformation(h, 0, &5, 4) == 0 || priority(h) != Some(5) {
                    self.failed = true;
                    self.next = GetTickCount64() + 2000;
                    return;
                }
            }
            Some(_) => self.failed = true,
            None => {
                self.failed = true;
                self.next = GetTickCount64() + 2000;
                return;
            }
        }
        self.until = 0;
    }
    pub unsafe fn clear(&mut self) {
        self.restore();
        if self.handle != 0 {
            if self.until != 0 && WaitForSingleObject(self.handle, 0) != 0 {
                return;
            }
            CloseHandle(self.handle);
        }
        *self = zeroed();
    }
    pub unsafe fn tick(&mut self, model: &habits::Model) {
        if self.handle == 0 {
            return;
        }
        let now = GetTickCount64();
        if WaitForSingleObject(self.handle, 0) == 0 {
            self.clear();
            return;
        }
        if self.failed
            || !self.minimized()
            || model.protected(&self.name, now)
            || !Self::tight(performance::transition())
        {
            self.restore();
            return;
        }
        self.step(now);
    }
    fn tight(s: performance::Snapshot) -> bool {
        s.total != 0 && s.available <= s.reserve(0)
    }
    unsafe fn step(&mut self, now: u64) {
        let h = self.handle;
        let Some(current) = activity(h) else {
            self.restore();
            return;
        };
        if self.until != 0 {
            if now >= self.until || current != self.baseline || priority(h) != Some(4) {
                self.restore();
            } else {
                self.next = (now + 2000).min(self.until);
            }
            return;
        }
        if now < self.cooldown {
            self.next = 0;
            return;
        }
        if self.next != 0 && current != self.baseline {
            self.next = 0;
            return;
        }
        if self.next == 0 {
            self.baseline = current;
            self.next = now + 15000;
            return;
        }
        if now < self.next {
            return;
        }
        let late = now - self.next > 2000;
        self.next = 0;
        if late || priority(h) != Some(5) {
            return;
        }
        self.cooldown = now + 120000;
        if SetProcessInformation(h, 0, &4, 4) == 0 {
            self.failed = true;
            return;
        }
        self.until = now + 10000;
        if priority(h) != Some(4) {
            self.failed = true;
            self.restore();
            return;
        }
        self.count += 1;
        self.next = now + 2000;
    }
}

// An isolated, explicitly supplied idle fixture. The test supplies pressure and
// window state without moving the user's focus or consuming system memory.
#[cfg(all(qa, bg_probe))]
pub unsafe fn probe(t: &mut Target) -> u32 {
    let mut val = [0u16; 16];
    let n = setup::GetEnvironmentVariableW(
        wide::<32>("MWL_IDLE_FIXTURE").as_ptr(),
        val.as_mut_ptr(),
        16,
    );
    if n == 0 || n > 10 {
        return 61;
    }
    let mut id = 0u32;
    for &v in &val[..n as usize] {
        if !(48..=57).contains(&v) {
            return 61;
        }
        id = id.saturating_mul(10).saturating_add((v - 48) as u32);
    }
    let h = OpenProcess(0x1400 | 0x200 | 0x100000, 0, id);
    let mut path = [0; 512];
    let mut size = 512;
    if h == 0
        || QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut size) == 0
        || !ends(&path[..size as usize], r"\dist\qa\IdleProbe.exe")
        || priority(h) != Some(5)
    {
        return 62;
    }
    t.handle = h;
    t.id = id;
    let mut s = performance::Snapshot::default();
    s.total = 8000;
    s.available = 500;
    if Target::tight(s) || allowed("explorer") || !allowed("notepad") {
        return 63;
    }
    s.available = 300;
    if !Target::tight(s) {
        return 64;
    }
    let event = CreateEventW(0, 1, 0, core::ptr::null());
    t.step(GetTickCount64());
    WaitForSingleObject(event, 15100);
    t.step(GetTickCount64());
    if t.count != 1 || priority(h) != Some(4) {
        t.clear();
        return 65;
    }
    for _ in 0..5 {
        WaitForSingleObject(event, 2010);
        t.step(GetTickCount64());
    }
    let ok = t.until == 0 && priority(h) == Some(5) && !t.failed;
    t.clear();
    CloseHandle(event);
    if ok {
        0
    } else {
        66
    }
}
