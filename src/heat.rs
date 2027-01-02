//! Bounded online calibration. Windows thermal reasons are the only labels.
//! Persist aggregates, never a live alarm, open forecast or zone name.
use super::*;
const SIZE: usize = 20;
pub const LEGACY: usize = 18 * 4;
// Wilson lower bound with z=2, rounded down to a whole percent.
// This is an evidence score for observed outcomes, not a per-event probability.
fn lower(hits: u32, n: u32) -> u32 {
    if n == 0 || hits > n {
        return 0;
    }
    let (n, h) = (n as u64, hits as u64);
    let (mut lo, mut hi) = (0, 100);
    while hi - lo > 1 {
        let q = (lo + hi) / 2;
        if h * 100 >= q * n && (h * 100 - q * n).pow(2) >= 4 * n * q * (100 - q) {
            lo = q
        } else {
            hi = q
        }
    }
    lo as u32
}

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
    // Last eight resolved disagreements, one bit per safe deferral.
    mask: u8,
    trials: u8,
    blocked: bool, // Session-only veto after a missed onset.
}
impl Profile {
    fn compare(&mut self, safe: bool) {
        self.mask = (self.mask << 1) | safe as u8;
        self.trials = (self.trials + 1).min(8);
    }
    fn ready(&self) -> bool {
        !self.blocked && self.trials == 8 && lower(self.mask.count_ones(), self.trials as u32) >= 65
    }
    fn valid(&self, today: u32) -> bool {
        self.key != 0
            && self.trials <= 8
            && self.mask.count_ones() <= self.trials as u32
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
    previous_load: Option<u32>,
    mhz: Option<u32>,
    defer_until: u64,
    comparing: u64,
    repeated: bool,
    pub compared: u32,
    pub rejected: u32,
    pub censored: u32,
    pub filtered: u32,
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
            b[18] = p.mask;
            b[19] = p.trials;
        }
    }
    pub fn load(&mut self, b: &[u8], today: u32) {
        let width = match b.len() {
            LEGACY => 18,
            BYTES => SIZE,
            _ => return,
        };
        for (p, r) in self.profiles.iter_mut().zip(b.chunks_exact(width)) {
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
                mask: r.get(18).copied().unwrap_or(0),
                trials: r.get(19).copied().unwrap_or(0),
                blocked: false,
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
        self.censored += (self.comparing != 0) as u32;
        self.comparing = 0;
        self.repeated = false;
        self.clean = 0;
        self.last = 0;
        self.key = 0;
        self.slope = 0;
        self.mhz = None;
        self.previous_load = None;
        self.defer_until = 0;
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
    pub fn evidence(&self) -> (u32, u32, u32, bool) {
        let p = self.active();
        let wins = p.mask.count_ones();
        (
            wins,
            p.trials as u32,
            lower(wins, p.trials as u32),
            p.ready(),
        )
    }
    pub fn describe(&self, t: &mut Text) {
        let (limit, n, h, f, m) = self.metrics();
        if let Some(v) = self.mhz {
            let _ = local_write!(
                t,
                "CPU avg {} MHz | Deferred {}\n",
                "CPU ort. {} MHz | Ertelenen {}\n",
                v,
                self.filtered
            );
        } else {
            let _ = local_write!(
                t,
                "CPU frequency pending or unavailable\n",
                "CPU frekansı bekleniyor veya yok\n"
            );
        }
        let (wins, n_trials, bound, ready) = self.evidence();
        if n_trials == 0 {
            let _ = local_write!(
                t,
                "Deferral | Waiting for comparisons\n",
                "Erteleme | Karşılaştırma bekleniyor\n"
            );
        } else {
            let state = if ready {
                loc!("eligible", "uygun")
            } else {
                loc!("observing", "izlemede")
            };
            let _ = local_write!(
                t,
                "Deferral {} | Safe {}/{} | Lower bound {}%\n",
                "Erteleme {} | Güvenli {}/{} | Alt sınır %{}\n",
                state,
                wins,
                n_trials,
                bound
            );
        }
        let total = h as u32 + f as u32;
        if total > 0 {
            let _ = local_write!(
                t,
                "Precision {}% (lower {}%) | ",
                "İsabet %{} (alt sınır %{}) | ",
                (100 * h as u32 + total / 2) / total,
                lower(h as u32, total)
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
        mhz: Option<u32>,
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
        if label.is_none() || now > self.defer_until {
            self.defer_until = 0;
        }
        // Replay the immediate warning and one-step delay on the SAME stream.
        // Prefer the immediate warning if a limit, guard or repeat is observed.
        let mut result = None;
        if self.comparing != 0 {
            if label.is_none() || (onset && now > self.comparing) {
                self.censored += 1;
                self.comparing = 0;
            } else if onset || t >= 850 || now >= self.comparing {
                result = Some(!onset && t < 850 && !self.repeated);
                self.comparing = 0;
            }
        }
        if onset || score.is_some() || result.is_some() {
            let p = &mut self.profiles[self.slot];
            if p.key != key {
                *p = Profile {
                    key,
                    ..Profile::default()
                };
            }
            p.day = today;
            if let Some(safe) = result {
                p.compare(safe);
                self.compared += 1;
                self.rejected += (!safe) as u32;
            }
            if onset {
                p.onset(t)
            }
            if let Some(alarm) = score {
                p.score(alarm, onset);
                if !alarm && self.defer_until != 0 {
                    p.blocked = true;
                }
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
        // One sample of thermal lag can outlast a burst of CPU work.
        // Falling MHz under steady demand can itself indicate a limit.
        let easing = matches!((self.previous_load,cpu,self.mhz,mhz),
            (Some(before),Some(load),Some(old),Some(current))
            if load<65 && before>=load+12 && current*10<=old*9);
        if self.comparing != 0 && self.risk {
            self.repeated = true;
        }
        let candidate = self.risk
            && p.false_alarm > 0
            && self.comparing == 0
            && self.defer_until == 0
            && self.pending == 0
            && self.clean >= 3
            && easing
            && t < 800
            && t + 10 < limit;
        if candidate {
            self.comparing = now + 60000;
            self.repeated = false;
        }
        if candidate && p.ready() {
            self.defer_until = now + 60000;
            self.risk = false;
            self.filtered += 1;
        }
        self.previous_load = cpu;
        self.mhz = mhz;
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
fn frequency_tests() -> bool {
    let mut guard = Heat::default();
    for pass in 0..3 {
        guard.reset();
        if pass == 1 {
            guard.profiles[0] = Profile {
                key: 1,
                day: 200,
                false_alarm: 1,
                mask: 255,
                trials: 8,
                ..Profile::default()
            };
        }
        for (i, (t, c, f)) in [(710, 65, 3100), (745, 65, 3000), (775, 48, 2100)]
            .into_iter()
            .enumerate()
        {
            guard.sample(
                15000 * (i + 1) as u64,
                1,
                t,
                Some(c),
                Some(0),
                Some(0),
                Some(false),
                200,
                Some(f),
            );
        }
        if guard.risk != (pass != 1) {
            return false;
        }
        if pass == 1 {
            guard.sample(
                60000,
                1,
                799,
                Some(40),
                Some(1),
                Some(1),
                Some(false),
                200,
                Some(1900),
            );
            if !guard.throttled() || !guard.active().blocked || guard.metrics().4 != 1 {
                return false;
            }
        }
    }
    for (load, mhz, temp, expected) in [
        (48, Some(2100), 775, false), // burst is ending
        (70, Some(2100), 790, true),  // still under load
        (45, None, 790, true),        // missing frequency
        (45, Some(2850), 790, true),  // small frequency change
        (45, Some(2100), 800, true),  // hot override
        (60, Some(2100), 790, true),  // frequency falls without load relief
    ] {
        let mut h = Heat::default();
        h.profiles[0] = Profile {
            key: 1,
            day: 200,
            false_alarm: 1,
            mask: 255,
            trials: 8,
            ..Profile::default()
        };
        for (i, (t, c, f)) in [
            (710, 65, Some(3100)),
            (745, 65, Some(3000)),
            (temp, load, mhz),
        ]
        .into_iter()
        .enumerate()
        {
            h.sample(
                (i + 1) as u64 * 15000,
                1,
                t,
                Some(c),
                Some(0),
                Some(0),
                Some(false),
                200,
                f,
            );
        }
        if h.risk != expected {
            return false;
        }
        if !expected {
            h.sample(
                60000,
                1,
                797,
                Some(35),
                Some(0),
                Some(0),
                Some(false),
                200,
                Some(1700),
            );
            if !h.risk || h.filtered != 1 {
                return false;
            }
            h.sample(
                75000,
                1,
                812,
                Some(35),
                Some(1),
                Some(1),
                Some(false),
                200,
                Some(1200),
            );
            if !h.throttled() || h.metrics().2 != 1 {
                return false;
            }
        }
    }
    true
}

#[cfg(stall_probe)]
#[inline(never)]
fn comparison_tests() -> bool {
    if lower(0, 0) != 0
        || lower(1, 1) != 20
        || lower(8, 8) != 66
        || lower(7, 8) >= 65
        || lower(65535, 65535) != 99
    {
        return false;
    }
    let mut h = Heat::default();
    h.profiles[0] = Profile {
        day: 200,
        key: 1,
        false_alarm: 1,
        ..Profile::default()
    };
    let mut now = 0;
    let tick = |h: &mut Heat, now: &mut u64, t, load, mhz, label| {
        *now += 15000;
        h.sample(
            *now,
            1,
            t,
            Some(load),
            label,
            label,
            Some(false),
            200,
            Some(mhz),
        );
    };
    for pass in 0..9 {
        tick(&mut h, &mut now, 710, 65, 3100, Some(0));
        tick(&mut h, &mut now, 745, 65, 3000, Some(0));
        tick(&mut h, &mut now, 775, 48, 2100, Some(0));
        if h.risk != (pass < 8) || h.comparing == 0 || h.compared != pass {
            return false;
        }
        if pass == 8 {
            break;
        }
        for t in [760, 730, 720, 700] {
            tick(&mut h, &mut now, t, 45, 2200, Some(0))
        }
    }
    if h.filtered != 1 || h.evidence() != (8, 8, 66, true) {
        return false;
    }
    let mut b = [0; BYTES];
    h.save(&mut b);
    let mut copy = Heat::default();
    copy.load(&b, 200);
    tick(&mut copy, &mut now, 710, 65, 3100, Some(0));
    if copy.evidence() != h.evidence() || copy.comparing != 0 {
        return false;
    }
    tick(&mut h, &mut now.clone(), 800, 40, 1800, Some(1));
    if !h.throttled() || h.evidence().3 || h.rejected != 1 || !h.active().blocked {
        return false;
    }
    tick(&mut copy, &mut now, 745, 65, 3000, Some(0));
    tick(&mut copy, &mut now, 775, 48, 2100, Some(0));
    if copy.comparing == 0 {
        return false;
    }
    tick(&mut copy, &mut now, 780, 45, 2000, None);
    copy.censored == 1 && copy.compared == 0 && copy.evidence().0 == 8
}

#[cfg(stall_probe)]
#[inline(never)]
pub fn tests() -> bool {
    if !frequency_tests() || !comparison_tests() {
        return false;
    }
    let mut h = Heat::default();
    let mut now = 0;
    let mut tick = |h: &mut Heat, t, r| {
        now += 15000;
        h.sample(
            now,
            7,
            t,
            Some(50),
            Some(r),
            Some(r),
            Some(false),
            100,
            None,
        );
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
    restored.sample(1000, 7, 730, None, Some(0), Some(0), Some(false), 101, None);
    if restored.metrics() != h.metrics() || restored.risk {
        return false;
    }
    restored.sample(
        16000,
        7,
        780,
        None,
        Some(1),
        Some(0),
        Some(false),
        101,
        None,
    );
    if restored.metrics() != h.metrics() || !restored.throttled() {
        return false;
    }
    restored.sample(31000, 7, 780, None, Some(0), Some(0), Some(true), 101, None);
    if restored.metrics() != (850, 0, 0, 0, 0) {
        return false;
    }
    restored.sample(
        200000,
        7,
        780,
        None,
        Some(1),
        Some(1),
        Some(false),
        130,
        None,
    );
    restored.metrics() == (850, 0, 0, 0, 0) && !restored.risk
}
