//! Only per-slot outcomes and backoff survive restart. Only a completed, verified lease can earn credit.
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
    control: bool,
    born: u64,
    core: u32,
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

#[derive(Default, Clone, Copy)]
struct Lane {
    stamp: u32,
    risk: u8,
    counts: [u8; 3],
}
fn seconds() -> u32 {
    (utc_ms() / 1000).saturating_sub(13_222_742_400) as u32
}
impl Lane {
    fn live(self, now: u32) -> bool {
        self.stamp != 0 && now.wrapping_sub(self.stamp) < 14 * 86400
    }
    fn delay(self) -> u32 {
        [5, 15, 60, 120, 240][self.risk as usize]
    }
}
#[derive(Clone, Copy)]
struct Reference {
    t: Trial,
    result: ResultRow,
    span: u64,
    attempted: bool,
}
impl Reference {
    fn similar(self, f: Frame, slot: usize, born: u64, core: u32, p: Replies) -> bool {
        let a = self.t.frame;
        slot == self.t.slot
            && self.t.born == born
            && self.t.core.abs_diff(core) <= 20
            && a.zone == f.zone
            && a.power == f.power
            && a.events == f.events
            && a.temp.abs_diff(f.temp) <= 20
            && a.load.abs_diff(f.load) <= 10
            && a.mhz.abs_diff(f.mhz) * 10 <= a.mhz
            && (90000..=270000).contains(&f.at.saturating_sub(a.at))
            && self.t.before.comparable(p)
            && !p.stall
            && (self.t.before.sum / self.t.before.n).abs_diff(p.sum / p.n) <= 15
    }
    fn adjusted(self, t: Trial, end: Frame, c: ResultRow) -> Option<ResultRow> {
        if !self.similar(t.frame, t.slot, t.born, t.core, t.before)
            || self.span.abs_diff(end.at.saturating_sub(t.frame.at)) > 4000
            || t.during.stall
            || self.t.during.stall
        {
            return None;
        }
        let a = self.result;
        let mut r = ResultRow {
            temp: a.temp - c.temp,
            mhz: a.mhz - c.mhz,
            ms: a.ms - c.ms,
            ..Default::default()
        };
        let base = self.t.frame.mhz as i32;
        r.verdict = if a.verdict == 3 || r.temp >= 20 || r.mhz * 100 < -15 * base || r.ms >= 30 {
            3
        } else if a.verdict == 1 && r.temp <= -20 && r.mhz * 100 >= -5 * base && r.ms <= 10 {
            1
        } else {
            2
        };
        Some(r)
    }
}
#[derive(Default)]
pub(crate) struct Feedback {
    previous: Option<Frame>,
    replies: Replies,
    pending: Option<Trial>,
    lanes: [[Lane; COUNT]; 2],
    pub dirty: bool,
    matched: bool,
    reference: Option<Reference>,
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
        self.reference = None;
        self.previous = None;
        self.prior = Replies::default();
        self.replies = Replies::default();
        if self.pending.take().is_some() {
            self.last = ResultRow::default();
        }
    }
    pub fn save(&self, out: &mut [u8]) {
        let now = seconds();
        for (lane, b) in self.lanes.iter().flatten().zip(out.chunks_exact_mut(8)) {
            b.fill(0);
            if lane.live(now) {
                b[..4].copy_from_slice(&lane.stamp.to_le_bytes());
                b[4] = lane.risk;
                b[5..].copy_from_slice(&lane.counts);
            }
        }
    }
    pub fn load(&mut self, data: &[u8]) {
        let now = seconds();
        for (lane, b) in self.lanes.iter_mut().flatten().zip(data.chunks_exact(8)) {
            let x = Lane {
                stamp: u32::from_le_bytes(b[..4].try_into().unwrap()),
                risk: b[4],
                counts: [b[5], b[6], b[7]],
            };
            *lane = if x.risk <= 4 && x.live(now) {
                x
            } else {
                Lane::default()
            };
        }
    }
    #[cfg(history_probe)]
    pub fn fixture(&mut self, write: bool) -> bool {
        if write {
            self.lanes[1][3] = Lane {
                stamp: seconds(),
                risk: 3,
                counts: [2, 1, 4],
            };
        }
        let x = self.lanes[1][3];
        x.counts == [2, 1, 4] && x.risk == 3 && !self.allowed(3, 2) && self.allowed(3, 1)
    }
    pub fn allowed(&self, i: usize, power: u8) -> bool {
        if !(1..=2).contains(&power) {
            return false;
        }
        let x = self.lanes[(power - 1) as usize][i];
        let now = seconds();
        !x.live(now) || now - x.stamp >= x.delay() * 60
    }
    pub fn consume(&mut self) {
        if let Some(r) = self.reference.as_mut() {
            r.attempted = true;
        }
    }
    pub fn control(&self, i: usize, born: u64, core: u32) -> bool {
        self.reference
            .zip(self.previous)
            .is_some_and(|(r, f)| !r.attempted && r.similar(f, i, born, core, self.prior))
    }
    pub fn start(&mut self, i: usize, now: u64, born: u64, core: u32, control: bool) {
        if !control {
            self.reference = None;
            self.last = ResultRow::default();
            self.matched = false;
        }
        self.pending = self
            .previous
            .filter(|f| now.saturating_sub(f.at) <= 4000)
            .map(|frame| Trial {
                frame,
                before: self.prior,
                start: now,
                slot: i,
                born,
                core,
                control,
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
        let now = seconds();
        let lane = &mut self.lanes[(t.frame.power - 1) as usize][t.slot];
        if !lane.live(now) {
            *lane = Lane::default();
        }
        if t.control {
            let Some(reference) = self.reference.take() else {
                return;
            };
            let Some(net) = reference.adjusted(t, end, r) else {
                return;
            };
            r = net;
            self.matched = true;
            let n = &mut lane.counts[r.verdict as usize - 1];
            *n = n.saturating_add(1);
            // Raw adverse observations already raised caution at restoration.
            if reference.result.verdict != 3 {
                lane.risk = match r.verdict {
                    1 => lane.risk.saturating_sub(1),
                    2 => (lane.risk + 1).min(4),
                    _ => (lane.risk + 2).min(4),
                };
            }
        } else {
            self.matched = false;
            self.reference = Some(Reference {
                t,
                result: r,
                span: end.at - t.frame.at,
                attempted: false,
            });
            if r.verdict == 3 {
                lane.risk = (lane.risk + 2).min(4);
            }
        }
        lane.stamp = now;
        self.dirty = true;
        r.delay = lane.delay();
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
    pub fn summary(&self, t: &mut Text) {
        let now = seconds();
        let mut n = [0u32; 3];
        for x in self.lanes.iter().flatten().filter(|x| x.live(now)) {
            for (total, count) in n.iter_mut().zip(x.counts) {
                *total += count as u32;
            }
        }
        if n != [0; 3] {
            let _ = local_write!(
                t,
                "Thermal pairs | Favorable {} / Mixed {} / Adverse {}\n",
                "Isı çiftleri | Olumlu {} / Belirsiz {} / Olumsuz {}\n",
                n[0],
                n[1],
                n[2]
            );
        }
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
        let label = if !self.matched {
            loc!("Unmatched", "Eşleşme yok")
        } else {
            match r.verdict {
                1 => loc!("Net favorable", "Net olumlu"),
                2 => loc!("Net mixed", "Net belirsiz"),
                _ => loc!("Net adverse", "Net olumsuz"),
            }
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
    m.start(3, 32000, 99, 80, false);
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
    if m.matched
        || m.last.ms != 2
        || m.last.temp != -20
        || m.allowed(3, 2)
        || !m.allowed(3, 1)
        || !m.allowed(4, 2)
    {
        return false;
    }
    let Some(reference) = m.reference else {
        return false;
    };
    let mut c = t;
    c.control = true;
    c.frame.at += 120000;
    c.start += 120000;
    c.before.last += 120000;
    c.during.last += 120000;
    let end = Frame {
        at: b.at + 120000,
        ..b
    };
    if !reference.similar(c.frame, 3, 99, 80, c.before)
        || reference.similar(c.frame, 3, 98, 80, c.before)
        || reference.similar(c.frame, 3, 99, 101, c.before)
        || reference.similar(
            Frame {
                temp: 895,
                ..c.frame
            },
            3,
            99,
            80,
            c.before,
        )
        || reference.similar(
            Frame {
                power: 1,
                ..c.frame
            },
            3,
            99,
            80,
            c.before,
        )
        || reference.similar(
            Frame {
                at: 400000,
                ..c.frame
            },
            3,
            99,
            80,
            c.before,
        )
        || reference.similar(
            Frame {
                mhz: 2500,
                ..c.frame
            },
            3,
            99,
            80,
            c.before,
        )
    {
        return false;
    }
    // Both windows cool equally, so the intervention earns no credit.
    m.pending = Some(c);
    m.score(Some(end));
    if !m.matched || m.last.temp != 0 || m.last.verdict != 2 || m.last.delay != 15 {
        return false;
    }
    m.pending = Some(c);
    m.score(Some(end));
    if m.lanes[1][3].counts != [0, 1, 0] {
        return false;
    }
    m.pending = Some(t);
    m.score(Some(b));
    m.pending = Some(c);
    m.score(Some(Frame { temp: 870, ..end }));
    if m.last.verdict != 1 || m.last.delay != 5 || m.last.temp != -20 {
        return false;
    }
    m.pending = Some(t);
    m.score(Some(Frame { mhz: 2500, ..b }));
    if m.last.verdict != 3 || m.last.delay != 60 {
        return false;
    }
    m.pending = Some(c);
    m.score(Some(end));
    if m.last.delay != 60 || m.lanes[1][3].counts != [1, 1, 1] {
        return false;
    }
    let mut data = [0; COUNT * 16];
    m.save(&mut data);
    m.load(&data);
    if m.lanes[1][3].counts != [1, 1, 1] || m.allowed(3, 2) {
        return false;
    }
    let at = (COUNT + 3) * 8;
    data[at + 4] = 5;
    m.load(&data);
    if !m.allowed(3, 2) {
        return false;
    }
    data[at + 4] = 2;
    for stamp in [seconds() - 14 * 86400, seconds() + 3600] {
        data[at..at + 4].copy_from_slice(&stamp.to_le_bytes());
        m.load(&data);
        if !m.allowed(3, 2) {
            return false;
        }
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
