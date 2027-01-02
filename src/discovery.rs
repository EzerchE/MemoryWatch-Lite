//! Bounded, session-only discovery. Observation never confers permission to act.
use super::*;
const LIMIT: usize = 16;
const FLOOR: u32 = 16;
#[derive(Default)]
struct Windows {
    list: [(H, u32); LIMIT],
    n: usize,
}
impl Windows {
    fn add(&mut self, w: H, id: u32) {
        if id != 0 && self.n < LIMIT && !self.list[..self.n].iter().any(|v| v.1 == id) {
            self.list[self.n] = (w, id);
            self.n += 1;
        }
    }
}
unsafe extern "system" fn collect(w: H, arg: H) -> i32 {
    let list = &mut *(arg as *mut Windows);
    if list.n < LIMIT && IsWindowVisible(w) != 0 && IsIconic(w) != 0 {
        let id = pid(w);
        if id != GetCurrentProcessId() {
            list.add(w, id);
        }
    }
    1
}
#[derive(Default, Clone, Copy)]
struct Evidence {
    window: H,
    id: u32,
    born: u64,
    since: u64,
    light_since: u64,
    work_at: u64,
    at: u64,
    counters: [u64; 4],
    mib: u32,
}
// At most 2% of one logical processor per interval. No I/O changes.
pub(super) fn light(old: [u64; 4], new: [u64; 4], ms: u64) -> bool {
    old[1..] == new[1..]
        && new[0]
            .checked_sub(old[0])
            .is_some_and(|ticks| ticks <= ms.saturating_mul(200))
}
impl Evidence {
    fn record(&mut self, s: Seen, counters: [u64; 4], mib: u32) {
        if (self.id, self.born, self.window) != (s.id, s.born, s.window)
            || self.counters != counters
            || s.at.saturating_sub(self.at) > 45000
            || s.at <= self.at
        {
            self.since = s.at;
        }
        self.id = s.id;
        self.born = s.born;
        self.window = s.window;
        self.at = s.at;
        self.counters = counters;
        self.mib = mib;
    }
    fn add(&mut self, app: Seen, counters: [u64; 4], mib: u32, dynamic: bool) {
        if dynamic {
            let dt = app.at.saturating_sub(self.at);
            if (self.id, self.window, self.born) != (app.id, app.window, app.born)
                || !(1..=45000).contains(&dt)
                || self.mib != mib
                || mib < dynamic::FLOOR
                || !light(self.counters, counters, dt)
            {
                self.light_since = app.at;
                self.work_at = 0;
            } else if self.counters[0] != counters[0] {
                self.work_at = app.at
            }
        }
        if dynamic && (self.mib != mib || mib < dynamic::FLOOR) {
            self.since = app.at
        }
        self.record(app, counters, mib)
    }
    fn cpu_ready(&self, now: u64) -> bool {
        self.light_since != 0
            && self.at.saturating_sub(self.light_since) >= 180000
            && self.mib >= dynamic::FLOOR
            && self.work_at != 0
            && now.saturating_sub(self.work_at) <= 90000
            && (self.at..=self.at + 45000).contains(&now)
    }
    fn qualifies(&self, now: u64, i: usize) -> bool {
        self.memory_ready(now, i) || (i >= COUNT && self.cpu_ready(now))
    }
    fn memory_ready(&self, now: u64, i: usize) -> bool {
        self.ready(now)
            && (i < COUNT
                || (self.at.saturating_sub(self.since) >= 180000 && self.mib >= dynamic::FLOOR))
    }
    fn ready(&self, now: u64) -> bool {
        self.since != 0
            && self.at.saturating_sub(self.since) >= 120000
            && (self.at..=self.at + 45000).contains(&now)
            && self.mib >= FLOOR
    }
}
#[derive(Default)]
pub(super) struct Survey {
    due: u64,
    empty:u8,
    routine:u64,
    evidence: [Evidence; SLOTS],
    automatic: u32,
    pub rounds: u32,
    pub windows: u32,
    pub matches: u32,
    pub qualified: u32,
}
impl Survey {
    pub(super) fn provider(&self, i: usize) -> impact::Process {
        let e = self.evidence[i];
        impact::Process {
            id: e.id,
            born: e.born,
        }
    }
    pub fn discovered(&self, i: usize) -> bool {
        self.automatic & (1 << i) != 0
    }
    pub fn forget(&mut self, i: usize) {
        self.automatic &= !(1 << i);
        self.evidence[i] = Evidence::default();
    }
    pub fn allows(&self, i: usize, now: u64) -> bool {
        !self.discovered(i) || self.evidence[i].qualifies(now, i)
    }
    pub fn cpu_ready(&self, i: usize, now: u64) -> bool {
        self.discovered(i) && self.evidence[i].cpu_ready(now)
    }
    pub fn memory_ready(&self, i: usize, now: u64) -> bool {
        !self.discovered(i) || self.evidence[i].memory_ready(now, i)
    }
    pub fn consistent(&self, i: usize, h: H, cpu: bool, now: u64) -> bool {
        !self.discovered(i)
            || unsafe {
                activity(h).is_some_and(|current| {
                    let e = &self.evidence[i];
                    if cpu && i >= COUNT {
                        light(e.counters, current, now.saturating_sub(e.at))
                    } else {
                        current == e.counters
                    }
                }) && (i < COUNT || private_mib(h) == Some(self.evidence[i].mib))
            }
    }
}
#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn OpenProcessToken(h: H, access: u32, out: *mut H) -> i32;
    fn GetTokenInformation(h: H, class: u32, out: *mut u32, len: u32, written: *mut u32) -> i32;
}
// Reject elevated targets and inaccessible tokens, including when the monitor itself is elevated.
pub(super) unsafe fn ordinary(h: H) -> bool {
    let mut token = 0;
    if OpenProcessToken(h, 8, &mut token) == 0 {
        return false;
    }
    let (mut elevated, mut bytes) = (1, 0);
    let ok = GetTokenInformation(token, 20, &mut elevated, 4, &mut bytes) != 0;
    CloseHandle(token);
    ok && bytes == 4 && elevated == 0
}
// TOKEN_STATISTICS starts with TokenId and AuthenticationId (two LUIDs).
unsafe fn login(h: H) -> Option<u64> {
    let mut token = 0;
    if OpenProcessToken(h, 8, &mut token) == 0 {
        return None;
    }
    let mut stats = [0u64; 8];
    let mut len = 0;
    let ok = GetTokenInformation(token, 10, stats.as_mut_ptr().cast(), 64, &mut len) != 0;
    CloseHandle(token);
    (ok && len >= 16 && stats[1] != 0).then_some(stats[1])
}
pub(super) unsafe fn same_login(h: H) -> bool {
    login(h).zip(login(-1)).is_some_and(|(a, b)| a == b)
}
pub(super) unsafe fn private_mib(h: H) -> Option<u32> {
    let mut m: Mem = zeroed();
    m.cb = size_of::<Mem>() as u32;
    if K32GetProcessMemoryInfo(h, &mut m, m.cb) == 0 {
        return None;
    }
    Some((m.private_ws as u64 / M).min(u32::MAX as u64) as u32)
}
#[inline(never)]
pub(super) unsafe fn family_ok(id: u32, require_shell: bool) -> bool {
    let shell = if require_shell {
        pid(dynamic::GetShellWindow())
    } else {
        0
    };
    if require_shell && (shell == 0 || shell == id) {
        return false;
    }
    let mut parent_ok = !require_shell;
    let snap = CreateToolhelp32Snapshot(2, 0);
    if snap == -1 {
        return false;
    }
    let mut e: Entry = zeroed();
    e.size = size_of::<Entry>() as u32;
    let mut ok = Process32FirstW(snap, &mut e);
    while ok != 0 && e.parent != id {
        if require_shell && e.pid == id {
            parent_ok = e.parent == shell;
        }
        ok = Process32NextW(snap, &mut e)
    }
    let clean = ok == 0 && GetLastError() == 18 && parent_ok;
    CloseHandle(snap);
    clean
}
impl Target {
    pub fn tune_discovery(&mut self,now:u64,meter:&mut cost::Meter) {
        if self.survey.empty==2 && meter.costly() && self.survey.due==now+60000 {
            self.survey.due=now+120000;
            meter.save();
        }
    }
    pub fn wake_discovery(&mut self) {
        self.survey.empty=0;
        self.survey.due=self.survey.due.min(self.survey.routine);
    }
    pub fn discovery(&self) -> (u32, u32, u32, u32) {
        let s = &self.survey;
        (s.rounds, s.windows, s.matches, s.qualified)
    }
    pub(super) fn reset_discovery(&mut self) {
        self.survey.windows = 0;
        self.survey.matches = 0;
        self.survey.qualified = 0;
        for i in 0..SLOTS {
            if self.survey.discovered(i) {
                self.seen[i] = Seen::default();
                self.policy.apps[i].away = 0;
            }
            self.survey.forget(i);
        }
    }
    #[inline(never)]
    pub unsafe fn discover(&mut self, model: &habits::Model, session: u32, now: u64) {
        if !self.enabled() || now < self.survey.due || self.lease.handle != 0 {
            return;
        }
        self.survey.due = now + 30000;
        self.survey.routine=self.survey.due;
        if model.engine.context.protect(now) {
            self.reset_discovery();
            return;
        }
        let mut list = Windows::default();
        if EnumWindows(collect, &mut list as *mut Windows as H) == 0 {
            self.reset_discovery();
            return;
        }
        self.survey.rounds = self.survey.rounds.saturating_add(1);
        self.survey.windows = list.n as u32;
        self.survey.matches = 0;
        self.survey.qualified = 0;
        let mut found = 0u32;
        for &(window, id) in &list.list[..list.n] {
            let Some(key) = host_name(id, u64::MAX, session) else {
                continue;
            };
            let known = index(label(&key));
            if model.protected(&key, now) || (known.is_none() && self.prefs & dynamic::GROUP != 0) {
                continue;
            }
            let h = OpenProcess(0x1000, 0, id);
            if h == 0 {
                continue;
            }
            let sample = if ordinary(h) {
                let born = match known {
                    Some(i) => identity(h, i),
                    None => dynamic::inspect(h, &key),
                };
                born.zip(activity(h)).zip(private_mib(h))
            } else {
                None
            };
            CloseHandle(h);
            let Some(((born, counters), mib)) = sample else {
                continue;
            };
            let Some(i) = known.or_else(|| self.register(key, id, born, now)) else {
                continue;
            };
            if found & (1 << i) != 0 || !self.accepts(i) || self.policy.active == i + 1 {
                continue;
            }
            let app = Seen {
                window,
                id,
                born,
                at: now,
            };
            if !app.minimized() {
                continue;
            }
            self.survey.matches += 1;
            // Never displace a recent user-observed instance to promote a different one.
            if i < COUNT
                && !self.survey.discovered(i)
                && self.seen[i].id != 0
                && now.saturating_sub(self.seen[i].at) <= 1800000
            {
                continue;
            }
            found |= 1 << i;
            let e = &mut self.survey.evidence[i];
            e.add(app, counters, mib, i >= COUNT);
            if e.qualifies(now, i) {
                let since = if i >= COUNT && e.cpu_ready(now) {
                    e.light_since
                } else {
                    e.since
                };
                self.seen[i] = Seen { at: since, ..app };
                self.policy.apps[i].away = since;
                self.survey.automatic |= 1 << i;
                self.survey.qualified += 1;
            }
        }
        for i in 0..SLOTS {
            if found & (1 << i) == 0 || !self.survey.evidence[i].qualifies(now, i) {
                if self.survey.discovered(i) {
                    self.seen[i] = Seen::default();
                    self.policy.apps[i].away = 0;
                    self.survey.automatic &= !(1 << i);
                }
                if found & (1 << i) == 0 {
                    self.survey.forget(i)
                }
            }
        }
        // Only back off when no candidate needs its 30-second evidence sequence.
        if found==0 && self.survey.matches==0 && self.seen.iter().all(|s|s.id==0) {
            self.survey.empty=(self.survey.empty+1).min(3);
            self.survey.due=now+match self.survey.empty {3=>120000,2=>60000,_=>30000};
        } else {self.survey.empty=0;}
        // Re-evaluate already present pressure without adding a timer.
        if self.seen.iter().any(|s| s.id != 0) {
            self.tick(model)
        }
    }
}
// The wait already includes learned return risk. Prefer excess idle time,
// break close ties by useful private footprint, and preserve cursor order on ties.
pub(super) fn score(seconds: u64, mib: u32, known: bool) -> u64 {
    seconds.min(1800) + mib.min(512) as u64 / 2 + if known { 120 } else { 0 }
}
#[cfg(all(qa, bg_probe))]
pub(super) fn tests() -> bool {
    let mut list = Windows::default();
    for id in 1..=24 {
        list.add(1, id);
        list.add(2, id)
    }
    if list.n != LIMIT || list.list[1].1 != 2 {
        return false;
    }
    let mut e = Evidence::default();
    let mut s = Seen {
        window: 1,
        id: 7,
        born: 2,
        at: 1,
    };
    for i in 0..=4 {
        s.at = 1 + 30000 * i;
        e.record(s, [1; 4], 32);
        if e.ready(s.at) != (i == 4) {
            return false;
        }
    }
    if e.ready(s.at + 45001) {
        return false;
    }
    let mut other = e;
    for n in 5..=6 {
        let mut app = s;
        app.at = 1 + n * 30000;
        other.add(app, [1; 4], 32, true);
        if other.qualifies(app.at, COUNT) != (n == 6) {
            return false;
        }
    }
    let mut app = s;
    app.at = 210001;
    other.add(app, [1; 4], 33, true);
    if other.qualifies(app.at, COUNT) {
        return false;
    }
    let mut c = Evidence::default();
    let mut app = s;
    for n in 0..=6 {
        app.at = 1 + 30000 * n;
        c.add(app, [6000000 * n, 1, 2, 3], 32, true);
        if c.cpu_ready(app.at) != (n == 6) || c.memory_ready(app.at, COUNT) {
            return false;
        }
    }
    let saved = c;
    for counters in [[42000001, 1, 2, 3], [36000001, 2, 2, 3], [1, 1, 2, 3]] {
        c = saved;
        app.at = 210001;
        c.add(app, counters, 32, true);
        if c.cpu_ready(app.at) {
            return false;
        }
    }
    if saved.cpu_ready(225002) || light([0; 4], [400001, 0, 0, 0], 2000) {
        return false;
    }
    let old = e;
    for change in 0..6 {
        let mut a = old;
        let mut b = s;
        b.at += 30000;
        let mut counts = [1; 4];
        let mut mib = 32;
        match change {
            0 => b.born += 1,
            1 => b.id += 1,
            2 => b.window += 1,
            3 => counts[2] += 1,
            4 => mib = 15,
            _ => b.at += 20000,
        }
        a.record(b, counts, mib);
        if a.ready(b.at) {
            return false;
        }
    }
    score(300, 128, true) > score(300, 16, true) && score(500, 32, true) > score(300, 32, true)
}

