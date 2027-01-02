//! Recurrence never grants eligibility. It ranks or vetoes already eligible trials.
use super::*;
use benefit::ResultKind;

const WINDOW: u64 = 30 * 60_000;
const FRESH: u64 = 120_000;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Key {
    pid: u32,
    born: u64,
    cpu: bool,
}

#[derive(Clone, Copy, Default)]
struct Record {
    key: Key,
    episode: u16,
    last: u64,
    repeated: bool,
    tried: u16,
    retry: u64,
    credit: u8,
}

impl Record {
    fn rank(self, now: u64) -> Option<u64> {
        if now < self.retry { return None; }
        if self.tried != 0 && self.tried == self.episode && now.saturating_sub(self.last) <= WINDOW { return None; }
        if !self.repeated || now.saturating_sub(self.last) > FRESH { return Some(0); }
        // The maximum ordinary score is 2176. Never stack more than two credits.
        Some(2200 + 100 * self.credit as u64)
    }

    fn learn(&mut self, now: u64, result: ResultKind) {
        use ResultKind::*;
        let wait = match result {
            Better => {
                self.credit = (self.credit + 1).min(2);
                15 * 60_000
            }
            Flat => 60 * 60_000,
            Worse => 6 * 60 * 60_000,
            Unknown => 30 * 60_000,
        };
        if result != Better { self.credit = 0; }
        self.retry = self.retry.max(now.saturating_add(wait));
    }
}

#[derive(Default)]
pub(super) struct Coach {
    records: [Record; 12],
    selected: Option<Key>,
    pending: Option<Key>,
    repeats: u32,
    trials: u32,
    outcomes: [u32; 4],
}

impl Coach {
    fn observe(&mut self, key: Key, episode: u16, now: u64) {
        if key.pid <= 4 || key.born == 0 || episode == 0 || episode == u16::MAX { return; }
        if let Some(r) = self.records.iter_mut().find(|r| r.key == key) {
            let gap = now.saturating_sub(r.last);
            if r.episode != episode {
                r.repeated = gap <= WINDOW;
                if r.repeated { self.repeats = self.repeats.saturating_add(1); }
                r.episode = episode;
            } else if gap > WINDOW {
                r.repeated = false;
            }
            r.last = now;
            return;
        }
        // Never evict an in-flight decision or a negative cooldown.
        if let Some(r) = self.records.iter_mut()
            .filter(|r| r.retry <= now && Some(r.key) != self.pending && Some(r.key) != self.selected)
            .min_by_key(|r| r.last) {
            *r = Record {key, episode, last: now, ..Default::default()};
        }
    }

    pub(super) fn rank(&self, app: Seen, cpu: bool, now: u64) -> Option<u64> {
        let k = Key { pid: app.id, born: app.born, cpu };
        self.records.iter().find(|r| r.key == k).map_or(Some(0), |r| r.rank(now))
    }

    pub(super) fn choose(&mut self, app: Seen, cpu: bool, bonus: u64) {
        self.selected = (bonus > 0).then_some(Key {pid: app.id, born: app.born, cpu});
    }

    pub(super) fn selected(&self) -> bool { self.selected.is_some() }
    pub(super) fn guarded(&self) -> bool { self.selected.is_some() || self.pending.is_some() }

    pub(super) fn applied(&mut self) {
        self.pending = self.selected.take();
        if let Some(r) = self.records.iter_mut().find(|r| Some(r.key) == self.pending) {
            r.tried = r.episode;
            self.trials = self.trials.saturating_add(1);
        }
    }

    pub(super) fn finish(&mut self, result: ResultKind, now: u64) {
        let Some(k) = self.pending.take() else {return};
        if let Some(r) = self.records.iter_mut().find(|r| r.key == k) {
            r.learn(now, result);
            let n = &mut self.outcomes[match result {
                ResultKind::Better => 0, ResultKind::Flat => 1,
                ResultKind::Worse => 2, ResultKind::Unknown => 3,
            }];
            *n = n.saturating_add(1);
        }
    }

    pub(super) fn cancel(&mut self) {self.selected = None;}

    pub(super) fn describe(&self, t: &mut Text) {
        let [good, flat, bad, unknown] = self.outcomes;
        let _ = local_write!(t,
            "Repeat events {} | Trials {} | Better {} / flat {} / worse {} / unclear {}\n",
            "Tekrar {} | Deneme {} | İyi {} / aynı {} / kötü {} / belirsiz {}\n",
            self.repeats,self.trials,good,flat,bad,unknown);
    }
}

impl Target {
    pub fn incidents(&mut self, ev: &evidence::Monitor, e: &energy::Energy, now: u64) {
        let (ac, dc, _, _, cause, _, _, _) = e.status(now);
        self.safe_power = if ac {2} else if dc {1} else {0};
        self.safe_until = if ac != dc && cause == 0 && e.mode != 2 && !e.startup.observing() {
            now + 45_000
        } else { 0 };
        if self.safe_until == 0 && self.lease.calibrating && self.lease.handle != 0 {
            unsafe { self.restore(); }
        }
        self.timing.refresh(now,ev.compression_cpu(now));
        self.store_busy_until = if ev.compression_cpu(now).is_some_and(|pct| pct>=100) {
            now + 30_000
        } else { 0 };
        self.opening.refresh(ev, e, now);
        if !self.enabled() { return; }
        for (cpu, episode) in [(true, e.health.cpu.episodes), (false, e.health.memory.episodes)] {
            if let Some((pid, born)) = ev.candidate(cpu, now) {
                self.coach.observe(Key {pid, born, cpu}, episode, now);
            }
        }
    }
    pub fn describe_incidents(&self, t: &mut Text) {
        self.profiles.describe(t);
        self.opening.describe(t);
        self.coach.describe(t);
    }
}

#[cfg(bg_probe)]
#[inline(never)]
pub(super) fn tests() -> bool {
    use ResultKind::*;
    let mut c = Coach::default();
    let app = Seen {id: 50, born: 99, ..Default::default()};
    let k = Key {pid: 50, born: 99, cpu:true};
    c.observe(k, 1, 1000);
    c.observe(k, 1, 2000);
    if c.rank(app,true,2000) != Some(0) {return false}
    c.observe(k, 2, 100000);
    if c.rank(app,true,100000) != Some(2200) || c.rank(app,false,100000) != Some(0)
        || c.rank(Seen{born:100,..app},true,100000) != Some(0)
        || c.rank(app,true,221000) != Some(0) {return false}
    c.choose(app,true,2200);
    c.applied();
    c.finish(Better,110000);
    if c.rank(app,true,111000).is_some() {return false}
    c.observe(k,3,1100000);
    if c.rank(app,true,1100000) != Some(2300) {return false}
    c.choose(app,true,2300);
    c.applied();
    c.finish(Worse,1110000);
    c.observe(k,4,1200000);
    if c.rank(app,true,1200000).is_some() || c.outcomes != [1,0,1,0] {return false}
    for (result,wait) in [(Flat,3600000),(Unknown,1800000)] {
        let mut r = Record::default();
        r.learn(1,result);
        if r.rank(wait).is_some() || r.rank(wait+1) != Some(0) {return false}
    }
    c.observe(Key {cpu:false,..k},1,1000);
    c.observe(Key {cpu:false,..k},2,WINDOW+2000);
    c.rank(app,false,WINDOW+2000) == Some(0)
}
