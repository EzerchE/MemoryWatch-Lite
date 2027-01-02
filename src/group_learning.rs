//! Only baselines and completed outcomes survive restart. Never join growth across process lifetimes.
use super::*;
const N: usize = 16;
const BASE: usize = N * 28;
const PRIOR: usize = BASE + N * 4;
const V68: usize = PRIOR + N * 4;
pub(crate) const BYTES: usize = V68 + 2 * N * WIDTH;
// One nibble per completed opportunity. Low bits count thresholds crossed,
// high bit says whether the event followed. No raw timings or identifiers.
const WIDTH: usize = 15;
#[derive(Default, Clone, Copy)]
struct Comparison {
    samples: [u8; 10],
    n: u8,
    today: u8,
    day: u16,
    selected: u8,
}
impl Comparison {
    fn save(&self, b: &mut [u8]) {
        b[..10].copy_from_slice(&self.samples);
        b[10] = self.n;
        b[11] = self.today;
        b[12..14].copy_from_slice(&self.day.to_le_bytes());
        b[14] = self.selected;
    }
    fn read(b: &[u8], day: u32) -> Self {
        let c = Self {
            samples: b[..10].try_into().unwrap(),
            n: b[10],
            today: b[11],
            day: u16::from_le_bytes([b[12], b[13]]),
            selected: b[14],
        };
        if c.n > 20
            || c.today > c.n
            || c.selected > 6
            || (day as u16).wrapping_sub(c.day) >= 14
            || (0..c.n).any(|i| !(1..=6).contains(&(c.at(i) & 7)))
        {
            return Self::default();
        }
        c
    }
    fn at(&self, i: u8) -> u8 {
        (self.samples[(i / 2) as usize] >> (4 * (i % 2))) & 15
    }
    fn chosen(&self, base: u8) -> u8 {
        if self.selected == 0 {
            base
        } else {
            self.selected
        }
    }
    fn record(&mut self, crossed: u8, event: bool, day: u32, base: u8) {
        let d = day as u16;
        if d.wrapping_sub(self.day) >= 14 {
            *self = Self::default()
        }
        self.today = if d != self.day {
            1
        } else {
            (self.today + 1).min(20)
        };
        self.day = d;
        let mut next = crossed | ((event as u8) << 3);
        for x in &mut self.samples {
            let old = *x;
            *x = (old << 4) | next;
            next = old >> 4;
        }
        self.n = (self.n + 1).min(20);
        if self.n < 12 || self.n == self.today {
            self.selected = 0;
            return;
        }
        let mut positives = 0u32;
        let mut predicted = [0u32; 6];
        let mut hits = [0u32; 6];
        for i in 0..self.n {
            let v = self.at(i);
            let y = (v >> 3) as u32;
            positives += y;
            for k in 0..(v & 7) as usize {
                predicted[k] += 1;
                hits[k] += y;
            }
        }
        if positives < 3 || self.n as u32 - positives < 3 {
            self.selected = 0;
            return;
        }
        // F1 = 2TP/(actual positives + predicted positives). Require five percentage points.
        let f = |k: usize| 20000 * hits[k] / (positives + predicted[k]);
        let current = self.chosen(base) as usize - 1;
        let mut best = current;
        for k in 0..6 {
            if f(k) > f(best) || (f(k) == f(best) && k.abs_diff(current) < best.abs_diff(current)) {
                best = k;
            }
        }
        // Lock a clearly superior incumbent too, so the short window cannot displace it.
        let decisive = best == current && (0..6).all(|k| k == best || f(best) >= f(k) + 500);
        if decisive || f(best) >= f(current) + 500 {
            self.selected = best as u8 + 1;
        }
    }
}
#[derive(Default)]
struct Window {
    first: u8,
    crossed: u8,
    end: u64,
    replies: u8,
}
impl Window {
    // The same initial pair and horizon for all candidates, independent of live alarms.
    fn sample(
        &mut self,
        eligible: bool,
        now: u64,
        ms: u64,
        prev: u64,
        stall: bool,
    ) -> Option<(u8, bool)> {
        if self.end != 0 {
            if !stall && now <= self.end {
                self.replies = self.replies.saturating_add(1);
            }
            if stall || now >= self.end {
                let valid = if stall {
                    now <= self.end
                } else {
                    self.replies >= 2
                };
                let result = valid.then_some((self.crossed, stall));
                *self = Self::default();
                return result;
            }
        } else if eligible && !stall && (32..80).contains(&ms) && ms > prev {
            if self.first != 0 {
                self.crossed = 1 + (self.first - 32) / 8;
                self.first = 0;
                self.end = now + 15000;
            } else {
                self.first = ms as u8;
            }
        } else {
            self.first = 0;
        }
        None
    }
}

