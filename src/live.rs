#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn CreateMemoryResourceNotification(kind: u32) -> H;
    fn QueryMemoryResourceNotification(h: H, state: *mut i32) -> i32;
}
unsafe fn status(h: H) -> Option<bool> {
    let mut on = 0;
    (QueryMemoryResourceNotification(h, &mut on) != 0).then_some(on != 0)
}
// Beta-Bernoulli estimator of pressure episodes still low after confirmation.
// Bounded learning per session. No app identifiers or history stored.
struct Prediction {
    persistent: u32,
    transient: u32,
}
impl Prediction {
    fn delay(&self) -> u64 {
        3000 + 12000 * self.transient as u64 / (self.persistent + self.transient) as u64
    }
    fn record(&mut self, lasting: bool) {
        if self.persistent + self.transient >= 32 {
            self.persistent = (self.persistent + 1) / 2;
            self.transient = (self.transient + 1) / 2;
        }
        if lasting {
            self.persistent += 1;
        } else {
            self.transient += 1;
        }
    }
}

struct Episode {
    model: Prediction,
    pressure: bool,
    due: Option<u64>,
}
impl Episode {
    fn new() -> Self {
        Self {
            model: Prediction {
                persistent: 1,
                transient: 1,
            },
            pressure: false,
            due: None,
        }
    }
    fn signal(&mut self, low: bool, now: u64) {
        if low == self.pressure {
            return;
        }
        self.pressure = low;
        if low {
            self.due = Some(now + self.model.delay());
        } else if self.due.take().is_some() {
            self.model.record(false);
        }
    }
    fn confirm(&mut self, now: u64, low: bool) -> bool {
        if !self.due.is_some_and(|deadline| now >= deadline) {
            return false;
        }
        self.due = None;
        self.model.record(low);
        low
    }
}
#[cfg(selftest)]
fn live_tests() -> bool {
    unsafe {
        for kind in [0, 1] {
            let h = CreateMemoryResourceNotification(kind);
            if h == 0 {
                return false;
            }
            let valid = status(h).is_some();
            CloseHandle(h);
            if !valid {
                return false;
            }
        }
    }
    let mut e = Episode::new();
    e.signal(true, 0);
    if e.due != Some(9000) || e.confirm(8999, true) {
        return false;
    }
    e.signal(false, 8999);
    if e.due.is_some() || e.model.delay() <= 9000 {
        return false;
    }
    e.signal(true, 10000);
    if !e.confirm(30000, true) || e.confirm(30001, true) {
        return false;
    }
    e.signal(false, 40000);
    e.signal(true, 50000);
    if !e.confirm(70000, true) {
        return false;
    }
    e.signal(false, 80000);
    e.signal(true, 1800000);
    if !e.confirm(1830000, true) {
        return false;
    }
    e.signal(false, 1900000);
    e.signal(true, 2000000);
    if e.confirm(4000000, false) {
        return false;
    }
    for _ in 0..100 {
        e.model.record(true);
    }
    if e.model.delay() >= 5000 {
        return false;
    }
    for _ in 0..100 {
        e.model.record(false);
    }
    e.model.delay() > 12000 && e.model.delay() <= 15000
}
#[cfg(tray)]
unsafe fn free() -> u64 {
    let mut ram = [0u64; 8];
    ram[0] = 64;
    if GlobalMemoryStatusEx(ram.as_mut_ptr()) == 0 {
        return 0;
    }
    ram[2] / M
}
#[cfg(tray)]
unsafe fn live_loop(
    quit: H,
    low: H,
    high: H,
    tray: &mut tray::Tray,
    observer: &mut focus::Observer,
) -> u32 {
    let mut state = Episode::new();
    let Some(initial) = status(low) else {
        return 31;
    };
    let signal_change = |state: &mut Episode, low: bool, observer: &focus::Observer| {
        let now = GetTickCount64();
        state.signal(low, now);
        if low {
            state.due = Some(
                now + observer.model.engine.delay(
                    performance::read(),
                    now,
                    state.model.delay(),
                    observer.model.expected(now),
                ),
            );
        }
    };
    signal_change(&mut state, initial, observer);
    loop {
        if !tray.update(free(), state.pressure) {
            return 22;
        }
        // Wait for the opposite signal. A level-triggered handle stays signalled.
        let signal = if state.pressure { high } else { low };
        match tray.listen(quit, signal, state.due, state.pressure, observer) {
            0 => return 0,
            1 => {
                let low = !state.pressure;
                observer.stalls.wake(GetTickCount64());
                observer.target.wake_discovery();
                if low {
                    observer.target.tick(&observer.model);
                } else {
                    observer.target.restore();
                    observer.hint.restore(GetTickCount64());
                }
                signal_change(&mut state, low, observer)
            }
            2 => {
                let Some(ongoing) = status(low) else {
                    return 31;
                };
                let now = GetTickCount64();
                if state.confirm(now, ongoing) && observer.active() {
                    // Recheck existing eligibility gates. Never force an app out of memory.
                    observer.target.tick(&observer.model);
                    observer.hint.update(now, true);
                }
            }
            _ => return 33,
        }
    }
}
#[cfg(tray)]
unsafe fn run_live(quit: H, observer: &mut focus::Observer) -> u32 {
    let low = CreateMemoryResourceNotification(0);
    let high = CreateMemoryResourceNotification(1);
    let mut tray: tray::Tray = zeroed();
    let result = if low == 0 || high == 0 {
        31
    } else if !tray.open() {
        21
    } else {
        observer.start(tray.window());
        if observer.active() && setup::sign_in_launch() {
            let now = GetTickCount64();
            observer.energy.health.begin(now);
            observer.energy.startup.begin(now);
        }
        let result = live_loop(quit, low, high, &mut tray, observer);
        observer.hint.restore(GetTickCount64());
        #[cfg(qa)]
        if observer.active() {
            observer.model.report(
                &observer.hint,
                observer.target.counts(),
                observer.target.discovery(),
                observer.target.tempo(),
                &observer.stalls,
                &observer.services,
                &observer.energy,
                &observer.graph,
                &observer.evidence,
                observer.target.cooling.applied,
                observer.target.cooling.feedback.pairs,
                observer.target.balance.metrics,
                observer.target.balance.gpu.peak_kib,
                observer.target.families.stats,observer.target.families.learning.stats,
                observer.target.timing.metrics(),
                (observer.target.comparison.pairs,observer.target.comparison.skipped),
            );
        }
        #[allow(unused_mut)]
        let mut failed = cfg!(qa) && !observer.active();
        #[cfg(qa)]
        {
            let mut flag = [0; 2];
            if setup::GetEnvironmentVariableW(
                tray::wide::<24>("MWL_PANEL_TRIAL").as_ptr(),
                flag.as_mut_ptr(),
                2,
            ) == 1
                && flag[0] == 49
            {
                failed |= !tray.panel_ok();
            }
        }
        if observer.active() {
            observer.target.restore();
            observer.save_history(GetTickCount64());
        }
        observer.stop();
        if failed {
            34
        } else {
            result
        }
    };
    tray.close();
    if low != 0 {
        CloseHandle(low);
    }
    if high != 0 {
        CloseHandle(high);
    }
    CloseHandle(quit);
    if tray.handoff {
        return setup::start_installed();
    }
    result
}
