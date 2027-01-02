//! Only baselines survive restart. Never join growth across process lifetimes.
use super::*;
const N: usize = 16;
pub(crate) const BYTES: usize = N * 28;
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
    last: u64,
    previous: u32,
    gain: u32,
    steps: u8,
}
#[derive(Default)]
pub(crate) struct Engine {
    slots: [Slot; N],
    pub dirty: bool,
    loaded: u32,
    rising: u8,
    until: u64,
    follow: u64,
    retry: u64,
    pub(super) leak_pid: u32,
    leak: u32,
    #[cfg(qa)]
    pub stats: [u32; 4],
}
fn blend(old: u32, new: u32) -> u32 {
    ((old as u64 * 7 + new as u64 + 4) / 8) as u32
}
impl Engine {
    pub fn save(&self, b: &mut [u8]) {
        for (p, r) in self.slots.iter().zip(b.chunks_exact_mut(28)) {
            r[..8].copy_from_slice(&p.id.to_le_bytes());
            r[8..12].copy_from_slice(&p.day.to_le_bytes());
            r[12..16].copy_from_slice(&p.commit.to_le_bytes());
            r[16..20].copy_from_slice(&p.ram.to_le_bytes());
            r[20..24].copy_from_slice(&p.read.to_le_bytes());
            r[24..26].copy_from_slice(&p.cpu.to_le_bytes());
            r[26..].copy_from_slice(&p.count.to_le_bytes());
        }
    }
    pub fn load(&mut self, b: &[u8], today: u32) {
        for (p, r) in self.slots.iter_mut().zip(b.chunks_exact(28)) {
            let d = u32::from_le_bytes(r[8..12].try_into().unwrap());
            if today.wrapping_sub(d) >= 14 {
                continue;
            }
            *p = Slot {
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
            if contiguous && delta >= 8 {
                p.steps = p.steps.saturating_add(1);
                p.gain = p.gain.saturating_add(delta);
                if now >= self.retry {
                    self.follow = now + 135000;
                    self.retry = now + 600000;
                }
                if p.steps >= 3
                    && p.gain >= 64
                    && s.commit.saturating_sub(p.commit) >= 64.max(p.commit / 10)
                {
                    if p.gain > self.leak {
                        self.leak = p.gain;
                        self.leak_pid = s.root_pid;
                    }
                    #[cfg(qa)]
                    {
                        self.stats[2] += 1;
                    }
                }
            } else {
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
        p.day = day;
        p.members = s.signature;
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
    }
    pub(super) fn finish(&mut self) {
        if self.loaded == 0 {
            self.clear_risk();
        }
    }
    pub(super) fn reply(&mut self, pid: u32, now: u64, ms: u64, prev: u64, stall: bool) {
        if self.loaded != pid || stall || ms <= 30 {
            self.clear_risk();
            return;
        }
        if ms >= 40 && ms < 80 && ms > prev {
            self.rising = self.rising.saturating_add(1);
            if self.rising == 2 {
                self.until = now + 15000;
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
    pub fn fixture(&mut self, seed: bool) -> bool {
        if seed {
            self.slots[0] = Slot {
                id: 99,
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
    s.signature = 8;
    s.commit += 128;
    e.start();
    e.observe(123, s, 90000, 40);
    if e.leak != 0 || e.slots[0].steps != 0 {
        return false;
    }
    s.partial = true;
    e.observe(123, s, 105000, 40);
    e.slots[0].last == 0
}