// Chronological bit queue. One score per episode, last eight completed outcomes.
#[derive(Default, Clone, Copy)]
struct Score {
    bits: u8,
    miss: u8,
    tracked: u8,
    n: u8,
}
impl Score {
    fn push(&mut self, hit: bool) {
        self.record(hit, false)
    }
    fn record(&mut self, hit: bool, missed: bool) {
        self.miss = (self.miss << 1) | missed as u8;
        self.tracked = (self.tracked + 1).min(8);
        self.bits = (self.bits << 1) | hit as u8;
        self.n = (self.n + 1).min(8);
    }
    fn decode(bits: u8, n: u8) -> Self {
        if n > 8 || (bits as u16) >> n != 0 {
            return Self::default();
        }
        Self {
            bits,
            n,
            ..Self::default()
        }
    }
    fn hits(self) -> u32 {
        self.bits.count_ones()
    }
    fn restore(&mut self, miss: u8, tracked: u8) {
        if tracked <= self.n && (miss as u16) >> tracked == 0 && miss & self.bits == 0 {
            self.miss = miss;
            self.tracked = tracked;
        }
    }
    // Exclude legacy forecasts from displayed metrics. They had no missed-event tracking.
    fn counts(self) -> (u32, u32, u32) {
        let hits = (self.bits & ((1u16 << self.tracked) - 1) as u8).count_ones();
        let missed = self.miss.count_ones();
        (hits, self.tracked as u32 - hits - missed, missed)
    }
    fn level(self) -> i32 {
        let misses = self.miss.count_ones() as i32;
        let false_alarms = self.n as i32 - self.hits() as i32 - misses;
        ((false_alarms - misses) / 2).clamp(-1, 4)
    }
    #[cfg(qa)]
    fn mib(self) -> u32 {
        (64 + 16 * self.level()) as u32
    }
    #[cfg(qa)]
    fn ms(self) -> u64 {
        (40 + 8 * self.level()) as u64
    }
}

