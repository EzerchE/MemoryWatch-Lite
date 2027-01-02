//! Thermal feedback stays in RAM. Only a completed, verified lease can earn credit.
use super::*;

#[derive(Clone, Copy, Default)]
struct Frame {
    at: u64,
    zone: u32,
    temp: u32,
    mhz: u32,
    load: u32,
    power: u8,
    events: u32,
}
impl Frame {
    fn read(e: &energy::Energy, now: u64) -> Option<Self> {
        let (ac, dc, temp, ..) = e.status(now);
        if ac == dc || temp == 0 || e.zone_id == 0 {
            return None;
        }
        Some(Self {
            at: now,
            zone: e.zone_id,
            temp,
            mhz: e.interval_mhz?,
            load: e.load?,
            power: if ac { 2 } else { 1 },
            events: e.power_events,
        })
    }
    fn matches(self, next: Self) -> bool {
        (15000..=30000).contains(&next.at.saturating_sub(self.at))
            && self.zone == next.zone
            && self.events == next.events
            && self.power == next.power
            && self.load.abs_diff(next.load) <= 10
            && self.mhz > 0
            && next.mhz > 0
    }
}
#[derive(Default, Clone, Copy)]
struct Replies {
    window: H,
    pid: u32,
    n: u32,
    sum: u32,
    last: u64,
    mixed: bool,
    stall: bool,
}
impl Replies {
    fn add(&mut self, w: H, p: u32, at: u64, ms: u64, stall: bool) {
        if self.n > 0 && (w, p) != (self.window, self.pid) {
            self.mixed = true;
        }
        self.window = w;
        self.pid = p;
        self.last = at;
        self.stall |= stall;
        self.n = self.n.saturating_add(1);
        self.sum = self.sum.saturating_add(ms.min(500) as u32);
    }
    fn comparable(self, b: Self) -> bool {
        self.n >= 2
            && b.n >= 2
            && !self.mixed
            && !b.mixed
            && self.window != 0
            && self.pid != 0
            && (self.window, self.pid) == (b.window, b.pid)
            && !self.stall
    }
}

#[derive(Default, Clone, Copy)]
struct Trial {
    frame: Frame,
    before: Replies,
    during: Replies,
    start: u64,
    slot: usize,
    done: bool,
}
#[derive(Default, Clone, Copy)]
struct ResultRow {
    temp: i32,
    mhz: i32,
    ms: i32,
    verdict: u8,
    delay: u32,
}
impl Trial {
    fn compare(self, end: Frame) -> Option<ResultRow> {
        let a = self.frame;
        let (b, d) = (self.before, self.during);
        if !self.done
            || !a.matches(end)
            || !b.comparable(d)
            || self.start.saturating_sub(b.last) > 6000
            || d.last < self.start
            || d.last > self.start + 8000
        {
            return None;
        }
        let temp = end.temp as i32 - a.temp as i32;
        let mhz = end.mhz as i32 - a.mhz as i32;
        let ms = (d.sum / d.n) as i32 - (b.sum / b.n) as i32;
        let verdict = if d.stall || ms >= 30 || end.mhz * 100 < a.mhz * 85 || temp >= 20 {
            3
        } else if temp <= -20 && end.mhz * 100 >= a.mhz * 95 && ms <= 10 {
            1
        } else {
            2
        };
        Some(ResultRow {
            temp,
            mhz,
            ms,
            verdict,
            delay: 0,
        })
    }
}

