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
    at: u64,
    counters: [u64; 4],
    mib: u32,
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
    evidence: [Evidence; APPS.len()],
    automatic: u32,
    pub rounds: u32,
    pub windows: u32,
    pub matches: u32,
    pub qualified: u32,
}
impl Survey {
    pub fn discovered(&self, i: usize) -> bool {
        self.automatic & (1 << i) != 0
    }
    pub fn forget(&mut self, i: usize) {
        self.automatic &= !(1 << i);
        self.evidence[i] = Evidence::default();
    }
    pub fn allows(&self, i: usize, now: u64) -> bool {
        !self.discovered(i) || self.evidence[i].ready(now)
    }
    pub fn consistent(&self, i: usize, h: H) -> bool {
        !self.discovered(i) || unsafe { activity(h) == Some(self.evidence[i].counters) }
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
pub(super) unsafe fn private_mib(h: H) -> Option<u32> {
    let mut m: Mem = zeroed();
    m.cb = size_of::<Mem>() as u32;
    if K32GetProcessMemoryInfo(h, &mut m, m.cb) == 0 {
        return None;
    }
    Some((m.private_ws as u64 / M).min(u32::MAX as u64) as u32)
}
#[inline(never)]
pub(super) unsafe fn no_children(id: u32) -> bool {
    let snap = CreateToolhelp32Snapshot(2, 0);
    if snap == -1 {
        return false;
    }
    let mut e: Entry = zeroed();
    e.size = size_of::<Entry>() as u32;
    let mut ok = Process32FirstW(snap, &mut e);
    while ok != 0 && e.parent != id {
        ok = Process32NextW(snap, &mut e)
    }
    let clean = ok == 0 && GetLastError() == 18;
    CloseHandle(snap);
    clean
}
impl Target {
    pub fn discovery(&self) -> (u32, u32, u32, u32) {
        let s = &self.survey;
        (s.rounds, s.windows, s.matches, s.qualified)
    }
    pub(super) fn reset_discovery(&mut self) {
        self.survey.windows = 0;
        self.survey.matches = 0;
        self.survey.qualified = 0;
        for i in 0..APPS.len() {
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
            let Some(i) = index(label(&key)) else {
                continue;
            };
            if found & (1 << i) != 0
                || !self.accepts(i)
                || model.protected(&key, now)
                || self.policy.active == i + 1
            {
                continue;
            }
            let h = OpenProcess(0x1000, 0, id);
            if h == 0 {
                continue;
            }
            let sample = if ordinary(h) {
                identity(h, i).zip(activity(h)).zip(private_mib(h))
            } else {
                None
            };
            CloseHandle(h);
            let Some(((born, counters), mib)) = sample else {
                continue;
            };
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
            if !self.survey.discovered(i)
                && self.seen[i].id != 0
                && now.saturating_sub(self.seen[i].at) <= 1800000
            {
                continue;
            }
            found |= 1 << i;
            let e = &mut self.survey.evidence[i];
            e.record(app, counters, mib);
            if e.ready(now) {
                self.seen[i] = Seen { at: e.since, ..app };
                self.policy.apps[i].away = e.since;
                self.survey.automatic |= 1 << i;
                self.survey.qualified += 1;
            }
        }
        for i in 0..APPS.len() {
            if found & (1 << i) == 0 || !self.survey.evidence[i].ready(now) {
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
