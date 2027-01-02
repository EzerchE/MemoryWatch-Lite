//! Bounded online calibration. Windows thermal reasons are the only labels.
//! Persist aggregates, never a live alarm, open forecast or zone name.
use super::*;
const SIZE: usize = 18;
pub const BYTES: usize = SIZE * 4;

#[derive(Default, Copy, Clone)]
struct Profile {
    key: u32,
    day: u32,
    mean: u16,
    events: u8,
    bias: i8,
    hit: u16,
    false_alarm: u16,
    missed: u16,
}
impl Profile {
    fn valid(&self, today: u32) -> bool {
        self.key != 0
            && today >= self.day
            && today - self.day < 30
            && (-4..=4).contains(&self.bias)
            && ((self.events == 0 && self.mean == 0)
                || (self.events > 0 && (500..=1200).contains(&self.mean)))
    }
    fn threshold(&self) -> u32 {
        let base = if self.events >= 3 {
            self.mean as i32
        } else {
            850
        };
        // Negative feedback adjusts the warning by at most four degrees.
        (base.min(850) + 10 * self.bias as i32).clamp(650, 850) as u32
    }
    fn onset(&mut self, t: u32) {
        if !(500..=1200).contains(&t) {
            return;
        }
        let w = self.events.min(7) as u32;
        self.mean = ((self.mean as u32 * w + t + (w + 1) / 2) / (w + 1)) as u16;
        self.events = self.events.saturating_add(1);
    }
    fn score(&mut self, alarm: bool, limited: bool) {
        if self.hit.max(self.false_alarm).max(self.missed) >= 32768 {
            self.hit /= 2;
            self.false_alarm /= 2;
            self.missed /= 2;
        }
        if !alarm {
            self.missed += 1;
            self.bias = (self.bias - 1).max(-4);
        } else if limited {
            self.hit += 1;
        } else {
            self.false_alarm += 1;
            self.bias = (self.bias + 1).min(4);
        }
    }
}

#[derive(Default)]
pub struct Heat {
    profiles: [Profile; 4],
    key: u32,
    last: u64,
    temp: u32,
    slope: u32,
    clean: u8,
    pending: u64,
    slot: usize,
    pub risk: bool,
    pub reason: Option<u32>,
    pub checks: u32,
    pub warnings: u32,
    pub limited: u32,
    pub skipped: u32,
    pub dirty: bool,
}
impl Heat {
    pub fn save(&self, out: &mut [u8]) {
        for (p, b) in self.profiles.iter().zip(out.chunks_exact_mut(SIZE)) {
            b[..4].copy_from_slice(&p.key.to_le_bytes());
            b[4..8].copy_from_slice(&p.day.to_le_bytes());
            b[8..10].copy_from_slice(&p.mean.to_le_bytes());
            b[10] = p.events;
            b[11] = p.bias as u8;
            b[12..14].copy_from_slice(&p.hit.to_le_bytes());
            b[14..16].copy_from_slice(&p.false_alarm.to_le_bytes());
            b[16..18].copy_from_slice(&p.missed.to_le_bytes());
        }
    }
    pub fn load(&mut self, b: &[u8], today: u32) {
        for (p, r) in self.profiles.iter_mut().zip(b.chunks_exact(SIZE)) {
            let short = |i: usize| u16::from_le_bytes([r[i], r[i + 1]]);
            let v = Profile {
                key: u32::from_le_bytes(r[..4].try_into().unwrap()),
                day: u32::from_le_bytes(r[4..8].try_into().unwrap()),
                mean: short(8),
                events: r[10],
                bias: r[11] as i8,
                hit: short(12),
                false_alarm: short(14),
                missed: short(16),
            };
            if v.valid(today) {
                *p = v;
            }
        }
    }
    pub fn reset(&mut self) {
        if self.pending != 0 {
            self.skipped += 1;
        }
        self.pending = 0;
        self.clean = 0;
        self.last = 0;
        self.key = 0;
        self.slope = 0;
        self.risk = false;
        self.reason = None;
    }
    pub fn throttled(&self) -> bool {
        self.reason.is_some_and(|x| x & 1 != 0)
    }
    fn active(&self) -> Profile {
        let p = self.profiles[self.slot];
        if p.key == self.key {
            p
        } else {
            Profile::default()
        }
    }
    pub fn metrics(&self) -> (u32, u8, u16, u16, u16) {
        let p = self.active();
        (p.threshold(), p.events, p.hit, p.false_alarm, p.missed)
    }
    pub fn describe(&self, t: &mut Text) {
        let (limit, n, h, f, m) = self.metrics();
        let total = h as u32 + f as u32;
        if total > 0 {
            let _ = local_write!(
                t,
                "Precision {}% | ",
                "İsabet %{} | ",
                (100 * h as u32 + total / 2) / total
            );
        }
        let _ = local_write!(
            t,
            "Forecast {}.{}°C | {} onsets | Hits {} / False {} / Missed {}\n",
            "Tahmin eşiği {},{}°C | {} olay | İsabet {} / Yanlış {} / Kaçan {}\n",
            limit / 10,
            limit % 10,
            n,
            h,
            f,
            m
        );
    }
    pub fn sample(
        &mut self,
        now: u64,
        key: u32,
        t: u32,
        cpu: Option<u32>,
        reason: Option<u32>,
        local: Option<u32>,
        dc: Option<bool>,
        today: u32,
    ) {
        let start = if dc == Some(true) { 2 } else { 0 };
        let dt = now.saturating_sub(self.last);
        if self.key != key
            || !(15000..=45000).contains(&dt)
            || self.slot / 2 != start / 2
            || t == 0
            || dc.is_none()
        {
            self.reset()
        }
        self.reason = reason;
        self.checks += reason.is_some() as u32;
        self.limited += self.throttled() as u32;
        if t == 0 || key == 0 || dc.is_none() {
            self.key = 0;
            return;
        }
        self.key = key;
        let pair = &mut self.profiles[start..start + 2];
        for p in pair.iter_mut() {
            if p.key != 0 && !p.valid(today) {
                *p = Profile::default();
            }
        }
        self.slot = start
            + pair
                .iter()
                .position(|p| p.key == key)
                .unwrap_or((pair[1].day < pair[0].day) as usize);
        let rate = if self.last != 0 && t > self.temp {
            (t - self.temp) * 60000 / dt as u32
        } else {
            0
        };
        let trend = rate.min(self.slope);
        // Score one forecast per horizon. Gaps, electrical limits, unmatched
        // reasons and an onset straddling the deadline are censored.
        let label = match (reason, local) {
            (Some(0), Some(0)) => Some(false),
            (Some(1), Some(1)) => Some(true),
            _ => None,
        };
        let onset = label == Some(true) && self.clean > 0;
        let mut score = None;
        if self.pending != 0 {
            if label.is_none() || (onset && now > self.pending) {
                self.skipped += 1;
                self.pending = 0;
            } else if onset || now >= self.pending {
                score = Some(true);
                self.pending = 0;
            }
        } else if onset && self.clean >= 3 {
            score = Some(false)
        }
        if onset || score.is_some() {
            let p = &mut self.profiles[self.slot];
            if p.key != key {
                *p = Profile {
                    key,
                    ..Profile::default()
                };
            }
            p.day = today;
            if onset {
                p.onset(t)
            }
            if let Some(alarm) = score {
                p.score(alarm, onset)
            }
            self.dirty = true;
        }
        self.clean = if label == Some(false) {
            self.clean.saturating_add(1)
        } else {
            0
        };
        let p = self.active();
        let limit = p.threshold();
        // Keep the independent 85 C guard. False alarms also narrow the
        // extrapolation window when the default threshold cannot rise.
        let horizon = 60 - 5 * p.bias.max(0) as u32;
        self.risk = reason.unwrap_or(0) == 0
            && t >= limit - 100
            && t < 850
            && cpu.is_some_and(|n| n >= 35)
            && trend >= 20
            && t + trend * horizon / 60 >= limit;
        if self.risk && self.pending == 0 && self.clean >= 3 {
            self.pending = now + 60000;
        }
        self.warnings += self.risk as u32;
        self.last = now;
        self.temp = t;
        self.slope = rate;
    }
}

