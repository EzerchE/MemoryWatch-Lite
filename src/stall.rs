//! Foreground responsiveness. No window text, input contents or persistent log.
use super::*;
#[path="cadence.rs"]
mod cadence;
use performance::Snapshot;
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetLastInputInfo(p: *mut u32) -> i32;
    fn SendMessageTimeoutW(
        w: H,
        msg: u32,
        a: usize,
        b: H,
        flags: u32,
        ms: u32,
        result: *mut usize,
    ) -> H;
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn SetLastError(code: u32);
    fn OpenThread(rights: u32, inherit: i32, id: u32) -> H;
    fn GetThreadTimes(
        h: H,
        created: *mut u64,
        exit: *mut u64,
        kernel: *mut u64,
        user: *mut u64,
    ) -> i32;
}
unsafe fn ticks(tid: u32) -> Option<u64> {
    let h = OpenThread(0x800, 0, tid);
    if h == 0 {
        return None;
    }
    let (mut c, mut e, mut k, mut u) = (0, 0, 0, 0);
    let ok = GetThreadTimes(h, &mut c, &mut e, &mut k, &mut u);
    CloseHandle(h);
    (ok != 0).then_some(k + u)
}
fn signals(thread: Option<u64>, cpu: Option<u64>, s: Snapshot) -> u8 {
    (thread.is_some_and(|v| v >= 80) as u8)
        | ((cpu.is_some_and(|v| v >= 85) as u8) << 1)
        | (((s.total != 0 && s.available <= s.reserve(0)) as u8) << 2)
}
#[derive(Default)]
pub struct Detector {
    pub cadence:cadence::Cadence,
    pub context_cost:cost::Meter,
    pub discovery_cost:cost::Meter,
    pub service_cost:cost::Meter,
    due: u64,
    window: H,
    pid: u32,
    tid: u32,
    start: u64,
    base: Snapshot,
    thread: Option<u64>,
    confirmed: bool,
    pub latency_ms: u64,
    pub checks: u32,
    pub idle: bool,
    pub response: Option<(H, u32, bool)>,
    pub episodes: u32,
    last: u64,
    name: [u8; 24],
    factors: u8,
    ram: u32,
}
impl Detector {
    pub fn interrupt(&mut self) {
        self.start = 0;
        self.confirmed = false;
    }
    pub fn deadline(&self) -> u64 {
        self.due
    }
    pub unsafe fn poll(&mut self, now: u64, session: u32, energy: &energy::Energy) {
        self.response = None;
        if now < self.due {
            return;
        }
        let mut input = [8u32, 0];
        if GetLastInputInfo(input.as_mut_ptr()) == 0 || (now as u32).wrapping_sub(input[1]) > 20000
        {
            self.interrupt();
            self.idle = true;
            self.due = now + energy.idle_ms();
            return;
        }
        self.idle = false;
        let w = focus::GetForegroundWindow();
        self.check(w, session);
        // Never postpone a pending stall confirmation.
        if self.start == 0 && self.due >= now + 2000 {
            self.due = self.due.max(now + energy.interval());
        }
    }
    unsafe fn check(&mut self, w: H, session: u32) {
        let mut pid = 0;
        let tid = focus::GetWindowThreadProcessId(w, &mut pid);
        let now = GetTickCount64();
        self.due = now + 2000;
        if w == 0 || tid == 0 || pid == 0 || (!cfg!(stall_probe) && pid == GetCurrentProcessId()) {
            self.interrupt();
            return;
        }
        if (w, pid, tid) != (self.window, self.pid, self.tid)
            || (!self.confirmed && now.saturating_sub(self.start) > 1400)
        {
            self.interrupt();
        }
        // WM_NULL, SMTO_BLOCK | SMTO_ERRORONEXIT. Never retry access errors.
        SetLastError(0);
        let ok = SendMessageTimeoutW(w, 0, 0, 0, 0x21, 180, core::ptr::null_mut());
        let err = GetLastError();
        let end = GetTickCount64();
        let mut after = 0;
        if (!cfg!(stall_probe) && focus::GetForegroundWindow() != w)
            || focus::GetWindowThreadProcessId(w, &mut after) != tid
            || after != pid
            || end - now > 450
            || (ok == 0 && (!matches!(err, 0 | 1460) || end - now < 150))
        {
            self.interrupt();
            return;
        }
        self.latency_ms = end - now;
        self.checks = self.checks.saturating_add(1);
        if ok != 0 {
            self.interrupt();
            self.response = Some((w, pid, false));
            return;
        }
        if self.confirmed {
            self.due = end + 5000;
            return;
        }
        if self.start == 0 {
            self.window = w;
            self.pid = pid;
            self.tid = tid;
            self.base = performance::transition();
            self.thread = ticks(tid);
            self.start = GetTickCount64();
            self.due = self.start + 300;
            return;
        }
        if !(300..=1500).contains(&(end - self.start)) {
            self.interrupt();
            return;
        }
        let sample = performance::transition();
        let usage = ticks(tid)
            .and_then(|v| v.checked_sub(self.thread?))
            .map(|v| v / ((end - self.start) * 100));
        self.factors = signals(usage, sample.load(self.base), sample);
        self.ram = if sample.total == 0 {
            u32::MAX
        } else {
            sample.available
        };
        self.response = Some((w, pid, true));
        self.confirmed = true;
        self.episodes = self.episodes.saturating_add(1);
        self.last = end;
        let key = host_name(pid, u64::MAX, session).unwrap_or([0; 64]);
        self.name.copy_from_slice(&key[..24]);
        self.due = end + 5000;
    }
    pub fn recent(&self, now: u64) -> bool {
        self.episodes > 0 && now.saturating_sub(self.last) < 60000
    }
    pub fn describe(&self, t: &mut Text, now: u64) {
        if self.episodes == 0 {
            let _ = local_write!(
                t,
                "No repeated window timeouts",
                "Tekrarlanan pencere zaman aşımı yok"
            );
            return;
        }
        let name = core::str::from_utf8(&self.name)
            .unwrap_or("")
            .trim_end_matches('\0');
        let _ = local_write!(
            t,
            "Stalls {} | {} {}s ago | {}",
            "Takılmalar {} | {} {} sn önce | {}",
            self.episodes,
            if name.is_empty() {
                loc!("Window", "Pencere")
            } else {
                name
            },
            now.saturating_sub(self.last) / 1000,
            [
                loc!("Unclear", "Belirsiz"),
                loc!("Busy UI thread", "Arayüz meşgul"),
                loc!("High CPU", "Yüksek işlemci yükü"),
                loc!("Busy UI + CPU", "Arayüz ve işlemci meşgul"),
                loc!("Low RAM", "Bellek az"),
                loc!("Busy UI + low RAM", "Arayüz meşgul, bellek az"),
                loc!("High CPU + low RAM", "İşlemci yoğun, bellek az"),
                loc!(
                    "Busy UI + CPU + low RAM",
                    "Arayüz ve işlemci yoğun, bellek az"
                )
            ][self.factors as usize]
        );
        if self.ram != u32::MAX {
            let _ = local_write!(t, " | {} MiB free", " | {} MiB kullanılabilir", self.ram);
        }
    }
}

