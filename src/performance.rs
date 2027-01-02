//! Event-driven workload estimates. No allocations, periodic wakeups or process control.
#[cfg(tray)]
use super::*;

#[derive(Clone, Copy, Default)]
pub struct Pattern {
    drop_mib: u32,
    samples: u32,
}
impl Pattern {
    pub fn learn(&mut self, drop: u32) {
        // Cap the effective history at eight samples to track changing workloads.
        self.samples = (self.samples + 1).min(8);
        let n = self.samples as u64;
        self.drop_mib = ((self.drop_mib as u64 * (n - 1) + drop as u64 + n / 2) / n) as u32;
    }
    pub fn estimate(&self) -> Option<u32> {
        (self.samples >= 4).then_some(self.drop_mib)
    }
}

#[derive(Default, Clone, Copy)]
pub struct Snapshot {
    pub total: u32,
    pub available: u32,
    idle: u64,
    pub(super) kernel: u64,
    user: u64,
    pub(super) power: u8,
    pub commit_left: u32,
}
#[cfg(tray)]
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GetSystemPowerStatus(s: *mut u32) -> i32;
}
#[cfg(tray)]
pub unsafe fn read() -> Snapshot {
    let mut s = transition();
    let mut p = [0u32; 3];
    if GetSystemPowerStatus(p.as_mut_ptr()) != 0 {
        s.power = match p[0] & 255 {
            0 => 1,
            1 => 2,
            _ => 0,
        };
    }
    s
}
#[cfg(tray)]
pub unsafe fn transition() -> Snapshot {
    let mut s = Snapshot::default();
    let mut mem = [0u64; 8];
    mem[0] = 64;
    if GlobalMemoryStatusEx(mem.as_mut_ptr()) != 0 {
        s.total = (mem[1] / M) as u32;
        s.available = (mem[2] / M) as u32;
        s.commit_left = (mem[4] / M).min(u32::MAX as u64) as u32;
    }
    if GetSystemTimes(&mut s.idle, &mut s.kernel, &mut s.user) == 0 {
        s.kernel = 0;
        s.user = 0;
    }
    s
}
impl Snapshot {
    #[cfg(stall_probe)]
    pub fn routine_fixture(now:u64)->Self {
        Self{total:8000,available:2000,commit_left:3000,kernel:now*10,idle:now*8,..Self::default()}
    }
    pub fn load(self, old: Self) -> Option<u64> {
        if old.kernel == 0 || self.kernel == 0 {
            return None;
        }
        let ticks = self
            .kernel
            .checked_sub(old.kernel)?
            .checked_add(self.user.checked_sub(old.user)?)?;
        let busy = ticks.checked_sub(self.idle.checked_sub(old.idle)?)?;
        busy.checked_mul(100)?.checked_div(ticks)
    }
    pub fn reserve(self, drop: u32) -> u32 {
        (self.total / 20)
            .clamp(128, 1024)
            .saturating_add(drop.min(self.total / 10))
    }
    // Only changes the one-shot confirmation time after Windows signals low memory.
    pub fn delay(self, base: u64, drop: u32, busy: bool) -> u64 {
        if self.total == 0 {
            return base;
        }
        if self.available <= self.total / 50 {
            return 3000;
        }
        if self.available <= self.reserve(drop) {
            return base.min(6000);
        }
        if busy || self.power == 1 {
            return (base + 2000).min(15000);
        }
        base
    }
}
#[derive(Default)]
pub struct Engine {
    pub context: super::workload::Context,
    pub alerts: super::alerts::Cpu,
    prev: Snapshot,
    at: u64,
    pattern: Pattern,
    cpu: u32,
    cpu_at: u64,
    pub intervals: u32,
}
impl Engine {
    pub fn reset_interval(&mut self) {
        self.context.gap();
        self.alerts.gap();
        self.at = 0;
        self.cpu_at = 0;
    }
    pub fn sample(&mut self, s: Snapshot, now: u64, slot: &mut Pattern) {
        let dt = now.saturating_sub(self.at);
        if self.at != 0
            && (1000..=120000).contains(&dt)
            && s.total != 0
            && self.prev.total == s.total
        {
            let dip = self
                .prev
                .available
                .saturating_sub(s.available)
                .min(s.total / 10);
            slot.learn(dip);
            self.pattern.learn(dip);
            self.intervals = self.intervals.saturating_add(1);
            if let Some(cpu) = s.load(self.prev) {
                self.cpu = cpu as u32;
                self.cpu_at = now;
                self.alerts.sample(now, dt, self.cpu);
            } else {
                self.alerts.gap();
            }
        } else {
            self.alerts.gap();
        }
        self.at = now;
        self.prev = s;
    }
    #[cfg(tray)]
    pub fn cpu_pressure(&self, now: u64) -> bool {
        self.busy(now)
            && self
                .alerts
                .baseline()
                .is_some_and(|avg| self.cpu >= avg + 10)
    }
    fn busy(&self, now: u64) -> bool {
        self.cpu_at != 0 && now.saturating_sub(self.cpu_at) <= 30000 && self.cpu >= 85
    }
    fn dip(&self, predicted: Option<u32>) -> u32 {
        predicted.or_else(|| self.pattern.estimate()).unwrap_or(0)
    }
    pub fn delay(&self, s: Snapshot, now: u64, base: u64, predicted: Option<u32>) -> u64 {
        let normal = s.delay(base, self.dip(predicted), self.busy(now));
        if self.context.imminent(s, now) {
            normal.min(6000)
        } else {
            normal
        }
    }
    #[cfg(tray)]
    pub fn describe(&self, s: Snapshot, now: u64, predicted: Option<u32>, line: &mut Text) {
        if s.total == 0 {
            let _ = local_write!(line, "Memory status unavailable", "Bellek verisi yok");
            return;
        }
        let source = match s.power {
            1 => loc!("Battery", "Pilde"),
            2 => loc!("AC", "Prizde"),
            _ => loc!("Power unknown", "Güç kaynağı belirsiz"),
        };
        let mode = if self.context.imminent(s, now) {
            loc!("RAM risk ~15s", "Yaklaşık 15 sn içinde bellek riski")
        } else if s.available <= s.reserve(self.dip(predicted)) {
            loc!(
                "At or below forecast reserve",
                "Öngörülen bellek sınırında veya altında"
            )
        } else if self.busy(now) {
            loc!("Recent CPU load high", "Son işlemci yükü yüksek")
        } else {
            loc!(
                "Above forecast reserve",
                "Öngörülen bellek sınırının üzerinde"
            )
        };
        let context = self.context.title(now);
        let _ = local_write!(
            line,
            "{} | {} MiB | {} | {} | {} | reserve {} MiB",
            "{} | {} MiB | {} | {} | {} | ayrılan {} MiB",
            source,
            s.total,
            mode,
            context,
            self.context.disk_title(now),
            s.reserve(self.dip(predicted))
        );
    }
}
#[cfg(selftest)]
pub fn tests() -> bool {
    if !super::workload::tests() {
        return false;
    }
    let mut sim = Engine::default();
    sim.context.focus("code", 1);
    let mut x = Snapshot {
        total: 8000,
        available: 700,
        kernel: 1,
        ..Default::default()
    };
    for i in 1..=3 {
        sim.context.sample(x, i * 5000);
        if sim.context.protect(i * 5000) != (i == 3) {
            return false;
        }
        x.kernel += 100;
        x.available -= 80;
    }
    if sim.delay(x, 15001, 12000, None) != 6000 || sim.delay(x, 25000, 12000, None) != 12000 {
        return false;
    }
    sim.reset_interval();
    if sim.context.protect(15001) || sim.context.imminent(x, 15001) {
        return false;
    }
    let mut e = Engine::default();
    let mut p = Pattern::default();
    let mut s = Snapshot {
        total: 8000,
        available: 1200,
        kernel: 1,
        ..Default::default()
    };
    for i in 1..=5 {
        s.available -= 120;
        s.kernel += 100;
        s.idle += 10;
        e.sample(s, i * 1000, &mut p);
        if i < 5 && p.estimate().is_some() {
            return false;
        }
    }
    if p.estimate() != Some(120)
        || e.intervals != 4
        || e.delay(s, 5000, 9000, None) != 11000
        || e.delay(s, 36000, 9000, None) != 9000
    {
        return false;
    }
    s.available = 490;
    if e.delay(s, 5000, 9000, None) != 6000 || e.delay(s, 36000, 9000, Some(0)) != 9000 {
        return false;
    }
    s.total = 32000;
    if s.delay(9000, 0, false) != 3000 {
        return false;
    }
    s.available = 6000;
    s.power = 1;
    if s.delay(15000, 0, false) != 15000 || s.delay(9000, 0, false) != 11000 {
        return false;
    }
    e.reset_interval();
    e.sample(s, 6000, &mut p);
    e.sample(s, 130000, &mut p);
    for _ in 0..32 {
        p.learn(0);
    }
    e.intervals == 4
        && p.estimate().unwrap() < 10
        && Snapshot::default().delay(9000, 0, false) == 9000
}