#[cfg(stall_probe)]
#[inline(never)]
pub fn tests() -> bool {
    let mut h = Heat::default();
    let mut now = 0;
    let mut tick = |h: &mut Heat, t, r| {
        now += 15000;
        h.sample(now, 7, t, Some(50), Some(r), Some(r), Some(false), 100);
    };
    for _ in 0..3 {
        for t in [720, 710, 730] {
            tick(&mut h, t, 0)
        }
        tick(&mut h, 780, 1);
        tick(&mut h, 790, 1);
    }
    if h.metrics() != (750, 3, 0, 0, 3) {
        return false;
    }
    for t in [690, 710, 730] {
        tick(&mut h, t, 0)
    }
    if !h.risk {
        return false;
    }
    tick(&mut h, 770, 1);
    for t in [690, 710, 730, 720, 710, 710, 710] {
        tick(&mut h, t, 0)
    }
    if h.metrics() != (758, 4, 1, 1, 3) {
        return false;
    }
    for t in [690, 710, 730] {
        tick(&mut h, t, 0)
    }
    tick(&mut h, 750, 2);
    if h.skipped != 1 || h.throttled() {
        return false;
    }
    let mut buf = [0; BYTES];
    h.save(&mut buf);
    let mut restored = Heat::default();
    restored.load(&buf, 101);
    restored.sample(1000, 7, 730, None, Some(0), Some(0), Some(false), 101);
    if restored.metrics() != h.metrics() || restored.risk {
        return false;
    }
    restored.sample(16000, 7, 780, None, Some(1), Some(0), Some(false), 101);
    if restored.metrics() != h.metrics() || !restored.throttled() {
        return false;
    }
    restored.sample(31000, 7, 780, None, Some(0), Some(0), Some(true), 101);
    if restored.metrics() != (850, 0, 0, 0, 0) {
        return false;
    }
    restored.sample(200000, 7, 780, None, Some(1), Some(1), Some(false), 130);
    restored.metrics() == (850, 0, 0, 0, 0) && !restored.risk
}