#[derive(Default, Copy, Clone)]
struct Slot {
    id: u64,
    day: u32,
    count: u16,
    commit: u32,
    ram: u32,
    cpu: u16,
    read: u32,
    members: u64,
    previous_pid: u32,
    last: u64,
    previous: u32,
    gain: u32,
    steps: u8,
    growth_cmp: Comparison,
    freeze_cmp: Comparison,
    crossed: u8,
    growth: Score,
    freeze: Score,
    seen: bool,
    pending: bool,
    warned: bool,
    assessed: bool,
}
impl Slot {
    fn growth_limit(&self) -> u32 {
        32 + 16 * self.growth_cmp.chosen((self.growth.level() + 2) as u8) as u32
    }
    fn freeze_limit(&self) -> u64 {
        24 + 8 * self.freeze_cmp.chosen((self.freeze.level() + 2) as u8) as u64
    }
}
#[derive(Default)]
pub(crate) struct Engine {
    slots: [Slot; N],
    pub dirty: bool,
    loaded: u32,
    current: usize,
    context: Option<(u64, u64, u32)>,
    window: Window,
    deadline: u64,
    replies: u8,
    prior: [u64; 2],
    rising: u8,
    until: u64,
    follow: u64,
    retry: u64,
    pub(super) leak_pid: u32,
    leak: u32,
    #[cfg(qa)]
    pub stats: [u32; 13],
}
fn blend(old: u32, new: u32) -> u32 {
    ((old as u64 * 7 + new as u64 + 4) / 8) as u32
}
impl Engine {
    pub fn save(&self, b: &mut [u8]) {
        for (p, r) in self.slots.iter().zip(b[..BASE].chunks_exact_mut(28)) {
            r[..8].copy_from_slice(&p.id.to_le_bytes());
            r[8..12].copy_from_slice(&p.day.to_le_bytes());
            r[12..16].copy_from_slice(&p.commit.to_le_bytes());
            r[16..20].copy_from_slice(&p.ram.to_le_bytes());
            r[20..24].copy_from_slice(&p.read.to_le_bytes());
            r[24..26].copy_from_slice(&p.cpu.to_le_bytes());
            r[26..].copy_from_slice(&p.count.to_le_bytes());
        }
        for (p, r) in self.slots.iter().zip(b[BASE..PRIOR].chunks_exact_mut(4)) {
            r.copy_from_slice(&[p.growth.bits, p.growth.n, p.freeze.bits, p.freeze.n]);
        }
        for (p, r) in self.slots.iter().zip(b[PRIOR..V68].chunks_exact_mut(4)) {
            r.copy_from_slice(&[
                p.growth.miss,
                p.growth.tracked,
                p.freeze.miss,
                p.freeze.tracked,
            ]);
        }
        for (p, r) in self.slots.iter().zip(b[V68..].chunks_exact_mut(2 * WIDTH)) {
            p.growth_cmp.save(&mut r[..WIDTH]);
            p.freeze_cmp.save(&mut r[WIDTH..]);
        }
    }
    pub fn load(&mut self, b: &[u8], today: u32) {
        for (i, (p, r)) in self
            .slots
            .iter_mut()
            .zip(b[..BASE].chunks_exact(28))
            .enumerate()
        {
            let d = u32::from_le_bytes(r[8..12].try_into().unwrap());
            if today.wrapping_sub(d) >= 14 {
                continue;
            }
            *p = Slot {
                growth: b
                    .get(BASE + i * 4..BASE + i * 4 + 4)
                    .map(|a| Score::decode(a[0], a[1]))
                    .unwrap_or_default(),
                freeze: b
                    .get(BASE + i * 4..BASE + i * 4 + 4)
                    .map(|a| Score::decode(a[2], a[3]))
                    .unwrap_or_default(),
                id: u64::from_le_bytes(r[..8].try_into().unwrap()),
                day: d,
                commit: u32::from_le_bytes(r[12..16].try_into().unwrap()),
                ram: u32::from_le_bytes(r[16..20].try_into().unwrap()),
                read: u32::from_le_bytes(r[20..24].try_into().unwrap()),
                cpu: u16::from_le_bytes(r[24..26].try_into().unwrap()),
                count: u16::from_le_bytes(r[26..].try_into().unwrap()),
                ..Slot::default()
            };
            if let Some(a) = b.get(PRIOR + i * 4..PRIOR + i * 4 + 4) {
                p.growth.restore(a[0], a[1]);
                p.freeze.restore(a[2], a[3]);
            }
            let offset = V68 + i * WIDTH * 2;
            if let Some(r) = b.get(offset..offset + 2 * WIDTH) {
                p.growth_cmp = Comparison::read(&r[..WIDTH], today);
                p.freeze_cmp = Comparison::read(&r[WIDTH..], today);
            }
        }
    }
    pub(super) fn start(&mut self) {
        self.loaded = 0;
        self.current = N;
        for p in &mut self.slots {
            p.seen = false;
        }
        self.leak = 0;
        self.leak_pid = 0;
    }
    pub(super) fn observe(&mut self, image: u64, s: Total, now: u64, day: u32) {
        // Separate foreground and background, and compare similar group sizes.
        let id =
            image ^ (s.n.next_power_of_two() as u64).rotate_left(31) ^ ((s.foreground != 0) as u64);
        if id == 0 {
            return;
        }
        let i = self
            .slots
            .iter()
            .position(|p| p.id == id)
            .unwrap_or_else(|| {
                self.slots
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, p)| (p.id != 0, p.day, p.ram, p.count))
                    .unwrap()
                    .0
            });
        let p = &mut self.slots[i];
        if s.partial || s.commit == 0 {
            if p.id == id {
                p.last = 0;
                p.pending = false;
                p.warned = false;
                p.assessed = false;
                p.steps = 0;
                p.gain = 0;
            }
            return;
        }
        if p.id != 0 && p.id != id && p.day == day && p.ram >= s.ram {
            return;
        }
        for c in [&mut p.growth_cmp, &mut p.freeze_cmp] {
            if c.n != 0 && (day as u16).wrapping_sub(c.day) >= 14 {
                *c = Comparison::default();
            }
        }
        let cpu = s.cpu.min(65535) as u16;
        self.dirty = true;
        if p.id != id || day.wrapping_sub(p.day) >= 14 || p.count == 0 {
            *p = Slot {
                id,
                day,
                count: 1,
                commit: s.commit,
                ram: s.ram,
                read: s.read,
                cpu,
                ..Slot::default()
            };
        } else {
            let contiguous = p.last != 0
                && p.members == s.signature
                && (15000..=45000).contains(&now.wrapping_sub(p.last));
            let delta = s.commit.saturating_sub(p.previous);
            // Resolve the first eligible opportunity before evaluating this sample.
            let resolving = core::mem::take(&mut p.pending) && contiguous;
            if resolving {
                p.growth_cmp
                    .record(p.crossed, delta >= 8, day, (p.growth.level() + 2) as u8);
                #[cfg(qa)]
                {
                    self.stats[10] += 1;
                }
            }
            if resolving && p.warned {
                p.growth.push(delta >= 8);
                #[cfg(qa)]
                {
                    self.stats[4] += 1;
                    self.stats[5] += (delta >= 8) as u32;
                }
            } else if resolving && !p.warned && delta >= 8 {
                p.growth.record(false, true);
                #[cfg(qa)]
                {
                    self.stats[8] += 1;
                }
            }
            if contiguous && delta >= 8 {
                p.steps = p.steps.saturating_add(1);
                p.gain = p.gain.saturating_add(delta);
                if now >= self.retry {
                    self.follow = now + 135000;
                    self.retry = now + 600000;
                }
                let minimum = p.growth_limit();
                let opportunity = p.steps >= 3
                    && p.gain >= 48
                    && s.commit.saturating_sub(p.commit) >= 48.max(p.commit / 10);
                let first = opportunity && !p.assessed;
                if first {
                    p.crossed =
                        ((p.gain.min(s.commit.saturating_sub(p.commit)) - 32) / 16).min(6) as u8;
                    p.pending = true;
                    p.assessed = true;
                }
                if p.warned
                    || (p.steps >= 3
                        && p.gain >= minimum
                        && s.commit.saturating_sub(p.commit) >= minimum.max(p.commit / 10))
                {
                    if !p.warned {
                        p.warned = true;
                        #[cfg(qa)]
                        {
                            self.stats[2] += 1;
                        }
                    }
                    if p.gain > self.leak {
                        self.leak = p.gain;
                        self.leak_pid = s.root_pid;
                    }
                }
            } else {
                p.warned = false;
                p.assessed = false;
                p.steps = 0;
                p.gain = 0;
            }
            if s.foreground != 0
                && p.count >= 4
                && s.busy()
                && (s.cpu.saturating_sub(p.cpu as u32) >= 25
                    || s.read.saturating_sub(p.read) >= 1024.max(p.read)
                    || s.ram.saturating_sub(p.ram) >= 128.max(p.ram / 4))
            {
                self.loaded = s.foreground;
            }
            if p.steps == 0 {
                p.commit = blend(p.commit, s.commit);
            }
            p.ram = blend(p.ram, s.ram);
            p.read = blend(p.read, s.read);
            p.cpu = blend(p.cpu as u32, s.cpu).min(65535) as u16;
            p.count = p.count.saturating_add(1);
        }
        if s.foreground != 0 {
            self.current = i;
        }
        p.seen = true;
        p.day = day;
        p.members = s.signature;
        p.previous_pid = s.foreground;
        p.previous = s.commit;
        p.last = now;
        #[cfg(qa)]
        {
            self.stats[0] += 1;
            self.stats[1] = self.count();
            self.stats[12] = self
                .slots
                .iter()
                .map(|p| (p.growth_cmp.selected != 0) as u32 + (p.freeze_cmp.selected != 0) as u32)
                .sum();
        }
    }
    fn count(&self) -> u32 {
        self.slots.iter().filter(|p| p.id != 0).count() as u32
    }
    pub(super) fn clear_risk(&mut self) {
        self.rising = 0;
        self.until = 0;
        self.window = Window::default();
        self.deadline = 0;
        self.prior = [0; 2];
        self.replies = 0;
    }
    pub(super) fn finish(&mut self) {
        for p in &mut self.slots {
            if !p.seen {
                p.pending = false;
                p.warned = false;
                p.assessed = false;
                p.steps = 0;
                p.last = 0;
                p.gain = 0;
            }
        }
        let next = self
            .slots
            .get(self.current)
            .filter(|p| p.previous_pid != 0)
            .map(|p| (p.id, p.members, p.previous_pid));
        if self.context != next || next.is_none() {
            self.clear_risk();
        }
        self.context = next;
        if self.loaded == 0 {
            self.until = 0;
            self.rising = 0;
        }
    }
    pub(super) fn reply(&mut self, pid: u32, now: u64, ms: u64, prev: u64, stall: bool) {
        if !matches!(self.context,Some((_,_,p)) if p==pid) {
            self.clear_risk();
            return;
        }
        if let Some((crossed, hit)) = self.window.sample(
            self.loaded == pid && self.deadline == 0,
            now,
            ms,
            prev,
            stall,
        ) {
            let p = &mut self.slots[self.current];
            p.freeze_cmp
                .record(crossed, hit, p.day, (p.freeze.level() + 2) as u8);
            self.dirty = true;
            #[cfg(qa)]
            {
                self.stats[11] += 1;
            }
        }
        // Require a prediction opportunity in the same uninterrupted foreground context.
        if stall && (self.deadline == 0 || now > self.deadline) {
            if self.prior[0] != 0 && now.wrapping_sub(self.prior[0]) <= 15000 {
                self.slots[self.current].freeze.record(false, true);
                self.dirty = true;
                #[cfg(qa)]
                {
                    self.stats[9] += 1;
                }
            }
            self.clear_risk();
            return;
        }
        if !stall {
            self.prior = [self.prior[1], now];
        }
        // Recovery ends the precaution immediately. Keep scoring until the horizon.
        if self.deadline != 0 {
            if ms <= 30 {
                self.until = 0;
            }
            if now <= self.deadline && !stall {
                self.replies = self.replies.saturating_add(1);
            }
            let hit = stall && now <= self.deadline;
            if hit || now >= self.deadline {
                if hit || (!stall && self.replies >= 2) {
                    self.slots[self.current].freeze.push(hit);
                    self.dirty = true;
                    #[cfg(qa)]
                    {
                        self.stats[6] += 1;
                        self.stats[7] += hit as u32;
                    }
                }
                self.clear_risk();
            }
            return;
        }
        if self.loaded != pid || stall || ms <= 30 {
            self.rising = 0;
            self.until = 0;
            return;
        }
        let limit = self.slots[self.current].freeze_limit();
        if ms >= limit && ms < 80 && ms > prev {
            self.rising = self.rising.saturating_add(1);
            if self.rising == 2 {
                self.until = now + 15000;
                self.deadline = self.until;
                #[cfg(qa)]
                {
                    self.stats[3] += 1;
                }
            }
        } else {
            self.rising = 0;
        }
    }
    pub(super) fn risk(&self, now: u64) -> bool {
        now < self.until
    }
    pub(super) fn follow(&self, now: u64) -> bool {
        now < self.follow
    }
    pub(super) fn describe(&self, t: &mut Text, now: u64, fresh: bool) {
        let n = self.count();
        if n == 0 {
            return;
        }
        let _ = writeln!(
            t,
            "{} {}",
            loc!("Learned group profiles", "Öğrenilen grup profilleri"),
            n
        );
        for growth in [true, false] {
            let (mut hits, mut false_alarms, mut missed) = (0, 0, 0);
            for s in &self.slots {
                let score = if growth { s.growth } else { s.freeze };
                let (h, f, m) = score.counts();
                hits += h;
                false_alarms += f;
                missed += m;
            }
            let total = hits + false_alarms;
            if total + missed > 0 {
                let label = if growth {
                    loc!("Growth precision", "Büyüme isabeti")
                } else {
                    loc!("Freeze precision", "Donma isabeti")
                };
                let _ = write!(t, "{} ", label);
                if total > 0 {
                    let _ = write!(t, "{}/{} ({}%)", hits, total, hits * 100 / total);
                } else {
                    let _ = write!(t, "—");
                }
                let _ = write!(
                    t,
                    " | {} {} | {} ",
                    loc!("Missed", "Kaçan"),
                    missed,
                    loc!("Recall", "Yakalama")
                );
                if hits + missed > 0 {
                    let _ = writeln!(t, "{}%", hits * 100 / (hits + missed));
                } else {
                    let _ = writeln!(t, "—");
                }
            }
        }
        if fresh && self.context.is_some() {
            let p = &self.slots[self.current];
            if p.growth_cmp.n + p.freeze_cmp.n > 0 {
                let _ = writeln!(
                    t,
                    "{} {} / {} | {} {}",
                    loc!("Compared growth / freeze", "Büyüme / donma karşılaştırması"),
                    p.growth_cmp.n,
                    p.freeze_cmp.n,
                    loc!("F1 choice", "F1 seçimi"),
                    match (p.growth_cmp.selected != 0, p.freeze_cmp.selected != 0) {
                        (true, true) => loc!("Both", "İkisi de"),
                        (true, false) => loc!("Growth", "Büyüme"),
                        (false, true) => loc!("Freeze", "Donma"),
                        _ => loc!("Learning", "Öğreniyor"),
                    }
                );
            }
            if p.growth.level() != 0 || p.freeze.level() != 0 || p.growth_cmp.n + p.freeze_cmp.n > 0
            {
                let _ = writeln!(
                    t,
                    "{} +{} MiB / {} ms",
                    loc!("Foreground thresholds", "Ön plan eşikleri"),
                    p.growth_limit(),
                    p.freeze_limit()
                );
            }
        }
        if fresh && self.leak > 0 {
            let _ = writeln!(
                t,
                "{} PID {} +{} MiB",
                loc!(
                    "Possible leak. Tracking private commit",
                    "Sızıntı riski. Özel bellek takibi"
                ),
                self.leak_pid,
                self.leak
            );
        }
        if fresh && self.risk(now) {
            let _ = writeln!(
                t,
                "{}",
                loc!(
                    "Freeze risk. Optional scans paused.",
                    "Donma riski. Ek taramalar duraklatıldı."
                )
            );
        }
    }
    #[cfg(qa)]
    pub fn legacy68(&self) -> bool {
        let p = self.slots[0];
        p.growth.counts() == (1, 1, 1) && p.growth_cmp.n == 0 && p.freeze_cmp.n == 0
    }
    #[cfg(qa)]
    pub fn legacy_scores(&self) -> bool {
        let p = self.slots[0];
        p.id == 99
            && p.growth.bits == 1
            && p.growth.n == 3
            && p.growth.counts() == (0, 0, 0)
            && p.freeze.level() == 2
    }
    #[cfg(qa)]
    pub fn migrated(&self) -> bool {
        let p = self.slots[0];
        p.id == 99 && p.commit == 123 && p.growth.n == 0 && p.freeze.n == 0
    }
    #[cfg(qa)]
    pub fn fixture(&mut self, seed: bool) -> bool {
        if seed {
            self.slots[0] = Slot {
                id: 99,
                growth: Score {
                    bits: 1,
                    n: 3,
                    miss: 2,
                    tracked: 3,
                },
                freeze: Score {
                    bits: 0,
                    n: 4,
                    miss: 0,
                    tracked: 4,
                },
                pending: true,
                day: history::day(),
                count: 5,
                commit: 123,
                ram: 97,
                cpu: 16,
                read: 210,
                last: 12000,
                ..Slot::default()
            };
            for i in 0..16 {
                self.slots[0].growth_cmp.record(
                    if i % 2 == 0 { 2 } else { 3 },
                    i % 2 != 0,
                    history::day() - 1 + i / 8,
                    2,
                );
            }
            return true;
        }
        let p = self.slots[0];
        p.id == 99
            && p.growth_cmp.n == 16
            && p.growth_limit() == 80
            && p.freeze_cmp.n == 0
            && !p.pending
            && p.growth.bits == 1
            && p.growth.n == 3
            && p.growth.counts() == (1, 1, 1)
            && p.freeze.level() == 2
            && p.count == 5
            && p.commit == 123
            && p.ram == 97
            && p.cpu == 16
            && p.read == 210
            && p.last == 0
    }
}
#[cfg(qa)]
pub(super) fn tests(e: &mut Engine) -> bool {
    let mut c = Comparison::default();
    for i in 0..20 {
        c.record(if i % 2 == 0 { 2 } else { 3 }, i % 2 != 0, 40, 2);
    }
    if c.selected != 0 {
        return false;
    }
    c.record(2, false, 41, 2);
    if c.selected != 3 {
        return false;
    }
    for i in 0..20 {
        c.record(if i % 2 == 0 { 1 } else { 2 }, i % 2 != 0, 42 + i / 10, 2);
    }
    if c.selected != 2 || c.n != 20 {
        return false;
    }
    c.record(1, true, 58, 2);
    if c.n != 1 || c.selected != 0 {
        return false;
    }
    let mut few = Comparison::default();
    for i in 0..20 {
        few.record(if i < 2 { 3 } else { 2 }, i < 2, 40 + i / 10, 2);
    }
    if few.selected != 0 {
        return false;
    }
    let mut tight = Comparison::default();
    for i in 0..20 {
        tight.record(
            if i < 16 {
                3
            } else if i == 16 {
                2
            } else {
                1
            },
            i < 16,
            40 + i / 10,
            2,
        );
    }
    if tight.selected != 0 {
        return false;
    }
    let mut tied = Comparison::default();
    for i in 0..16 {
        tied.record(6, i % 2 == 0, 40 + i / 8, 2);
    }
    if tied.selected != 0 {
        return false;
    }
    let mut s = Total {
        n: 2,
        signature: 7,
        foreground: 9,
        commit: 300,
        ram: 260,
        ..Default::default()
    };
    for i in 0..5 {
        e.start();
        s.commit = 300 + i * 24;
        s.cpu = if i == 4 { 50 } else { 0 };
        e.observe(123, s, 15000 * (i + 1) as u64, 40);
        e.finish();
        if (e.leak > 0) != (i >= 3) {
            return false;
        }
    }
    e.reply(9, 75001, 45, 0, false);
    if e.risk(75001) {
        return false;
    }
    e.reply(9, 77001, 68, 45, false);
    if !e.risk(77001) || e.risk(93000) {
        return false;
    }
    e.reply(9, 78001, 10, 68, false);
    if e.risk(78001) {
        return false;
    }
    if e.slots[0].growth.hits() != 1 || e.slots[0].growth.n != 1 {
        return false;
    }
    e.reply(9, 84000, 15, 10, false);
    e.reply(9, 92500, 10, 15, false);
    if e.slots[0].freeze.n != 1 || e.slots[0].freeze.hits() != 0 {
        return false;
    }
    e.reply(9, 94000, 42, 10, false);
    e.reply(9, 96000, 50, 42, false);
    e.reply(9, 101000, 10, 50, false);
    e.reply(9, 107000, 10, 10, false);
    e.reply(9, 111000, 10, 10, false);
    if e.slots[0].freeze.level() != 1 {
        return false;
    }
    e.reply(9, 112000, 42, 10, false);
    e.reply(9, 113000, 45, 42, false);
    if e.risk(113000) {
        return false;
    }
    e.reply(9, 114000, 52, 45, false);
    e.reply(9, 115000, 60, 52, false);
    e.reply(9, 116000, 180, 60, true);
    if e.slots[0].freeze.hits() != 1 || e.slots[0].freeze.level() != 1 {
        return false;
    }
    e.reply(9, 117000, 45, 10, false);
    e.reply(9, 118000, 60, 45, false);
    e.clear_risk();
    e.reply(9, 119000, 180, 60, true);
    if e.slots[0].freeze_cmp.n != 3 || e.slots[0].growth_cmp.n != 1 || e.slots[0].freeze.n != 3 {
        return false;
    }
    // Two successful probes allow an unwarned confirmed stall to count once.
    e.reply(9, 119100, 10, 0, false);
    e.reply(9, 119200, 10, 10, false);
    e.reply(9, 119500, 180, 10, true);
    e.reply(9, 119600, 180, 180, true);
    if e.slots[0].freeze.counts() != (1, 2, 1) || e.slots[0].freeze.ms() != 40 {
        return false;
    }
    s.signature = 8;
    s.commit += 128;
    e.start();
    e.observe(123, s, 120000, 40);
    if e.leak != 0 || e.slots[0].steps != 0 {
        return false;
    }
    s.partial = true;
    e.observe(123, s, 135000, 40);
    if e.slots[0].last != 0 {
        return false;
    }
    s.partial = false;
    for cycle in 0..3 {
        for i in 0..5 {
            s.commit = 300 + cycle * 10 + 24 * i.min(3);
            e.start();
            e.observe(321, s, 150000 + (cycle * 5 + i) as u64 * 15000, 40);
            e.finish();
            if i == 3 && (e.leak > 0) != (cycle < 2) {
                return false;
            }
        }
    }
    e.slots[1].pending = true;
    e.start();
    e.finish();
    if e.slots[1].pending || e.slots[1].growth.n != 2 {
        return false;
    }
    // A shadow opportunity can mature into a late warning. Do not score it twice.
    for cycle in 0..3 {
        for i in 0..7 {
            s.commit = 300 + cycle * 15 + 16 * i;
            e.start();
            e.observe(456, s, 400000 + (cycle * 7 + i) as u64 * 15000, 40);
            e.finish();
            if i == 3 && (e.leak > 0) != (cycle == 2) {
                return false;
            }
        }
    }
    if e.slots[2].growth.counts() != (1, 0, 2) || e.slots[2].growth.mib() != 48 {
        return false;
    }
    // A changed membership cancels the unannounced reference opportunity.
    for i in 0..5 {
        s.commit = 300 + 16 * i;
        s.signature = if i == 4 { 12 } else { 11 };
        e.start();
        e.observe(789, s, 800000 + i as u64 * 15000, 40);
        e.finish();
    }
    if e.slots[3].growth_cmp.n != 0 || e.slots[3].growth.n != 0 {
        return false;
    }
    let mut mixed = Score::default();
    mixed.push(false);
    mixed.push(false);
    if mixed.mib() != 80 {
        return false;
    }
    mixed.record(false, true);
    mixed.record(false, true);
    if mixed.mib() != 64 || mixed.counts() != (0, 2, 2) {
        return false;
    }
    mixed.record(false, true);
    mixed.record(false, true);
    if mixed.mib() != 48 || mixed.ms() != 32 {
        return false;
    }
    let mut score = Score::default();
    for _ in 0..8 {
        score.record(false, true);
    }
    if score.ms() != 32 {
        return false;
    }
    for _ in 0..10 {
        score.push(false);
    }
    if score.level() != 4 {
        return false;
    }
    for _ in 0..8 {
        score.push(true);
    }
    e.slots[1].growth.level() == 1
        && e.slots[0].growth.level() == 0
        && score.hits() == 8
        && score.level() == 0
}
