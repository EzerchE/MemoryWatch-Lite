//! Fixed application slots only. Transient discoveries never inherit another process's results.
use super::*;
use benefit::ResultKind;

pub const BYTES: usize = COUNT * 2 * 8;
const MONTH: u32 = 30 * 1440;

fn minute() -> u32 { (utc_ms() / 60_000) as u32 }

#[derive(Default, Copy, Clone)]
struct Lane {
    at: u32,
    wins: u8,
    losses: u8,
    flat: u8,
    last: u8,
}

impl Lane {
    fn live(self, now: u32) -> bool {
        self.at != 0 && now.wrapping_sub(self.at) < MONTH && (1..=4).contains(&self.last)
            && self.wins.max(self.losses).max(self.flat) <= 15
    }

    fn update(&mut self, now: u32, result: ResultKind) {
        if !self.live(now) { *self = Self::default(); }
        if self.wins + self.losses + self.flat >= 15 {
            self.wins /= 2;
            self.losses /= 2;
            self.flat /= 2;
        }
        self.at = now;
        self.last = match result {
            ResultKind::Better => { self.wins += 1; 1 }
            ResultKind::Flat => { self.flat += 1; 2 }
            ResultKind::Worse => { self.losses += 1; 3 }
            ResultKind::Unknown => 4,
        };
    }

    fn bonus(self, now: u32) -> Option<u64> {
        if !self.live(now) { return Some(0); }
        let wait = match self.last {
            1 => 15,
            2 => 60 * (self.flat as u32).clamp(1, 4),
            3 => 360 * (self.losses as u32).clamp(1, 4),
            _ => 30,
        };
        // Time is stored in whole minutes. Round restart backoff upward.
        if now - self.at <= wait { return None; }
        let net = self.wins.saturating_sub(3 * self.losses + self.flat);
        Some(if self.last == 1 && net >= 2 { 30 * net.min(4) as u64 } else { 0 })
    }
}

#[derive(Default)]
pub struct Profiles {
    lanes: [[Lane; 2]; COUNT],
    pub dirty: bool,
    restored: u32,
    last_slot: usize,
}

impl Profiles {
    pub fn encode(&self, data: &mut [u8]) {
        for (lane, b) in self.lanes.iter().flatten().zip(data.chunks_exact_mut(8)) {
            b[..4].copy_from_slice(&lane.at.to_le_bytes());
            b[4..].copy_from_slice(&[lane.wins, lane.losses, lane.flat, lane.last]);
        }
    }

    pub fn decode(&mut self, data: &[u8]) {
        *self = Self::default();
        let now = minute();
        for (i, (lane, b)) in self.lanes.iter_mut().flatten().zip(data.chunks_exact(8)).enumerate() {
            let l = Lane { at: u32::from_le_bytes(b[..4].try_into().unwrap()),
                wins: b[4], losses: b[5], flat: b[6], last: b[7] };
            if l.live(now) {
                *lane = l;
                self.restored |= 1 << (i / 2);
            }
        }
    }

    pub fn record(&mut self, i: usize, cpu: bool, result: ResultKind) {
        if i >= COUNT {return;}
        self.lanes[i][cpu as usize].update(minute(), result);
        self.last_slot = i + 1;
        self.dirty = true;
    }

    pub fn bonus(&self, i: usize, cpu: bool) -> Option<u64> {
        if i >= COUNT {return Some(0);}
        self.lanes[i][cpu as usize].bonus(minute())
    }

    pub fn describe(&self, t: &mut Text) {
        let now = minute();
        let mut blocked = 0;
        let mut learned = 0;
        for app in &self.lanes {
            if app.iter().any(|l| l.live(now)) { learned += 1; }
            blocked += app.iter().filter(|l| l.bonus(now).is_none()).count();
        }
        let _ = local_write!(t, "App profiles {} | Restored {} | Paused actions {}",
            "Uygulama profili {} | Yüklenen {} | Bekleyen işlem {}",
            learned, self.restored.count_ones(), blocked);
        if self.last_slot > 0 {
            let _ = write!(t, " | {}", APPS[self.last_slot - 1].1);
        }
        let _ = writeln!(t);
    }
}

// Live evidence is never serialized. Limit a slow sign-in to one trial.
#[derive(Default)]
pub(super) struct Opening {
    candidates: [(u32,u64,u64); 2],
    active: bool,
    selected: bool,
    applied: bool,
}

impl Opening {
    pub(super) fn refresh(&mut self, ev: &evidence::Monitor, e: &energy::Energy, now: u64) {
        self.active = e.startup.observing() && e.startup.slow;
        if self.active {
            self.candidates = [ev.opening_candidate(false, now), ev.opening_candidate(true, now)];
        }
    }

    pub(super) fn allows(&self, app: Seen, cpu: bool, now: u64) -> bool {
        !self.active || (!self.applied && self.matches(app, cpu, now))
    }

    fn matches(&self, app: Seen, cpu: bool, now: u64) -> bool {
        let (pid, born, until) = self.candidates[cpu as usize];
        now <= until && pid > 4 && (pid, born) == (app.id, app.born)
    }

    pub(super) fn choose(&mut self) { self.selected = self.active; }
    pub(super) fn cancel(&mut self) { self.selected = false; }
    pub(super) fn guarded(&self) -> bool { self.selected }
    pub(super) fn apply(&mut self) { self.applied |= self.selected; }
    pub(super) fn valid(&self, app: Seen, cpu: bool, now: u64) -> bool {
        if self.selected {
            self.active && self.matches(app, cpu, now)
        } else { !self.active }
    }
    pub(super) fn describe(&self, t: &mut Text) {
        if self.applied {
            let _ = local_write!(t, "Sign-in trial used (1/1)\n", "Açılış denemesi yapıldı (1/1)\n");
        } else if self.active {
            let _ = local_write!(t,"Slow sign-in: waiting for a safe match\n","Yavaş açılış: güvenli eşleşme bekleniyor\n");
        }
    }
}

#[cfg(history_probe)]
pub fn tests() -> bool {
    use ResultKind::*;
    let mut lane = Lane::default();
    let now = 100000;
    lane.update(now, Better);
    lane.update(now + 60, Better);
    if lane.bonus(now + 70).is_some() || lane.bonus(now + 90) != Some(60) {return false;}
    lane.update(now + 100, Worse);
    if lane.bonus(now + 460).is_some() || lane.bonus(now + 461) != Some(0)
        || lane.live(now + 100 + MONTH) || lane.live(now) {return false;}
    let app = Seen {id: 42, born: 8, ..Default::default()};
    let mut b = Opening {active:true, candidates:[(42,8,90000),(0,0,0)], ..Default::default()};
    if !b.allows(app,false,50000) || b.allows(app,true,50000)
        || b.allows(Seen{born:9,..app},false,50000) || b.allows(app,false,90001) {return false;}
    b.choose();
    b.apply();
    if b.allows(app,false,60000) || !b.valid(app,false,60000) {return false;}
    b.active = false;
    !b.valid(app,false,60000)
}
