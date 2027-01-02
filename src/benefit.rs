//! Compare adjacent windows of one lease. No extra wakeups or retained process IDs.
use super::*;
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    #[default]
    Unknown,
    Better,
    Flat,
    Worse,
}
#[derive(Default, Clone, Copy)]
struct Point {
    at: u64,
    ram: i64,
    faults: u32,
    window: H,
    system: performance::Snapshot,
}
impl Point {
    unsafe fn read(h: H) -> Self {
        let mut m: Mem = zeroed();
        m.cb = size_of::<Mem>() as u32;
        if K32GetProcessMemoryInfo(h, &mut m, m.cb) == 0 || m.private_ws == 0 {
            return Self::default();
        }
        Self {
            at: GetTickCount64(),
            ram: (m.private_ws / 1024) as i64,
            faults: m.faults,
            window: focus::GetForegroundWindow(),
            system: performance::read(),
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Replies {
    sum: u32,
    n: u32,
    stall: bool,
}
impl Replies {
    fn mean(self) -> Option<u32> {
        if self.n < 3 {
            None
        } else {
            Some(self.sum / self.n)
        }
    }
}
#[derive(Default)]
pub struct Pair {
    idle: Point,
    start: Point,
    boundary: Point,
    replies: [Replies; 2],
    broken: bool,
}
impl Pair {
    pub unsafe fn begin(&mut self, h: H) {
        *self = Self {
            start: Point::read(h),
            ..Default::default()
        };
    }
    // Preserve the initial quiet trend, then start a separate untreated window.
    pub unsafe fn control(&mut self, h: H) {
        self.idle = self.start;
        self.start = Point::read(h);
        self.broken |= self.replies[0].stall || self.idle.window != self.start.window;
        self.replies = Default::default();
    }
    // Suppress exploratory changes when the control already looks unstable.
    fn stable(&self, b: Point, cpu: bool) -> bool {
        let a = self.start;
        !self.broken && self.idle.at != 0 && a.at != 0 && a.window != 0
            && (14500..=17500).contains(&a.at.saturating_sub(self.idle.at))
            && (9500..=12000).contains(&b.at.saturating_sub(a.at))
            && a.window == b.window && a.system.power != 0
            && self.idle.system.power == a.system.power && a.system.power == b.system.power
            && a.system.total != 0 && a.system.total == b.system.total
            && b.system.available.abs_diff(a.system.available) <= (a.system.total / 40).clamp(64,512)
            && b.faults.checked_sub(a.faults).is_some_and(|n| n <= 64)
            && !self.replies[0].stall
            && if cpu { self.replies[0].mean().is_some_and(|ms| ms >= 32) }
               else { a.ram.abs_diff(b.ram) < 1024 }
    }
    pub unsafe fn ready(&self, h: H, cpu: bool) -> bool {
        self.stable(Point::read(h),cpu)
    }
    pub unsafe fn mark(&mut self, h: H) {
        self.boundary = Point::read(h);
    }
    pub fn reference(&self) -> followup::Baseline {
        followup::Baseline {
            kib: self.boundary.ram.min(u32::MAX as i64) as u32,
            power: self.boundary.system.power,
        }
    }
    pub fn focus(&mut self, w: H) {
        if self.start.at != 0 && self.start.window != w {
            self.broken = true;
        }
    }
    pub fn reply(&mut self, w: H, ms: u64, stall: bool) {
        if self.start.at == 0 {
            return;
        }
        self.focus(w);
        let r = &mut self.replies[(self.boundary.at != 0) as usize];
        r.stall |= stall;
        r.sum = r.sum.saturating_add(ms.min(450) as u32);
        r.n = r.n.saturating_add(1);
    }
    pub unsafe fn finish(&mut self, h: H, cpu: bool) -> (ResultKind, [u32; 2], Option<i64>) {
        let end = Point::read(h);
        let result = self.compare(end, cpu);
        let readings = if result == ResultKind::Unknown {
            [0; 2]
        } else if cpu {
            self.replies[0].mean().zip(self.replies[1].mean())
                .map_or([0; 2], |(a,b)| [a,b])
        } else {
            [self.boundary.ram as u32, end.ram as u32]
        };
        let delta = if result == ResultKind::Unknown { None }
            else if cpu {
                self.replies[0].mean().zip(self.replies[1].mean())
                    .map(|(a,b)| a as i64 - b as i64)
            } else { Some(self.net(end)) };
        *self = Self::default();
        (result, readings, delta)
    }
    // Positive means less resident memory than extrapolating the control.
    fn net(&self, c: Point) -> i64 {
        let (a,b) = (self.start,self.boundary);
        (b.ram - c.ram) - (a.ram - b.ram) * (c.at - b.at) as i64 / (b.at - a.at) as i64
    }
    fn compare(&self, c: Point, cpu: bool) -> ResultKind {
        use ResultKind::*;
        let (a, b) = (self.start, self.boundary);
        let x = b.at.saturating_sub(a.at);
        let y = c.at.saturating_sub(b.at);
        if self.broken
            || a.at == 0
            || self.idle.at == 0
            || !(14500..=17500).contains(&a.at.saturating_sub(self.idle.at))
            || self.idle.system.power != a.system.power
            || self.idle.system.total != a.system.total
            || self.idle.window != a.window
            || !(9500..=12000).contains(&x)
            || x.abs_diff(y) > 1500
            || a.system.available.abs_diff(b.system.available) > (a.system.total / 40).clamp(64,512)
            || !(9500..=12000).contains(&y)
            || a.window == 0
            || a.window != b.window
            || b.window != c.window
            || a.system.total == 0
            || a.system.total != b.system.total
            || b.system.total != c.system.total
            || a.system.power == 0
            || a.system.power != b.system.power
            || b.system.power != c.system.power
            || a.faults > b.faults
            || b.faults > c.faults
        {
            return Unknown;
        }
        let (Some(pre), Some(post)) = (b.system.load(a.system), c.system.load(b.system)) else {
            return Unknown;
        };
        if pre.abs_diff(post) > 15 || self.replies[0].stall {
            return Unknown;
        }
        let latency = self.replies[0].mean().zip(self.replies[1].mean());
        if self.replies[1].stall
            || latency.is_some_and(|(p, q)| q >= p + 32)
            || (c.faults - b.faults) as u64 * x > (b.faults - a.faults) as u64 * y + 64 * x
        {
            return Worse;
        }
        if cpu {
            return match latency {
                None => Unknown,
                Some((p, q)) if p >= q + 32 && post >= 60 => Better,
                _ => Flat,
            };
        }
        // Only credit an actual drop exceeding the untreated trend by >= 1 MiB.
        let drop = b.ram - c.ram;
        let extra = self.net(c);
        let idle_drop = (self.idle.ram - a.ram) * y as i64 / (a.at - self.idle.at) as i64;
        if drop <= -1024 && extra <= -1024 {
            Worse
        } else if drop >= 1024 && extra >= 1024 && drop - idle_drop >= 1024 && c.system.available >= b.system.available {
            Better
        } else {
            Flat
        }
    }
}
#[cfg(bg_probe)]
pub fn tests() -> bool {
    use ResultKind::*;
    let sample = |at: u64, ram| {
        let mut system = performance::Snapshot::default();
        system.total = 8192;
        system.available = 256;
        system.kernel = at;
        system.power = 1;
        Point {
            at,
            ram,
            window: 1,
            system,
            ..Default::default()
        }
    };
    let mut p = Pair {
        idle: sample(100, 23000),
        start: sample(15100, 19000),
        boundary: sample(25100, 17000),
        ..Default::default()
    };
    let mut control = p.boundary;
    if p.stable(control,false) || p.stable(control,true) {return false;}
    control.ram = p.start.ram;
    if !p.stable(control,false) {return false;}
    p.replies[0] = Replies {n:3,sum:96,stall:false};
    if !p.stable(control,true) {return false;}
    control.faults = 65;
    if p.stable(control,true) {return false;}
    p.replies[0] = Replies::default();
    let mut c = sample(35100, 15000);
    c.system.available += 128;
    if p.compare(c, false) != Flat || p.compare(c, true) != Unknown {
        return false;
    }
    if p.net(c) != 0 {return false;}
    c.ram -= 1024;
    if p.net(c) != 1024 || p.compare(c,false) != Flat {return false;}
    p.idle.ram = 22000;
    p.start.system.available += 300;
    if p.compare(c,false) != Unknown {return false;}
    p.start.system.available -= 300;
    c.at += 1700;
    if p.compare(c,false) != Unknown {return false;}
    c.at -= 1700;
    if p.compare(c, false) != Better {
        return false;
    }
    c.faults = 65;
    if p.compare(c, false) != Worse {
        return false;
    }
    c.faults = 0;
    c.system.power = 2;
    if p.compare(c, false) != Unknown {
        return false;
    }
    c.system.power = 1;
    p.replies[0] = Replies {
        n: 3,
        sum: 150,
        stall: false,
    };
    for _ in 0..3 {
        p.reply(1, 5, false);
    }
    if p.compare(c, true) != Better {
        return false;
    }
    p.reply(1, 200, true);
    if p.compare(c, true) != Worse {
        return false;
    }
    p.focus(2);
    p.compare(c, false) == Unknown
}
