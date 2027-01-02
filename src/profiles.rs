//! Independent built-in slots and bounded installation identities.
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
    days: u32,
    proof: u8, // power source in bits 0..1, latest matched success in bit 2
}

pub const RETURN_BYTES: usize = (COUNT + DYNAMIC) * 2 * 4;
const MASK: u32 = (1 << (2 * followup::DAYS)) - 1;

impl Lane {
    // Two bits per UTC intervention day. Worst matched return wins that day.
    fn without_wins(bits: u32) -> u32 {
        let high = bits & 0xaaaa_aaaa;
        high | ((high >> 1) & bits)
    }

    fn confirm(&mut self, result: ResultKind, power: u8) {
        if result == ResultKind::Better {
            if !(1..=2).contains(&power) || self.last != 1 { return; }
            if self.proof & 3 != power { self.days = Self::without_wins(self.days); }
            self.proof = power | 4;
        } else {
            self.proof &= 3;
        }
        self.returned(result);
    }

    fn permit(self, now: u32, power: u8, trial: bool) -> Option<u64> {
        if !(1..=2).contains(&power) { return None; }
        let rank = self.bonus(now)?;
        if self.live(now) {
            let (_, flat, bad) = self.evidence(now);
            if bad != 0 { return None; }
            if rank > 0 && flat == 0 && self.proof == (power | 4) { return Some(rank); }
            if flat >= 2 || self.last == 3 || self.at / 1440 == now / 1440 { return None; }
        }
        trial.then_some(0)
    }

    fn recent(self, now: u32) -> u32 {
        let gap = (now / 1440).wrapping_sub(self.at / 1440);
        if gap >= followup::DAYS as u32 { 0 } else { (self.days << (2 * gap)) & MASK }
    }

    fn returned(&mut self, result: ResultKind) {
        let code = match result {
            ResultKind::Better => 1,
            ResultKind::Flat => 2,
            ResultKind::Worse => 3,
            ResultKind::Unknown => return,
        };
        self.days = (self.days & !3) | (self.days & 3).max(code);
    }

    fn evidence(self, now: u32) -> (u32, u32, u32) {
        let bits = self.recent(now);
        let lo = bits & 0x55555555;
        let hi = (bits >> 1) & 0x55555555;
        ((lo & !hi).count_ones(), (hi & !lo).count_ones(), (hi & lo).count_ones())
    }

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
        self.proof &= 3;
        self.days = self.recent(now);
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
        let (good, flat, bad) = self.evidence(now);
        let wait = wait.max(if bad > 0 { 1440 } else if flat >= 2 { 240 } else { 0 });
        // Time is stored in whole minutes. Round restart backoff upward.
        if now - self.at <= wait { return None; }
        let net = self.wins.saturating_sub(3 * self.losses + self.flat);
        Some(if self.last == 1 && net >= 2 && good >= flat + 2 && bad == 0 { 30 * net.min(4) as u64 } else { 0 })
    }
}

#[derive(Default)]
pub struct Profiles {
    ram_mib: u32,
    installed: [Installed; DYNAMIC],
    dynamic_loaded: usize,
    lanes: [[Lane; 2]; COUNT],
    pub dirty: bool,
    restored: u32,
    last_slot: usize,
}

impl Profiles {
    // Zero is a bounded automatic trial, positive ranks require verified returns.
    pub fn permit(&self, slot: usize, token: [u8;16], cpu: bool, power: u8, trial: bool) -> Option<u64> {
        let now = minute();
        let lane = if slot < COUNT {
            self.lanes[slot][cpu as usize]
        } else if token == [0;16] { return None; }
        else if let Some(app) = self.installed.iter().find(|a| a.token == token) {
            app.lanes[cpu as usize]
        } else {
            if !trial {return None;}
            self.available_slot(now)?;
            Lane::default()
        };
        lane.permit(now, power, trial)
    }

    pub fn follow(&mut self, slot: usize, token: [u8;16], cpu: bool, result: ResultKind, power: u8) {
        let lanes = if slot < COUNT { &mut self.lanes[slot] } else {
            let Some(app) = self.installed.iter_mut().find(|a| token != [0;16] && a.token == token)
                else { return };
            &mut app.lanes
        };
        let lane = &mut lanes[cpu as usize];
        let now = minute();
        if lane.live(now) && now - lane.at <= 31 && result != ResultKind::Unknown {
            lane.confirm(result, power);
            self.dirty = true;
        }
    }

