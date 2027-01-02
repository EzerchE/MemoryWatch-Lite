use super::*;
use core::sync::atomic::{AtomicIsize, Ordering};

// The hook is out of context on this thread. Never borrow the model reentrantly.
static TARGET: AtomicIsize = AtomicIsize::new(0);
pub const CHANGED: u32 = 0x8005;
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn SetWinEventHook(
        first: u32,
        last: u32,
        module: H,
        cb: unsafe extern "system" fn(H, u32, H, i32, i32, u32, u32),
        process: u32,
        thread: u32,
        flags: u32,
    ) -> H;
    fn UnhookWinEvent(h: H) -> i32;
    pub fn GetForegroundWindow() -> H;
    pub fn GetWindowThreadProcessId(w: H, pid: *mut u32) -> u32;
    fn PostMessageW(w: H, m: u32, a: usize, b: isize) -> i32;
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn QueryUnbiasedInterruptTime(time: *mut u64) -> i32;
}

unsafe extern "system" fn changed(_: H, _: u32, w: H, _: i32, _: i32, _: u32, _: u32) {
    let target = TARGET.load(Ordering::Relaxed);
    if target != 0 {
        PostMessageW(target, CHANGED, 0, w);
    }
}
pub struct Observer {
    pub evidence: evidence::Monitor,
    hook: H,
    pub session: u32,
    pub energy: energy::Energy,
    pub signals: signals::Reader,
    pub services: services::Monitor,
    pub history: history::History,
    pub graph: impact::Graph,
    pub stalls: stall::Detector,
    pub target: background::Target,
    pub hint: yielding::Hint,
    pub model: habits::Model,
}
impl Observer {
    pub fn active(&self) -> bool {
        self.hook != 0
    }
    pub unsafe fn start(&mut self, window: H) {
        if self.active() || ProcessIdToSessionId(GetCurrentProcessId(), &mut self.session) == 0 {
            return;
        }
        self.target.load();
        if !self.restore_history() {
            return;
        }
        TARGET.store(window, Ordering::Relaxed);
        // EVENT_SYSTEM_FOREGROUND only. WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS.
        self.hook = SetWinEventHook(3, 3, 0, changed, 0, 0, 2);
        if !self.active() {
            TARGET.store(0, Ordering::Relaxed);
            return;
        }
        self.sample(GetForegroundWindow());
    }
    pub unsafe fn stop(&mut self) {
        TARGET.store(0, Ordering::Relaxed);
        if self.active() {
            UnhookWinEvent(self.hook);
        }
        self.hook = 0;
        self.hint.restore(GetTickCount64());
        self.target.clear();
        self.graph.reset();
        self.energy.apply(false);
        self.energy = Default::default();
        self.signals.close();
        self.services.reset();
        self.evidence.reset();
        self.model.clear();
        self.stalls = Default::default();
    }
    pub unsafe fn sample(&mut self, w: H) {
        if !self.active() {
            return;
        }
        self.stalls.interrupt();
        self.target.families.focus_changed(w);
        self.stalls.wake(GetTickCount64());
        self.target.wake_discovery();
        let mut pid = 0;
        let mut awake = 0;
        if w != 0
            && w == GetForegroundWindow()
            && GetWindowThreadProcessId(w, &mut pid) != 0
            && pid != 0
            && pid != GetCurrentProcessId()
            && QueryUnbiasedInterruptTime(&mut awake) != 0
        {
            if let Some(key) = host_name(pid, u64::MAX, self.session) {
                let mut check = 0;
                if w == GetForegroundWindow()
                    && GetWindowThreadProcessId(w, &mut check) != 0
                    && check == pid
                {
                    let now = GetTickCount64();
                    let s = performance::transition();
                    let change = self.model.event(key, now, awake / 10000, s);
                    let meaningful = !matches!(change, habits::Change::Same);
                    self.graph.focus(w, pid, &key, now);
                    self.target.pair().focus(w);
                    self.target.transition(change, now);
                    self.target.tick(&self.model);
                    self.target.consider(w, pid, key);
                    if meaningful {
                        self.model.bind_return(w,pid);
                        let quiet = self.energy.mode == 1;
                        self.energy.switched();
                        if quiet && !self.energy.eco() {
                            self.energy.apply(false)
                        }
                        self.learn(&key, now);
                    }
                    self.hint.update(
                        now,
                        self.model.engine.context.imminent(s, now)
                            || self.model.should_yield(now, s),
                    );
                    return;
                }
            }
        }
        self.hint.restore(GetTickCount64());
        self.target.restore();
        self.target.interrupt();
        self.graph.interrupt();
        self.model.break_chain();
    }
}
