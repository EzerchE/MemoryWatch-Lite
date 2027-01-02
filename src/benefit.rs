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
    pub unsafe fn finish(&mut self, h: H, cpu: bool) -> (ResultKind, [u32; 2]) {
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
        *self = Self::default();
        (result, readings)
    }
    fn compare(&self, c: Point, cpu: bool) -> ResultKind {
        use ResultKind::*;
        let (a, b) = (self.start, self.boundary);
        let x = b.at.saturating_sub(a.at);
        let y = c.at.saturating_sub(b.at);
        if self.broken
            || a.at == 0
            || !(14500..=17500).contains(&x)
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
        if pre.abs_diff(post) > 20 || self.replies[0].stall {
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
        let extra = drop - (a.ram - b.ram) * y as i64 / x as i64;
        if drop <= -1024 && extra <= -1024 {
            Worse
        } else if drop >= 1024 && extra >= 1024 && c.system.available >= b.system.available {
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
        start: sample(100, 20000),
        boundary: sample(15100, 17000),
        ..Default::default()
    };
    let mut c = sample(25100, 15000);
    c.system.available += 128;
    if p.compare(c, false) != Flat || p.compare(c, true) != Unknown {
        return false;
    }
    c.ram -= 1024;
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