    pub fn save_returns(&self, data: &mut [u8]) {
        let apps = self.lanes.iter().chain(self.installed.iter().map(|a| &a.lanes));
        for (lane, row) in apps.flatten().zip(data.chunks_exact_mut(4)) {
            row.copy_from_slice(&(lane.days | (lane.proof as u32) << 28).to_le_bytes());
        }
    }

    pub fn load_returns(&mut self, data: &[u8], trusted: bool) {
        let apps = self.lanes.iter_mut().chain(self.installed.iter_mut().map(|a| &mut a.lanes));
        for (lane, row) in apps.flatten().zip(data.chunks_exact(4)) {
            let days = u32::from_le_bytes(row.try_into().unwrap());
            if lane.at == 0 { continue; }
            let proof = (days >> 28) as u8;
            if trusted && matches!(proof, 0..=2 | 5 | 6) {
                lane.days = days & MASK;
                lane.proof = proof;
            } else {
                // MW43 covers two comparison methods and has no power tag.
                lane.days = Lane::without_wins(days & MASK);
                lane.proof = 0;
            }
        }
    }

    pub fn encode(&self, data: &mut [u8]) {
        for (lane, b) in self.lanes.iter().flatten().zip(data.chunks_exact_mut(8)) {
            b[..4].copy_from_slice(&lane.at.to_le_bytes());
            b[4..].copy_from_slice(&[lane.wins, lane.losses, lane.flat, lane.last]);
        }
    }