#[cfg(all(qa, stall_probe))]
pub unsafe fn probe() -> u32 {
    if !cadence::tests() || !cost::tests() || !tray::power_tests() || !sensors::tests() || !hwinfo::tests() || !heat::tests() || !energy::frequency::tests() {return 169;}
    use core::sync::atomic::{AtomicIsize, Ordering::SeqCst};
    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        fn CreateThread(
            attr: usize,
            stack: usize,
            run: unsafe extern "system" fn(usize) -> u32,
            arg: usize,
            flags: u32,
            id: usize,
        ) -> H;
        fn Sleep(ms: u32);
    }
    unsafe extern "system" fn fixture(_: usize) -> u32 {
        let w = tray::CreateWindowExW(
            0,
            tray::wide::<12>("STATIC").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            -3,
            0,
            0,
            0,
        );
        WINDOW.store(w, SeqCst);
        let until = GetTickCount64() + 6000;
        while GetTickCount64() < until {
            match WINDOW.load(SeqCst) {
                -1 => {
                    let mut msg: tray::Message = zeroed();
                    tray::PeekMessageW(&mut msg, 0, 0, 0, 1);
                }
                -2 => break,
                _ => {}
            }
            Sleep(5);
        }
        tray::DestroyWindow(w);
        0
    }
    let mut sample = Snapshot::default();
    sample.total = 8000;
    sample.available = 400;
    if signals(Some(80), Some(85), sample) != 7 || signals(None, None, Snapshot::default()) != 0 {
        return 91;
    }
    sample.available = 401;
    if signals(Some(79), Some(84), sample) != 0 {
        return 92;
    }
    let h = CreateThread(0, 0, fixture, 0, 0, 0);
    if h == 0 {
        return 93;
    }
    for _ in 0..200 {
        if WINDOW.load(SeqCst) != 0 {
            break;
        }
        Sleep(10);
    }
    let w = WINDOW.load(SeqCst);
    if w == 0 {
        return 94;
    }
    let mut d = Detector::default();
    d.check(w, 0);
    if d.episodes != 0 || d.start == 0 {
        return 95;
    }
    d.interrupt();
    d.check(w, 0);
    if d.episodes != 0 {
        return 96;
    }
    Sleep(330);
    d.check(w, 0);
    d.check(w, 0);
    if d.episodes != 1 || !d.confirmed {
        return 97;
    }
    WINDOW.store(-1, SeqCst);
    Sleep(50);
    d.check(w, 0);
    WINDOW.store(-2, SeqCst);
    if WaitForSingleObject(h, 2000) != 0 || d.confirmed || d.start != 0 || d.checks != 5 {
        return 98;
    }
    CloseHandle(h);
    0
}