// Exercise timed admission on the dedicated IdleProbe only. Supply a minimized
// window, eligible size and generic key instead of allocating memory or taking focus.
#[cfg(all(qa, bg_probe))]
pub(super) unsafe fn replay(t: &mut Target, model: &mut habits::Model, id: u32, h: H) -> bool {
    t.clear();
    model.clear();
    let mut key = [0; 64];
    key[..6].copy_from_slice(b"reader");
    let mut current = [0; 64];
    current[0] = b'x';
    let start = GetTickCount64();
    model.event(current, start, start, Default::default());
    let Some((born, _)) = times(h) else {
        return false;
    };
    let mut impact = impact::Probe::default();
    for n in 0..=6 {
        if n != 0 && WaitForSingleObject(h, 30000) != 258 {
            return false;
        }
        let now = GetTickCount64();
        if !impact.step(id, born, now, n) {
            return false;
        }
        let Some(i) = t.register(key, id, born, now) else {
            return false;
        };
        let Some(counters) = activity(h) else {
            return false;
        };
        let s = Seen {
            window: 1,
            id,
            born,
            at: now,
        };
        let e = &mut t.survey.evidence[i];
        e.add(s, counters, 32, true);
        if e.qualifies(now, i) != (n == 6) || priority(h) != Some(5) {
            return false;
        }
        if n == 6 {
            t.seen[i] = Seen { at: e.since, ..s };
            t.policy.apps[i].away = e.since;
            t.survey.automatic |= 1 << i;
            if !t.eligible(i, now, model) {
                return false;
            }
            if t.cpu_allowed(i, now, true) {
                return false;
            }
            t.protect_provider(i, impact::Process { id, born }, now + 1800000);
            if t.eligible(i, now, model) {
                return false;
            }
            t.guarded[i].0.born += 1;
            if !t.eligible(i, now, model) {
                return false;
            }
            // Replay light CPU work without inducing actual CPU pressure.
            let mut light = Evidence::default();
            for k in 0..=6 {
                light.add(
                    Seen {
                        at: now - 180000 + k * 30000,
                        ..s
                    },
                    [k * 1000000, 0, 0, 0],
                    32,
                    true,
                );
            }
            t.survey.evidence[i] = light;
            if t.cpu_allowed(i, now, true) || t.survey.memory_ready(i, now) {
                return false;
            }
            t.policy.apps[i].samples = 2;
            if !t.cpu_allowed(i, now, true) || t.cpu_allowed(i, now, false) {
                return false;
            }
            t.policy.apps[i].risk[1] = 6;
            if t.cpu_allowed(i, now, true) {
                return false;
            }
            t.change(0, 430);
            if t.eligible(i, now, model) {
                return false;
            }
            t.change(0, 430);
        }
    }
    true
}
