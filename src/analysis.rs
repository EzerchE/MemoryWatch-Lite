// A per-process rolling low-water mark avoids interpreting a one-off spike
// or a new renderer joining a browser group as a leak.
const FIVE: u64 = 300_000;
const MIN_IDLE: u64 = 180_000;
const COOLDOWN: u64 = 1_800_000;

#[derive(Copy, Clone, Default)]
struct Trend {
    floors: [u64; 6],
    bins: usize,
    start: u64,
    low: u64,
    samples: u32,
    signal: u64,
}
impl Trend {
    fn observe(&mut self, now: u64, commit: u64, gap: bool) -> u64 {
        if gap {
            *self = Self::default();
        }
        if self.samples == 0 {
            self.start = now;
            self.low = commit;
        }
        if now.saturating_sub(self.start) >= FIVE {
            if self.samples >= 8 {
                self.floors.rotate_left(1);
                self.floors[5] = self.low;
                self.bins += 1;
                self.signal = 0;
                if self.bins >= 6 && self.floors.windows(2).all(|v| v[1] >= v[0] + 8 * M) {
                    let gain = self.floors[5] - self.floors[0];
                    if gain >= 128 * M {
                        self.signal = gain;
                    }
                }
            } else {
                *self = Self::default();
            }
            self.start = now;
            self.samples = 0;
            self.low = commit;
        }
        self.samples += 1;
        self.low = self.low.min(commit);
        if self.low < self.floors[5] {
            self.signal = 0;
        }
        self.signal
    }
}
#[derive(Copy, Clone, Default)]
struct Outcome {
    attempted: bool,
    at: u64,
    before: u64,
    drop: u64,
    pending: bool,
    rebound: bool,
}
impl Outcome {
    fn eligible(&self, now: u64, idle: u64, low: bool, ws: u64) -> bool {
        low && idle >= MIN_IDLE
            && ws >= 2 * M
            && !self.rebound
            && !self.pending
            && (!self.attempted || now.saturating_sub(self.at) >= COOLDOWN)
    }
    fn follow(&mut self, now: u64, ws: u64, t: &mut Tot) {
        if !self.pending || now.saturating_sub(self.at) < 60_000 {
            return;
        }
        self.pending = false;
        if now - self.at > 95_000 {
            return;
        }
        let retained = self.drop.min(self.before.saturating_sub(ws));
        self.rebound |= retained <= self.drop / 2;
        t.checks += 1;
        t.retained += retained;
        t.returned += self.drop - retained;
    }
}

unsafe fn resident(h: H) -> Option<u64> {
    let mut m: Mem = zeroed();
    m.cb = size_of::<Mem>() as u32;
    if K32GetProcessMemoryInfo(h, &mut m, m.cb) == 0 {
        None
    } else {
        Some(m.private_ws as u64)
    }
}

// Recheck identity and activity on the actual quota handle. Limit this
// capability to a single eligible helper per sampling pass.
unsafe fn reclaim(s: &mut Slot, now: u64, t: &mut Tot) {
    let h = OpenProcess(0x1100, 0, s.pid);
    if h == 0 {
        t.denied += 1;
        return;
    }
    let mut io = [0u64; 6];
    if GetProcessIoCounters(h, io.as_mut_ptr()) != 0
        && io[0] + io[1] + io[2] == s.io
        && times(h) == Some((s.born, s.cpu))
    {
        if let Some(before) = resident(h) {
            if before >= 2 * M {
                s.outcome.attempted = true;
                s.outcome.at = now;
                if K32EmptyWorkingSet(h) != 0 {
                    t.trims += 1;
                    if let Some(after) = resident(h) {
                        let drop = before.saturating_sub(after);
                        s.outcome.before = before;
                        s.outcome.drop = drop;
                        s.outcome.pending = true;
                        t.drop += drop;
                    } else {
                        t.denied += 1
                    }
                } else {
                    t.denied += 1
                }
            }
        }
    }
    CloseHandle(h);
}
fn analysis_tests() -> bool {
    let mut trend = Trend::default();
    let mut spike = Trend::default();
    let mut gc = Trend::default();
    let mut gap = Trend::default();
    for i in 0..=60u64 {
        let n = i * 30_000;
        let rising = (100 + 6 * i) * M;
        let a = trend.observe(n, rising, false);
        if (i < 60 && a != 0) || (i == 60 && a != 300 * M) {
            return false;
        }
        if spike.observe(n, if i == 32 { 600 * M } else { 100 * M }, false) > 0 {
            return false;
        }
        if gc.observe(n, (100 + i % 10 * 30) * M, false) > 0 {
            return false;
        }
        if gap.observe(n, rising, i == 40) > 0 {
            return false;
        }
    }
    if trend.observe(61 * 30_000, 80 * M, false) != 0 {
        return false;
    }
    let mut out = Outcome::default();
    if out.eligible(0, MIN_IDLE, false, 4 * M)
        || out.eligible(0, MIN_IDLE - 1, true, 4 * M)
        || out.eligible(0, MIN_IDLE, true, M)
        || !out.eligible(0, MIN_IDLE, true, 2 * M)
    {
        return false;
    }
    let mut t = Tot::default();
    out.attempted = true;
    out.pending = true;
    out.before = 10 * M;
    out.drop = 8 * M;
    out.follow(30_000, M, &mut t);
    if t.checks != 0 {
        return false;
    }
    out.follow(60_000, 9 * M, &mut t);
    if t.retained != M || t.returned != 7 * M || out.eligible(COOLDOWN, MIN_IDLE, true, 5 * M) {
        return false;
    }
    out.rebound = false;
    !out.eligible(COOLDOWN - 1, MIN_IDLE, true, 4 * M)
        && out.eligible(COOLDOWN, MIN_IDLE, true, 4 * M)
}