#[derive(Default)]
pub(crate) struct Feedback {
    previous: Option<Frame>,
    replies: Replies,
    pending: Option<Trial>,
    // Independent backoff deadlines per recognized app and power source.
    blocked: [[u64; COUNT]; 2],
    risk: [[u8; COUNT]; 2],
    last: ResultRow,
    #[cfg(qa)]
    pub pairs: u32,
    prior: Replies,
}
impl Feedback {
    pub fn reply(&mut self, w: H, p: u32, at: u64, ms: u64, stall: bool) {
        self.replies.add(w, p, at, ms, stall);
        if let Some(t) = self.pending.as_mut() {
            if !t.done && at >= t.start && at <= t.start + 8000 {
                t.during.add(w, p, at, ms, stall);
            }
        }
    }
    pub fn interrupt(&mut self) {
        self.previous = None;
        self.prior = Replies::default();
        self.replies = Replies::default();
        if self.pending.take().is_some() {
            self.last = ResultRow::default();
        }
    }
    pub fn allowed(&self, i: usize, power: u8, now: u64) -> bool {
        (1..=2).contains(&power) && now >= self.blocked[(power - 1) as usize][i]
    }
    pub fn start(&mut self, i: usize, now: u64) {
        self.last = ResultRow::default();
        self.pending = self
            .previous
            .filter(|f| now.saturating_sub(f.at) <= 4000)
            .map(|frame| Trial {
                frame,
                before: self.prior,
                start: now,
                slot: i,
                ..Default::default()
            });
    }
    pub fn restored(&mut self, ok: bool) {
        if let Some(t) = self.pending.as_mut() {
            if ok {
                t.done = true;
            } else {
                self.pending = None;
            }
        }
    }
    fn score(&mut self, next: Option<Frame>) {
        let Some(t) = self.pending.take() else { return };
        let Some(end) = next else { return };
        let Some(mut r) = t.compare(end) else { return };
        let risk = &mut self.risk[(t.frame.power - 1) as usize][t.slot];
        *risk = match r.verdict {
            1 => risk.saturating_sub(1),
            2 => (*risk + 1).min(4),
            _ => (*risk + 2).min(4),
        };
        r.delay = [5, 15, 60, 120, 240][*risk as usize];
        self.blocked[(t.frame.power - 1) as usize][t.slot] = end.at + r.delay as u64 * 60000;
        self.last = r;
    }
    pub fn sample(&mut self, e: &energy::Energy, now: u64) {
        let next = Frame::read(e, now);
        self.score(next);
        #[cfg(qa)]
        {
            // Read-only desktop coverage. These pairs never update the policy.
            if let (Some(a), Some(b)) = (self.previous, next) {
                if a.matches(b) && self.prior.comparable(self.replies) {
                    self.pairs += 1;
                }
            }
        }
        self.prior = self.replies;
        self.previous = next;
        self.replies = Replies::default();
    }
    pub fn describe(&self, t: &mut Text) {
        let r = self.last;
        if r.verdict == 0 {
            let _ = writeln!(
                t,
                "{}",
                loc!(
                    "Heat effect pending or inconclusive",
                    "Isı etkisi için yeterli veri yok"
                )
            );
            return;
        }
        let label = match r.verdict {
            1 => loc!("Favorable", "Olumlu"),
            2 => loc!("Mixed", "Belirsiz"),
            _ => loc!("Adverse", "Olumsuz"),
        };
        let sign = if r.temp < 0 { "-" } else { "+" };
        let v = r.temp.unsigned_abs();
        let _ = local_write!(
            t,
            "Heat {} | {}{}.{} °C | {:+} MHz | Reply {:+} ms | Wait {} min\n",
            "Isı {} | {}{},{} °C | {:+} MHz | Yanıt {:+} ms | Bekle {} dk\n",
            label,
            sign,
            v / 10,
            v % 10,
            r.mhz,
            r.ms,
            r.delay
        );
    }
}

#[cfg(bg_probe)]
#[inline(never)]
pub(super) fn tests() -> bool {
    let mut m = Feedback::default();
    let a = Frame {
        at: 30000,
        zone: 5,
        temp: 870,
        mhz: 3000,
        load: 35,
        power: 2,
        events: 1,
    };
    let b = Frame {
        at: 45000,
        temp: 850,
        ..a
    };
    m.previous = Some(a);
    m.prior.add(4, 5, 26000, 10, false);
    m.prior.add(4, 5, 29000, 10, false);
    m.start(3, 32000);
    m.reply(4, 5, 33000, 11, false);
    m.reply(4, 5, 37000, 13, false);
    let Some(t) = m.pending else { return false };
    if t.compare(b).is_some() {
        return false;
    }
    m.restored(true);
    let Some(t) = m.pending else { return false };
    if [
        Frame { power: 1, ..b },
        Frame { events: 2, ..b },
        Frame { zone: 4, ..b },
        Frame { load: 46, ..b },
        Frame { at: 61000, ..b },
        Frame { mhz: 0, ..b },
    ]
    .iter()
    .any(|f| t.compare(*f).is_some())
    {
        return false;
    }
    m.score(Some(b));
    if m.last.verdict != 1 || m.last.ms != 2 || m.last.temp != -20 || !m.allowed(3, 2, 345000) {
        return false;
    }
    m.pending = Some(t);
    m.score(Some(Frame { mhz: 2500, ..b }));
    if m.last.verdict != 3
        || m.allowed(3, 2, 3644999)
        || !m.allowed(3, 2, 3645000)
        || !m.allowed(3, 1, 45001)
        || !m.allowed(4, 2, 45001)
    {
        return false;
    }
    m.pending = Some(t);
    m.score(Some(Frame { mhz: 2500, ..b }));
    if m.last.delay != 240 {
        return false;
    }
    m.pending = Some(t);
    m.score(Some(b));
    if m.last.delay != 120 {
        return false;
    }
    let mut s = t;
    s.during.sum = 80;
    if s.compare(b).map(|r| r.verdict) != Some(3) {
        return false;
    }
    s.during.pid = 7;
    if s.compare(b).is_some() || t.compare(Frame { temp: 865, ..b }).map(|r| r.verdict) != Some(2) {
        return false;
    }
    m.pending = Some(t);
    m.restored(false);
    m.pending.is_none()
}
