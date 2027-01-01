//! A short, non-renewable hint on this process only.
use super::*;
const NORMAL: u32 = 5;
const BELOW: u32 = 4;
const SELF: H = -1; // GetCurrentProcess pseudo-handle
unsafe fn priority() -> Option<u32> {
    let mut v = 0;
    (GetProcessInformation(SELF, 0, &mut v, 4) != 0).then_some(v)
}
unsafe fn set(v: u32) -> bool {
    SetProcessInformation(SELF, 0, &v, 4) != 0
}

#[derive(Default)]
pub struct Hint {
    until: u64,
    retry_after: u64,
    pub disabled: bool,
    pub applied: u32,
    pub restored: u32,
    pub fault: bool,
}
impl Hint {
    pub fn deadline(&self) -> Option<u64> {
        (self.until != 0).then_some(self.until)
    }
    pub unsafe fn update(&mut self, now: u64, wanted: bool) {
        if self.until != 0 {
            if !wanted || self.disabled || now >= self.until {
                self.restore(now);
            }
            return;
        }
        if !wanted || self.disabled || self.fault || now < self.retry_after {
            return;
        }
        self.retry_after = now + 120_000;
        if priority() != Some(NORMAL) {
            return;
        }
        if !set(BELOW) {
            self.fault = true;
            return;
        }
        self.until = now + 30_000;
        if priority() != Some(BELOW) {
            self.fault = true;
            self.restore(now);
            return;
        }
        self.applied = self.applied.saturating_add(1);
    }
    pub unsafe fn restore(&mut self, now: u64) {
        if self.until == 0 {
            return;
        }
        match priority() {
            Some(BELOW) => {
                if !set(NORMAL) || priority() != Some(NORMAL) {
                    self.fail(now);
                    return;
                }
                self.restored = self.restored.saturating_add(1);
            }
            Some(_) => {
                self.fault = true;
            } // Someone else changed it. Relinquish ownership.
            None => {
                self.fail(now);
                return;
            }
        }
        self.until = 0;
    }
    fn fail(&mut self, now: u64) {
        self.fault = true;
        // Retry on the next interaction or exit. Never create a busy loop.
        self.until = now + 60_000;
    }
}
#[cfg(selftest)]
pub unsafe fn tests() -> bool {
    let mut h = Hint::default();
    if priority() != Some(NORMAL) {
        return false;
    }
    h.update(1, false);
    if h.deadline().is_some() {
        return false;
    }
    h.update(2, true);
    if h.deadline() != Some(30002) || priority() != Some(BELOW) {
        return false;
    }
    h.update(30001, true);
    h.update(30002, true);
    h.update(40000, true);
    if h.applied != 1 || h.restored != 1 || priority() != Some(NORMAL) {
        return false;
    }
    h.update(120002, true);
    h.disabled = true;
    h.update(120003, true);
    h.update(300000, true);
    if h.applied != 2 || h.restored != 2 || priority() != Some(NORMAL) {
        return false;
    }
    h.disabled = false;
    h.update(400000, true);
    if !set(3) {
        return false;
    }
    h.restore(400001);
    let kept = h.fault && priority() == Some(3) && h.deadline().is_none();
    kept && set(NORMAL) && priority() == Some(NORMAL)
}

// Synthetic foreground contexts, real process priority and the production wait loop.
// No hook, shared stop event, visible window or system memory pressure.
#[cfg(all(qa, tray, replay))]
pub unsafe fn replay(o: &mut focus::Observer) -> u32 {
    let mut t: tray::Tray = zeroed();
    let a = CreateEventW(0, 1, 0, core::ptr::null());
    let b = CreateEventW(0, 1, 0, core::ptr::null());
    if a == 0 || b == 0 || !t.open() {
        return 40;
    }
    let mut s = performance::Snapshot::default();
    s.total = 8000;
    for i in 1..=9 {
        let mut key = [0; 64];
        key[0] = if i % 2 == 1 { b'a' } else { b'b' };
        s.available = if i % 2 == 1 { 550 } else { 750 };
        o.model.event(key, i * 2000, i * 2000, s);
        if i < 9 && o.model.should_yield(i * 2000, s) {
            return 41;
        }
    }
    let now = GetTickCount64();
    o.hint.update(now, o.model.should_yield(18000, s));
    if priority() != Some(BELOW) || o.hint.applied != 1 {
        return 42;
    }
    let result = t.listen(a, b, Some(now + 31500), false, o);
    let ok = result == 2
        && GetTickCount64() >= now + 31500
        && o.hint.restored == 1
        && priority() == Some(NORMAL)
        && !o.hint.fault
        && o.hint.deadline().is_none();
    t.close();
    CloseHandle(a);
    CloseHandle(b);
    if ok {
        0
    } else {
        43
    }
}