    pub fn decode(&mut self, data: &[u8]) {
        *self = Self {ram_mib:self.ram_mib, ..Default::default()};
        let now = minute();
        for (i, (lane, b)) in self.lanes.iter_mut().flatten().zip(data.chunks_exact(8)).enumerate() {
            let l = Lane { at: u32::from_le_bytes(b[..4].try_into().unwrap()),
                wins: b[4], losses: b[5], flat: b[6], last: b[7], days: 0, proof: 0 };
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

    #[cfg(history_probe)]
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
        let dynamic = self.installed.iter().filter(|a| a.lanes.iter().any(|l| l.live(now))).count();
        for app in &self.installed {
            blocked += app.lanes.iter().filter(|l| l.bonus(now).is_none()).count();
        }
        let _ = local_write!(t, "App profiles {} | Restored {} | Paused actions {}",
            "Uygulama profili {} | Yüklenen {} | Bekleyen işlem {}",
            learned + dynamic, self.restored.count_ones() as usize + self.dynamic_loaded, blocked);
        let _ = local_write!(t, " | Dynamic {}/{}", " | Dinamik {}/{}", dynamic, self.capacity(now));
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
    if lane.permit(now,2,false).is_some() || lane.permit(now,2,true) != Some(0)
        || lane.permit(now,0,true).is_some() {return false;}
    for d in 0..2 {
        let at = now + d*1440;
        lane.update(at, Better);
        lane.confirm(Better,2);
        if d == 0 && lane.permit(at+20,2,true).is_some() {return false;}
    }
    let at = now + 1500;
    if lane.permit(at,2,false) != Some(60) || lane.permit(at,1,false).is_some()
        || lane.permit(at+14*1440,2,false).is_some() {return false;}
    let confirmed = lane;
    for result in [Better, Unknown, Flat, Worse] {
        lane = confirmed;
        lane.update(at,result);
        if lane.permit(at+1600,2,false).is_some() {return false;}
    }
    lane = confirmed;
    lane.update(at, Better);
    lane.confirm(Better,1);
    if lane.evidence(at) != (1,0,0) || lane.permit(at+20,1,false).is_some() {return false;}
    lane.confirm(Worse,1);
    if lane.permit(at+1600,1,true).is_some() {return false;}
    lane = Lane::default();
    lane.update(now, Better);
    lane.returned(Better);
    lane.update(now + 30, Better);
    lane.returned(Better);
    if lane.bonus(now + 50) != Some(0) { return false; }
    lane.update(now + 1440, Better);
    lane.returned(Better);
    if lane.bonus(now + 1460) != Some(90) { return false; }
    lane.returned(Flat);
    lane.returned(Better);
    lane.returned(Unknown);
    if lane.evidence(now + 1440) != (1,1,0) { return false; }
    lane.update(now + 2880, Better);
    lane.returned(Flat);
    if lane.bonus(now + 3000).is_some() { return false; }
    lane.returned(Worse);
    if lane.bonus(now + 4000).is_some() || lane.recent(now + 16 * 1440) != 0 { return false; }
    lane = Lane::default();
    lane.update(now, Better);
    lane.update(now + 60, Better);
    if lane.bonus(now + 70).is_some() || lane.bonus(now + 90) != Some(0) {return false;}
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

const DYNAMIC: usize = 16;
pub const EXTRA_BYTES: usize = 32 * DYNAMIC;

#[derive(Default, Clone, Copy)]
struct Installed {
    token: identity_key::Token,
    lanes: [Lane; 2],
}

impl Installed {
    fn latest(&self) -> u32 { self.lanes[0].at.max(self.lanes[1].at) }
    fn replaceable(&self, now: u32) -> bool {
        self.lanes.iter().all(|l| l.bonus(now).is_some())
    }
}

impl Profiles {
    pub fn configure(&mut self, ram_mib: u32) { self.ram_mib = ram_mib; }

    fn capacity(&self, now: u32) -> usize {
        let (floor, limit) = match self.ram_mib {
            0..=6143 => (4, 8),
            6144..=12287 => (6, 12),
            _ => (8, 16),
        };
        let recent = self.installed.iter().filter(|a| a.latest() != 0
            && now.wrapping_sub(a.latest()) < 7 * 1440).count();
        (recent + 2).clamp(floor, limit)
    }

    // Contraction removes only cold entries with no pending retry hold.
    pub fn trim_capacity(&mut self) {
        let now = minute();
        let limit = self.capacity(now);
        let mut used = self.occupancy().0;
        while used > limit {
            let Some(i) = self.available_slot(now) else { break };
            self.installed[i] = Installed::default();
            self.dirty = true;
            used -= 1;
        }
    }

    pub fn occupancy(&self) -> (usize, usize) {
        let now = minute();
        (self.installed.iter().filter(|a| a.lanes.iter().any(|l| l.live(now))).count(),
            self.capacity(now))
    }

    fn available_slot(&self, now: u32) -> Option<usize> {
        let live = self.installed.iter().filter(|a| a.lanes.iter().any(|l| l.live(now))).count();
        if live < self.capacity(now) {
            return self.installed.iter().position(|a| !a.lanes.iter().any(|l| l.live(now)));
        }
        // On contraction replace cold profiles in place. Never evict a pending backoff.
        self.installed.iter().enumerate().filter(|(_,a)| a.latest() != 0 && a.replaceable(now)
            && a.lanes.iter().any(|l| l.live(now))).min_by_key(|(_,a)| a.latest()).map(|(i,_)| i)
    }

    pub fn save_dynamic(&self, data: &mut [u8]) {
        let now = minute();
        data.fill(0);
        for (app, b) in self.installed.iter().zip(data.chunks_exact_mut(32)) {
            if !app.lanes.iter().any(|l| l.live(now)) { continue; }
            b[..16].copy_from_slice(&app.token);
            for (l, row) in app.lanes.iter().zip(b[16..].chunks_exact_mut(8)) {
                if l.live(now) {
                    row[..4].copy_from_slice(&l.at.to_le_bytes());
                    row[4..].copy_from_slice(&[l.wins,l.losses,l.flat,l.last]);
                }
            }
        }
    }

    pub fn load_dynamic(&mut self, data: &[u8]) {
        self.installed = Default::default();
        self.dynamic_loaded = 0;
        let now = minute();
        for (app, b) in self.installed.iter_mut().zip(data.chunks_exact(32)) {
            let key: identity_key::Token = b[..16].try_into().unwrap();
            if key == [0;16] || data.chunks_exact(32).filter(|r| r[..16] == key).count() != 1 {
                continue;
            }
            for (lane, row) in app.lanes.iter_mut().zip(b[16..].chunks_exact(8)) {
                let l = Lane {at: u32::from_le_bytes(row[..4].try_into().unwrap()),
                    wins: row[4], losses: row[5], flat: row[6], last: row[7], days: 0, proof: 0};
                if l.live(now) && l.wins + l.losses + l.flat <= 15
                    && match l.last {
                        1 => l.wins > 0,
                        2 => l.flat > 0,
                        3 => l.losses > 0,
                        _ => true,
                    } {
                    *lane = l;
                }
            }
            if app.latest() != 0 {
                app.token = key;
                self.dynamic_loaded += 1;
            }
        }
    }

    #[cfg(history_probe)]
    pub fn dynamic_bonus(&self, token: [u8;16], cpu: bool) -> Option<u64> {
        if token == [0;16] { return None; }
        let now = minute();
        if let Some(app) = self.installed.iter().find(|a| a.token == token) {
            return app.lanes[cpu as usize].bonus(now);
        }
        self.available_slot(now).map(|_| 0)
    }

    pub fn dynamic_record(&mut self, token: [u8;16], cpu: bool, result: ResultKind) {
        if token == [0;16] {return;}
        let now = minute();
        let index = self.installed.iter().position(|a| a.token == token).or_else(|| {
            self.available_slot(now)
        });
        let Some(i) = index else {return;};
        let app = &mut self.installed[i];
        if app.token != token {
            *app = Installed {token, ..Default::default()};
        }
        app.lanes[cpu as usize].update(now, result);
        self.dirty = true;
    }

    pub fn outcome(&mut self, slot: usize, token: [u8;16], cpu: bool, result: ResultKind) {
        if slot < COUNT { self.record(slot, cpu, result); }
        else { self.dynamic_record(token, cpu, result); }
    }
}

#[cfg(history_probe)]
#[inline(never)]
fn proof_roundtrip() -> bool {
    use ResultKind::*;
    let mut p = Profiles::default();
    let mut data = [0; EXTRA_BYTES];
    let now = minute();
    let mut daily = [0; RETURN_BYTES];
    let mut l = Lane::default();
    for age in [1500,60] {
        l.update(now-age,Better);
        l.confirm(Better,2);
    }
    p.installed[0] = Installed {token:[20;16],lanes:[l, Lane::default()]};
    p.save_dynamic(&mut data);
    p.save_returns(&mut daily);
    p.load_dynamic(&data);
    p.load_returns(&daily,true);
    if p.permit(COUNT,[20;16],false,2,false) != Some(60)
        || p.permit(COUNT,[20;16],true,2,false).is_some()
        || p.permit(COUNT,[21;16],false,2,false).is_some()
        || p.permit(COUNT,[0;16],false,2,true).is_some() {return false;}
    p.load_returns(&daily,false);
    p.permit(COUNT,[20;16],false,2,false).is_none()
}

#[cfg(history_probe)]
#[inline(never)]
pub fn dynamic_tests() -> bool {
    use ResultKind::*;
    if !proof_roundtrip() {return false;}
    let mut p = Profiles::default();
    let mut data = [0; EXTRA_BYTES];
    let now = minute();
    if p.capacity(now) != 4 {return false;}
    p.configure(8000);
    if p.capacity(now) != 6 {return false;}
    p.configure(16000);
    if p.capacity(now) != 8 {return false;}
    for i in 1..=16 {p.dynamic_record([i;16],true,Worse);}
    if p.occupancy() != (16,16) || p.capacity(now + 8*1440) != 8 {return false;}
    p.configure(8000);
    if p.capacity(now) != 12 || p.dynamic_bonus([17;16],false).is_some() {return false;}
    p.trim_capacity();
    if p.occupancy().0 != 16 { return false; }
    for a in &mut p.installed { a.lanes[1].at = now - 8*1440; }
    p.trim_capacity();
    if p.occupancy() != (6,6) {return false;}
    p = Profiles::default();
    for i in 1..=8 { p.dynamic_record([i;16],true,Worse); }
    if p.dynamic_bonus([9;16],true).is_some() || p.dynamic_bonus([0;16],false).is_some() {return false;}
    p.dynamic_record([9;16],true,Better);
    p.save_dynamic(&mut data);
    p.load_dynamic(&data);
    if p.dynamic_loaded != 8 || p.dynamic_bonus([1;16],true).is_some()
        || p.dynamic_bonus([1;16],false) != Some(0) {return false;}
    data[32..48].fill(1);
    data[64+31] = 99;
    data[96+24..96+28].copy_from_slice(&(minute() - MONTH).to_le_bytes());
    p.load_dynamic(&data);
    if p.dynamic_loaded != 4 || p.dynamic_bonus([1;16],true) != Some(0) {return false;}
    p.dynamic_record([9;16],false,Flat);
    p.save_dynamic(&mut data);
    p.load_dynamic(&data);
    if p.dynamic_bonus([9;16],false).is_some() || p.dynamic_bonus([9;16],true) != Some(0) {
        return false;
    }
    p.dynamic_record([10;16], true, Better);
    p.dynamic_record([10;16], true, Better);
    p.save_dynamic(&mut data);
    for row in data.chunks_exact_mut(32) {
        if row[..16] == [10;16] {
            row[24..28].copy_from_slice(&(minute() - 20).to_le_bytes());
        }
    }
    p.load_dynamic(&data);
    p.dynamic_bonus([10;16], true) == Some(0) && p.dynamic_bonus([10;16], false) == Some(0)
}
