//! Only baselines and completed outcomes survive restart. Never join growth across process lifetimes.
use super::*;
const N: usize = 16;
const BASE: usize = N * 28;
pub(crate) const BYTES: usize = BASE + N * 4;
// Chronological bit queue. One score per episode, last eight completed outcomes.
#[derive(Default, Clone, Copy)]
struct Score {
    bits: u8,
    n: u8,
}
impl Score {
    fn push(&mut self, hit: bool) {
        self.bits = (self.bits << 1) | hit as u8;
        self.n = (self.n + 1).min(8);
    }
    fn decode(bits: u8, n: u8) -> Self {
        if n > 8 || (bits as u16) >> n != 0 {
            return Self::default();
        }
        Self { bits, n }
    }
    fn hits(self) -> u32 {
        self.bits.count_ones()
    }
    fn level(self) -> u32 {
        // Two excess false alarms per level. Keep both original safety floors.
        (self.n as u32).saturating_sub(2 * self.hits()) / 2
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
    growth: Score,
    freeze: Score,
    seen: bool,
    pending: bool,
    warned: bool,
}
#[derive(Default)]
pub(crate) struct Engine {
    slots: [Slot; N],
    pub dirty: bool,
    loaded: u32,
    current: usize,
    context: Option<(u64, u64, u32)>,
    deadline: u64,
    replies: u8,
    rising: u8,
    until: u64,
    follow: u64,
    retry: u64,
    pub(super) leak_pid: u32,
    leak: u32,
    #[cfg(qa)]
    pub stats: [u32; 8],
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
        for (p, r) in self.slots.iter().zip(b[BASE..].chunks_exact_mut(4)) {
            r.copy_from_slice(&[p.growth.bits, p.growth.n, p.freeze.bits, p.freeze.n]);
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
                p.steps = 0;
                p.gain = 0;
            }
            return;
        }
        if p.id != 0 && p.id != id && p.day == day && p.ram >= s.ram {
            return;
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
            if core::mem::take(&mut p.pending) && contiguous {
                p.growth.push(delta >= 8);
                #[cfg(qa)]
                {
                    self.stats[4] += 1;
                    self.stats[5] += (delta >= 8) as u32;
                }
            }
            if contiguous && delta >= 8 {
                p.steps = p.steps.saturating_add(1);
                p.gain = p.gain.saturating_add(delta);
                if now >= self.retry {
                    self.follow = now + 135000;
                    self.retry = now + 600000;
                }
                let minimum = 64 + 16 * p.growth.level();
                if p.warned
                    || (p.steps >= 3
                        && p.gain >= minimum
                        && s.commit.saturating_sub(p.commit) >= minimum.max(p.commit / 10))
                {
                    if !p.warned {
                        p.warned = true;
                        p.pending = true;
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
        }
    }
    fn count(&self) -> u32 {
        self.slots.iter().filter(|p| p.id != 0).count() as u32
    }
    pub(super) fn clear_risk(&mut self) {
        self.rising = 0;
        self.until = 0;
        self.deadline = 0;
        self.replies = 0;
    }
    pub(super) fn finish(&mut self) {
        for p in &mut self.slots {
            if !p.seen {
                p.pending = false;
                p.warned = false;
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
            self.clear_risk();
            return;
        }
        let limit = 40 + 8 * self.slots[self.current].freeze.level() as u64;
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
            let (mut hits, mut total) = (0, 0);
            for s in &self.slots {
                let score = if growth { s.growth } else { s.freeze };
                hits += score.hits();
                total += score.n as u32;
            }
            if total > 0 {
                let label = if growth {
                    loc!("Growth precision", "Büyüme isabeti")
                } else {
                    loc!("Freeze precision", "Donma isabeti")
                };
                let _ = writeln!(t, "{} {}/{} ({}%)", label, hits, total, hits * 100 / total);
            }
        }
        if fresh && self.context.is_some() {
            let p = &self.slots[self.current];
            if p.growth.level() + p.freeze.level() > 0 {
                let _ = writeln!(
                    t,
                    "{} +{} MiB / {} ms",
                    loc!("Foreground thresholds", "Ön plan eşikleri"),
                    64 + 16 * p.growth.level(),
                    40 + 8 * p.freeze.level()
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
    pub fn migrated(&self) -> bool {
        let p = self.slots[0];
        p.id == 99 && p.commit == 123 && p.growth.n == 0 && p.freeze.n == 0
    }
    #[cfg(qa)]
    pub fn fixture(&mut self, seed: bool) -> bool {
        if seed {
            self.slots[0] = Slot {
                id: 99,
                growth: Score { bits: 1, n: 3 },
                freeze: Score { bits: 0, n: 4 },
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
            return true;
        }
        let p = self.slots[0];
        p.id == 99
            && !p.pending
            && p.growth.bits == 1
            && p.growth.n == 3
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
    if e.slots[0].freeze.hits() != 1 || e.slots[0].freeze.level() != 0 {
        return false;
    }
    e.reply(9, 117000, 45, 10, false);
    e.reply(9, 118000, 60, 45, false);
    e.clear_risk();
    e.reply(9, 119000, 180, 60, true);
    if e.slots[0].freeze.n != 3 {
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
    let mut score = Score::default();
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
