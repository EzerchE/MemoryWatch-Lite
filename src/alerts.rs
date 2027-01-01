// Bounded baseline from observed foreground intervals, never a polling loop.
#[derive(Default)]
pub struct Cpu {
    mean: u32,
    samples: u32,
    streak: u32,
    elapsed: u64,
    next: u64,
    pub pending: bool,
    pub count: u32,
}
impl Cpu {
    pub fn gap(&mut self) {
        self.elapsed = 0;
        self.streak = 0;
        self.pending = false;
    }
    pub fn sample(&mut self, now: u64, dt: u64, busy: u32) {
        if !(1000..=60000).contains(&dt) || busy > 100 {
            self.gap();
            return;
        }
        if self.samples >= 8 && busy >= 85 && busy * 100 >= self.mean + 2000 {
            self.streak = self.streak.saturating_add(1);
            self.elapsed = self.elapsed.saturating_add(dt);
            if self.streak >= 3 && self.elapsed >= 15000 && now >= self.next {
                self.pending = true;
                self.count = self.count.saturating_add(1);
                self.next = now + 1800000;
            }
        } else {
            self.gap();
        }
        self.samples = (self.samples + 1).min(32);
        // Slow adaptation limits the influence of a single burst.
        let n = if self.streak == 0 { self.samples } else { 32 };
        self.mean = (self.mean * (n - 1) + busy * 100 + n / 2) / n;
    }
    pub fn baseline(&self) -> Option<u32> {
        (self.samples >= 8).then_some(self.mean / 100)
    }
}
#[cfg(selftest)]
pub fn tests() -> bool {
    let mut a = Cpu::default();
    for i in 1..=8 {
        a.sample(i * 5000, 5000, 30);
    }
    if a.baseline() != Some(30) {
        return false;
    }
    for i in 9..=10 {
        a.sample(i * 5000, 5000, 99);
    }
    if a.pending {
        return false;
    }
    a.sample(55000, 5000, 97);
    if !a.pending || a.count != 1 {
        return false;
    }
    a.gap();
    for i in 12..=15 {
        a.sample(i * 5000, 5000, 99);
    }
    if a.pending {
        return false;
    }
    a.sample(2000000, 61000, 100);
    if a.pending {
        return false;
    }
    let mut heavy = Cpu::default();
    for i in 1..=32 {
        heavy.sample(i * 10000, 10000, 95);
    }
    heavy.count == 0 && !heavy.pending
}
