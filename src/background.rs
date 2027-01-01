// Only recently observed foreground instances can become candidates.
use super::*;
use tray::wide;
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetForegroundWindow() -> H;
    fn GetWindowThreadProcessId(w: H, id: *mut u32) -> u32;
    fn IsIconic(w: H) -> i32;
    fn IsWindowVisible(w: H) -> i32;
    fn EnumWindows(cb: unsafe extern "system" fn(H, H) -> i32, data: H) -> i32;
}
unsafe fn pid(w: H) -> u32 {
    let mut id = 0;
    GetWindowThreadProcessId(w, &mut id);
    id
}
unsafe extern "system" fn hidden(w: H, p: H) -> i32 {
    (IsWindowVisible(w) == 0 || pid(w) != p as u32 || IsIconic(w) != 0) as i32
}
// Stable persisted bit positions. Append only. Unknown executables are never eligible.
const APPS: [(&str, &str); 10] = [
    ("notepad", "Notepad"),
    ("mspaint", "Paint (mspaint)"),
    ("paint", "Paint"),
    ("calculatorapp", "Calculator"),
    ("win32calc", "Classic Calculator"),
    ("photos", "Photos"),
    ("sumatrapdf", "SumatraPDF"),
    ("i_view64", "IrfanView 64"),
    ("i_view32", "IrfanView 32"),
    ("charmap", "Character Map"),
];
const OFF: u32 = 1 << 31;
const ALL: u32 = (1 << APPS.len()) - 1;
const FIRST: i32 = 400;
fn index(name: &str) -> Option<usize> {
    APPS.iter().position(|a| a.0 == name)
}
fn valid_location(i: usize, path: &[u16]) -> bool {
    if !stem(path).is_some_and(|k| label(&k) == APPS[i].0) {
        return false;
    }
    let pkg = match i {
        0 => r"C:\Program Files\WindowsApps\Microsoft.WindowsNotepad_",
        1 | 2 => r"C:\Program Files\WindowsApps\Microsoft.Paint_",
        3 => r"C:\Program Files\WindowsApps\Microsoft.WindowsCalculator_",
        5 => r"C:\Program Files\WindowsApps\Microsoft.Windows.Photos_",
        _ => "",
    };
    if !pkg.is_empty() && starts(path, pkg) {
        return true;
    }
    match i {
        0 => eq(path, r"C:\Windows\System32\notepad.exe") || eq(path, r"C:\Windows\notepad.exe"),
        1 => eq(path, r"C:\Windows\System32\mspaint.exe"),
        4 => eq(path, r"C:\Windows\System32\win32calc.exe"),
        6 => {
            eq(path, r"C:\Program Files\SumatraPDF\SumatraPDF.exe")
                || eq(path, r"C:\Program Files (x86)\SumatraPDF\SumatraPDF.exe")
        }
        7 => eq(path, r"C:\Program Files\IrfanView\i_view64.exe"),
        8 => eq(path, r"C:\Program Files (x86)\IrfanView\i_view32.exe"),
        9 => eq(path, r"C:\Windows\System32\charmap.exe"),
        _ => false,
    }
}
#[inline(never)]
unsafe fn identity(h: H, i: usize) -> Option<u64> {
    let mut path = [0; 512];
    let mut len = 512;
    if QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut len) == 0
        || !valid_location(i, &path[..len as usize])
    {
        return None;
    }
    Some(times(h)?.0)
}
#[derive(Clone, Copy, Default)]
struct Seen {
    window: H,
    id: u32,
    born: u64,
    at: u64,
}
impl Seen {
    unsafe fn minimized(self) -> bool {
        let fg = GetForegroundWindow();
        fg != 0
            && pid(fg) != 0
            && pid(fg) != self.id
            && pid(self.window) == self.id
            && IsIconic(self.window) != 0
            && IsWindowVisible(self.window) != 0
            && EnumWindows(hidden, self.id as H) != 0
    }
    fn fresh(self, now: u64) -> bool {
        self.id != 0 && (15000..=1800000).contains(&now.saturating_sub(self.at))
    }
}
// Fixed-size online feedback. A missing return is never evidence of success.
#[derive(Default, Clone, Copy)]
struct Return {
    away: u64,
    hinted: u64,
    quick: u8,
    samples: u8,
    penalty: u8,
}
impl Return {
    fn revisit(&mut self, now: u64) {
        let elapsed = now.saturating_sub(self.away);
        if self.away != 0 && elapsed > 0 && elapsed <= 1_800_000 {
            self.quick = (3 * self.quick + if elapsed <= 60_000 { 32 } else { 0 }) / 4;
            self.samples = self.samples.saturating_add(1);
            if self.hinted != 0 && now >= self.hinted {
                let delay = now - self.hinted;
                if delay <= 60_000 {
                    self.penalty = (self.penalty + 1).min(3);
                } else if delay >= 180_000 {
                    self.penalty = self.penalty.saturating_sub(1);
                }
            }
        }
        self.away = 0;
        self.hinted = 0;
    }
    fn guard(&self, tempo: u8) -> u64 {
        let base = if self.samples < 2 {
            120
        } else {
            30 + self.quick as u64 * 5
        };
        (base + tempo as u64 * 3 + 90 * ((1u64 << self.penalty) - 1)) * 1000
    }
}
#[derive(Default)]
struct Policy {
    apps: [Return; APPS.len()],
    active: usize, // one based, validated foreground candidate
    switched: u64,
    tempo: u8,
}
impl Policy {
    fn reset_context(&mut self) {
        self.active = 0;
        self.switched = 0;
        self.tempo = 0;
        for a in &mut self.apps {
            a.away = 0;
            a.hinted = 0;
        }
    }
    fn transition(&mut self, event: habits::Change, now: u64) {
        match event {
            habits::Change::Start => self.reset_context(),
            habits::Change::Same => return,
            habits::Change::Switch => {
                if self.active != 0 {
                    self.apps[self.active - 1].away = now;
                    self.active = 0;
                }
                if self.switched != 0 {
                    self.tempo = (3 * self.tempo
                        + if now.saturating_sub(self.switched) < 10_000 {
                            32
                        } else {
                            0
                        })
                        / 4;
                }
            }
        }
        self.switched = now;
    }
    fn cold(&self, i: usize) -> bool {
        let a = &self.apps[i];
        a.samples >= 2 && a.penalty == 0 && a.quick < 8 && self.tempo < 16
    }
    fn ready(&self, i: usize, now: u64) -> bool {
        let a = &self.apps[i];
        a.away != 0 && now.saturating_sub(a.away) >= a.guard(self.tempo)
    }
}
pub struct Target {
    policy: Policy,
    seen: [Seen; APPS.len()],
    prefs: u32,
    lease: Lease,
    slot: usize,
    cursor: usize,
    observed: u32,
    checks: u32,
}
impl Target {
    pub fn export(&self, data: &mut [u8]) {
        for (a, row) in self.policy.apps.iter().zip(data.chunks_exact_mut(3)) {
            row.copy_from_slice(&[a.quick, a.samples, a.penalty]);
        }
    }
    pub fn import(&mut self, data: &[u8]) {
        for (a, row) in self.policy.apps.iter_mut().zip(data.chunks_exact(3)) {
            a.quick = row[0].min(32);
            a.samples = row[1];
            a.penalty = row[2].min(3);
        }
    }
    pub fn load(&mut self) {
        self.prefs = unsafe { setup::prefs(None) }
            .filter(|p| p & !(ALL | OFF) == 0)
            .unwrap_or(OFF | ALL);
    }
    pub fn enabled(&self) -> bool {
        self.prefs & OFF == 0 && !self.lease.failed
    }
    fn accepts(&self, i: usize) -> bool {
        self.enabled() && self.prefs & (1 << i) == 0
    }
    pub fn restored(&self) -> bool {
        self.lease.until == 0 && !self.lease.cpu.held()
    }
    pub fn eco_count(&self) -> u32 {
        self.lease.cpu.count
    }
    pub fn deadline(&self) -> Option<u64> {
        (self.lease.next != 0).then_some(self.lease.next)
    }
    pub fn counts(&self) -> (u32, u32, u32) {
        (self.observed, self.checks, self.lease.count)
    }
    pub unsafe fn menu(&self, m: H, sub: H, active: bool) {
        tray::AppendMenuW(
            m,
            if !active || self.lease.failed {
                1
            } else if self.enabled() {
                8
            } else {
                0
            },
            7,
            wide::<64>("Automatic optimization").as_ptr(),
        );
        for (i, (_, title)) in APPS.iter().enumerate() {
            tray::AppendMenuW(
                sub,
                if self.prefs & (1 << i) != 0 { 8 } else { 0 },
                FIRST as usize + i,
                wide::<64>(title).as_ptr(),
            );
        }
        tray::AppendMenuW(m, 16, sub as usize, wide::<48>("Excluded apps").as_ptr());
    }
    #[cfg(all(qa, setup_probe))]
    pub unsafe fn test_settings() -> bool {
        let mut t: Target = zeroed();
        t.load();
        if !t.enabled() || !t.accepts(0) {
            return false;
        }
        t.change(0, FIRST);
        t.change(0, FIRST + 9);
        let mut restored: Target = zeroed();
        restored.load();
        if restored.accepts(0) || restored.accepts(9) || !restored.accepts(1) {
            return false;
        }
        restored.change(0, 7);
        t.load();
        if t.enabled() || t.accepts(1) {
            return false;
        }
        t.change(0, 7);
        restored.load();
        restored.enabled() && !restored.accepts(0) && !restored.accepts(9)
    }
    pub unsafe fn change(&mut self, w: H, item: i32) {
        let bit = if item == 7 {
            OFF
        } else if (FIRST..FIRST + APPS.len() as i32).contains(&item) {
            1 << (item - FIRST)
        } else {
            return;
        };
        self.clear();
        self.prefs ^= bit;
        if setup::prefs(Some(self.prefs)) != Some(self.prefs) {
            self.prefs |= OFF;
            setup::message(
                w,
                "Could not save exclusions. Background optimization is off for this session.",
                false,
            );
        }
    }
    pub fn tempo(&self) -> u8 {
        self.policy.tempo
    }
    pub fn transition(&mut self, event: habits::Change, now: u64) {
        if self.enabled() {
            self.policy.transition(event, now);
        }
    }
    pub fn interrupt(&mut self) {
        self.policy.reset_context();
    }
    pub unsafe fn consider(&mut self, window: H, id: u32, name: [u8; 64]) {
        let Some(i) = index(label(&name)) else {
            return;
        };
        if !self.accepts(i) || window != GetForegroundWindow() || pid(window) != id {
            return;
        }
        self.seen[i] = Seen::default();
        let h = OpenProcess(0x1000, 0, id);
        if h == 0 {
            return;
        }
        if let Some(born) = identity(h, i) {
            self.seen[i] = Seen {
                window,
                id,
                born,
                at: GetTickCount64(),
            };
            self.policy.apps[i].revisit(self.seen[i].at);
            self.policy.active = i + 1;
            self.observed = self.observed.saturating_add(1);
        }
        CloseHandle(h);
    }
    pub unsafe fn restore(&mut self) {
        self.lease.restore();
        if self.lease.handle != 0
            && (self.restored() || WaitForSingleObject(self.lease.handle, 0) == 0)
        {
            CloseHandle(self.lease.handle);
            self.lease.cpu.class = false;
            self.lease.cpu.eco = false;
            self.lease.handle = 0;
            self.lease.next = 0;
            self.lease.until = 0;
        }
    }
    pub unsafe fn clear(&mut self) {
        self.restore();
        self.policy = Policy::default();
        self.seen.fill(Seen::default());
    }
    fn eligible(&self, i: usize, now: u64, model: &habits::Model) -> bool {
        if !self.accepts(i) || !self.seen[i].fresh(now) || !self.policy.ready(i, now) {
            return false;
        }
        let mut key = [0; 64];
        let b = APPS[i].0.as_bytes();
        key[..b.len()].copy_from_slice(b);
        !model.protected(&key, now)
    }
    pub unsafe fn tick(&mut self, model: &habits::Model) {
        if !self.enabled() {
            self.restore();
            return;
        }
        let now = GetTickCount64();
        let pressure = model.engine.cpu_pressure(now);
        if self.lease.handle == 0 {
            if now < self.lease.cooldown
                || !self.seen.iter().any(|s| s.id != 0)
                || (!pressure && !Lease::tight(performance::transition()))
            {
                return;
            }
            for offset in 0..APPS.len() {
                let i = (self.cursor + offset) % APPS.len();
                if !self.eligible(i, now, model) {
                    continue;
                }
                let cpu = pressure && self.policy.cold(i);
                if !cpu && !Lease::tight(performance::transition()) {
                    continue;
                }
                let app = self.seen[i];
                if !app.minimized() {
                    continue;
                }
                let rights = if cfg!(qa) { 0x101400 } else { 0x101600 };
                let h = OpenProcess(rights, 0, app.id);
                if h == 0 {
                    continue;
                }
                if identity(h, i) != Some(app.born) || priority(h) != Some(5) {
                    CloseHandle(h);
                    continue;
                }
                self.lease.cpu_mode = cpu;
                self.lease.load = performance::transition();
                self.slot = i;
                self.cursor = (i + 1) % APPS.len();
                self.lease.handle = h;
                self.checks = self.checks.saturating_add(1);
                break;
            }
        }
        if self.lease.handle == 0 {
            return;
        }
        let app = self.seen[self.slot];
        if !self.eligible(self.slot, now, model)
            || WaitForSingleObject(self.lease.handle, 0) != 258
            || (if self.lease.cpu_mode {
                !pressure || !self.policy.cold(self.slot)
            } else {
                !Lease::tight(performance::transition())
            })
            || !app.minimized()
            || times(self.lease.handle).map(|x| x.0) != Some(app.born)
        {
            self.restore();
            return;
        }
        let before = self.lease.count;
        if self.lease.cpu_mode && self.lease.next != 0 && now >= self.lease.next {
            let sample = performance::transition();
            let floor = if self.lease.until == 0 { 75 } else { 60 };
            if sample.load(self.lease.load).unwrap_or(0) < floor {
                self.restore();
                return;
            }
            self.lease.load = sample;
        }
        if self.lease.until == 0
            && self.lease.next != 0
            && now >= self.lease.next
            && !services::non_service(app.id)
        {
            self.restore();
            return;
        }
        self.lease.step(now);
        if self.lease.count != before {
            self.policy.apps[self.slot].hinted = now;
        }
        if self.lease.next == 0 {
            self.restore();
        }
    }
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

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetPriorityClass(h: H) -> u32;
    fn SetPriorityClass(h: H, class: u32) -> i32;
}
const NORMAL: u32 = 0x20;
const BELOW: u32 = 0x4000;
const AUTO: [u32; 3] = [1, 0, 0];
const ECO: [u32; 3] = [1, 1, 1];
unsafe fn qos(h: H) -> Option<[u32; 3]> {
    let mut v = AUTO;
    (GetProcessInformation(h, 4, v.as_mut_ptr(), 12) != 0).then_some(v)
}
#[derive(Default)]
struct CpuLease {
    class: bool,
    eco: bool,
    count: u32,
}
impl CpuLease {
    fn held(&self) -> bool {
        self.class || self.eco
    }
    unsafe fn intact(&self, h: H) -> bool {
        self.class && self.eco && GetPriorityClass(h) == BELOW && qos(h) == Some(ECO)
    }
    unsafe fn apply(&mut self, h: H) -> bool {
        if self.held() || GetPriorityClass(h) != NORMAL || qos(h) != Some(AUTO) {
            return false;
        }
        if SetProcessInformation(h, 4, ECO.as_ptr(), 12) == 0 {
            return false;
        }
        self.eco = true;
        if qos(h) == Some(ECO) && GetPriorityClass(h) == NORMAL && SetPriorityClass(h, BELOW) != 0 {
            self.class = true;
            if self.intact(h) {
                self.count = self.count.saturating_add(1);
                return true;
            }
        }
        self.undo(h);
        false
    }
    unsafe fn undo(&mut self, h: H) {
        // Only undo the exact settings we still own. Preserve external overrides.
        if self.class {
            match GetPriorityClass(h) {
                0 => {}
                BELOW => {
                    if SetPriorityClass(h, NORMAL) != 0 && GetPriorityClass(h) == NORMAL {
                        self.class = false;
                    }
                }
                _ => self.class = false,
            }
        }
        if self.eco {
            match qos(h) {
                None => {}
                Some(ECO) => {
                    if SetProcessInformation(h, 4, AUTO.as_ptr(), 12) != 0 && qos(h) == Some(AUTO) {
                        self.eco = false;
                    }
                }
                _ => self.eco = false,
            }
        }
    }
}
struct Lease {
    cpu: CpuLease,
    cpu_mode: bool,
    load: performance::Snapshot,
    handle: H,
    next: u64,
    until: u64,
    cooldown: u64,
    baseline: [u64; 4],
    failed: bool,
    count: u32,
}
impl Lease {
    pub unsafe fn restore(&mut self) {
        self.next = 0;
        if self.cpu_mode {
            self.cpu.undo(self.handle);
            if self.cpu.held() {
                self.failed = true;
                self.next = GetTickCount64() + 2000;
            } else {
                self.until = 0;
            }
            return;
        }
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
            if now >= self.until
                || current != self.baseline
                || (if self.cpu_mode {
                    !self.cpu.intact(h)
                } else {
                    priority(h) != Some(4)
                })
            {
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
        if cfg!(qa) && !cfg!(bg_probe) {
            return;
        }
        if self.cpu_mode {
            if !self.cpu.apply(h) {
                self.restore();
                return;
            }
            self.until = now + 10000;
            self.count += 1;
            self.next = now + 2000;
            return;
        }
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
pub unsafe fn probe(t: &mut Target, model: &mut habits::Model) -> u32 {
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
    model.clear();
    let mut key = [0u8; 64];
    key[0] = b'x';
    model.event(key, 20000, 20000, performance::Snapshot::default());
    t.seen[0] = Seen {
        window: 1,
        id,
        born: 1,
        at: 1,
    };
    let p = &mut t.policy;
    p.transition(habits::Change::Start, 1);
    p.active = 1;
    p.transition(habits::Change::Same, 100);
    if p.apps[0].away != 0 {
        return 81;
    }
    p.transition(habits::Change::Switch, 1000);
    if p.tempo != 8 || p.ready(0, 121000) || !p.ready(0, 145000) {
        return 82;
    }
    p.apps[0].revisit(4000);
    p.apps[0].away = 5000;
    p.apps[0].revisit(8000);
    if p.apps[0].guard(0) != 100000 {
        return 83;
    }
    p.apps[0].away = 9000;
    p.apps[0].hinted = 160000;
    p.apps[0].revisit(165000);
    if p.apps[0].penalty != 1 || p.apps[0].guard(0) < 170000 {
        return 84;
    }
    p.apps[0].away = 166000;
    p.apps[0].revisit(400000);
    if p.apps[0].penalty != 1 {
        return 85;
    }
    p.apps[0].away = 401000;
    p.apps[0].hinted = 600000;
    p.apps[0].revisit(800000);
    if p.apps[0].penalty != 0 {
        return 86;
    }
    p.apps[0].away = 801000;
    p.apps[0].hinted = 900000;
    p.transition(habits::Change::Start, 901000);
    if p.ready(0, 1000000) || p.apps[0].hinted != 0 || p.tempo != 0 {
        return 87;
    }
    *p = Policy::default();
    p.apps[0].away = 1;
    if t.eligible(0, 20000, model) {
        return 88;
    }
    if !t.eligible(0, 120001, &model) || t.eligible(0, 2, &model) || t.eligible(0, 2000000, &model)
    {
        return 67;
    }
    t.prefs = 1;
    if t.eligible(0, 120001, &model) {
        return 68;
    }
    t.prefs = OFF;
    if t.eligible(0, 120001, &model) {
        return 69;
    }
    t.prefs = 0;
    let mut pad = [0; 64];
    pad[..7].copy_from_slice(b"notepad");
    for i in 1..=8 {
        let now = 120001 + i * 1000;
        model.event(
            if i % 2 == 1 { pad } else { key },
            now,
            now,
            performance::Snapshot::default(),
        );
        if i % 2 == 1 && t.eligible(0, now, &model) {
            return 70;
        }
    }
    if t.eligible(0, 128001, &model)
        || !valid_location(0, &wide::<64>(r"C:\Windows\System32\notepad.exe")[..31])
        || valid_location(
            0,
            &wide::<64>(r"X:\untrusted\notepad.exe")[..r"X:\untrusted\notepad.exe".len()],
        )
    {
        return 71;
    }
    let policy = &mut t.policy;
    policy.apps[0].samples = 2;
    if !policy.cold(0) {
        return 120;
    }
    policy.apps[0].penalty = 1;
    if policy.cold(0) {
        return 121;
    }
    policy.apps[0].penalty = 0;
    policy.tempo = 16;
    if policy.cold(0) {
        return 122;
    }
    let t = &mut t.lease;
    t.handle = h;
    let mut s = performance::Snapshot::default();
    s.total = 8000;
    s.available = 500;
    if Lease::tight(s) || index("explorer").is_some() || index("notepad").is_none() {
        return 63;
    }
    s.available = 300;
    if !Lease::tight(s) {
        return 64;
    }
    // A changed operation counter must cancel the idle check.
    t.step(1000);
    t.baseline[1] = t.baseline[1].wrapping_add(1);
    t.step(16000);
    if t.next != 0 || priority(h) != Some(5) || t.count != 0 {
        return 72;
    }
    if GetPriorityClass(h) != NORMAL {
        return 123;
    }
    if qos(h) != Some(AUTO) {
        return 124;
    }
    t.cpu_mode = true;
    t.step(20000);
    t.step(35000);
    if !t.cpu.intact(h) || t.cpu.count != 1 || priority(h) != Some(5) {
        t.restore();
        return 125;
    }
    t.baseline[1] = t.baseline[1].wrapping_add(1);
    t.step(36000);
    if t.cpu.held() || GetPriorityClass(h) != NORMAL || qos(h) != Some(AUTO) {
        return 126;
    }
    if !t.cpu.apply(h) || SetPriorityClass(h, 0x40) == 0 {
        return 127;
    }
    t.restore();
    if GetPriorityClass(h) != 0x40 || qos(h) != Some(AUTO) || SetPriorityClass(h, NORMAL) == 0 {
        return 128;
    }
    t.cpu_mode = false;
    t.count = 0;
    t.cooldown = 0;
    let event = CreateEventW(0, 1, 0, core::ptr::null());
    t.step(GetTickCount64());
    WaitForSingleObject(event, 15100);
    t.step(GetTickCount64());
    if t.count != 1 || priority(h) != Some(4) {
        t.restore();
        CloseHandle(h);
        return 65;
    }
    for _ in 0..5 {
        WaitForSingleObject(event, 2010);
        t.step(GetTickCount64());
    }
    t.step(GetTickCount64());
    let ok = t.count == 1 && t.next == 0 && t.until == 0 && priority(h) == Some(5) && !t.failed;
    t.restore();
    CloseHandle(h);
    CloseHandle(event);
    if ok {
        0
    } else {
        66
    }
}
