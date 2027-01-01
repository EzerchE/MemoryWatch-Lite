//! A matched return is a second observation, not proof of causation.
use super::{
    benefit::ResultKind::{self, *},
    *,
};

pub const DAYS: usize = 14;
pub const BYTES: usize = 8 * DAYS;
#[derive(Default, Clone, Copy)]
pub struct Baseline {
    pub kib: u32,
    pub power: u8,
}
impl Baseline {
    pub unsafe fn sample(h: H) -> Self {
        let mut m: Mem = zeroed();
        m.cb = size_of::<Mem>() as u32;
        if K32GetProcessMemoryInfo(h, &mut m, m.cb) == 0 {
            return Self::default();
        }
        Self {
            kib: (m.private_ws / 1024).min(u32::MAX as usize) as u32,
            power: performance::read().power,
        }
    }
    // A positive short-term result needs fresh evidence before lowering risk.
    pub fn assess(
        self,
        end: Self,
        cpu: bool,
        initial: ResultKind,
        stall: bool,
    ) -> (usize, ResultKind) {
        if stall || initial == Worse {
            return (if cpu { 6 } else { 3 }, Worse);
        }
        if initial == Unknown || self.power == 0 || self.power != end.power {
            return (7, Unknown);
        }
        if cpu {
            return if initial == Better {
                (4, Better)
            } else {
                (5, Flat)
            };
        }
        if self.kib == 0 || end.kib == 0 {
            return (7, Unknown);
        }
        if initial == Flat {
            return (2, Flat);
        }
        if self.kib.saturating_sub(end.kib) >= 1024 {
            (0, Better)
        } else {
            (1, Flat)
        }
    }
}
pub struct Ledger(pub [u8; BYTES]);
impl Default for Ledger {
    fn default() -> Self {
        Self([0; BYTES])
    }
}
impl Ledger {
    pub fn advance(&mut self, gap: u32) {
        let n = (gap as usize).min(DAYS) * 8;
        self.0.copy_within(..BYTES - n, n);
        self.0[..n].fill(0)
    }
    pub fn record(&mut self, slot: usize) {
        self.0[slot] = self.0[slot].saturating_add(1);
    }
    fn totals(&self, gap: u32) -> [u32; 8] {
        let mut v = [0; 8];
        for row in self
            .0
            .chunks_exact(8)
            .take(DAYS.saturating_sub(gap as usize))
        {
            for (x, n) in v.iter_mut().zip(row) {
                *x += *n as u32;
            }
        }
        v
    }
    pub fn describe(&self, gap: u32, t: &mut Text) {
        let [kept, lost, flat, bad, clean, same, harm, skip] = self.totals(gap);
        let _=local_write!(t,"14d returns | RAM kept {} / rebound {} | CPU clean {} | flat {} / adverse {} / skipped {}","14 günlük dönüşler | RAM korundu {} / geri arttı {} | CPU sorunsuz {} | aynı {} / olumsuz {} / atlandı {}",kept,lost,clean,flat+same,bad+harm,skip);
    }
}
#[cfg(bg_probe)]
pub fn tests() -> bool {
    let a = Baseline {
        kib: 40000,
        power: 1,
    };
    let b = Baseline { kib: 38976, ..a };
    let mut l = Ledger::default();
    if a.assess(b, false, Better, false) != (0, Better)
        || a.assess(a, false, Better, false) != (1, Flat)
        || a.assess(b, false, Flat, false) != (2, Flat)
        || a.assess(b, false, Better, true) != (3, Worse)
        || a.assess(b, true, Better, false) != (4, Better)
        || a.assess(b, true, Flat, false) != (5, Flat)
        || a.assess(b, true, Better, true) != (6, Worse)
        || a.assess(Baseline { power: 2, ..b }, false, Better, false) != (7, Unknown)
        || a.assess(Default::default(), false, Better, false) != (7, Unknown)
    {
        return false;
    }
    for _ in 0..300 {
        l.record(0)
    }
    l.advance(13);
    l.record(1);
    if l.totals(0)[..2] != [255, 1] || l.totals(1)[..2] != [0, 1] {
        return false;
    }
    l.advance(1);
    if l.totals(0)[..2] != [0, 1] {
        return false;
    }
    l.advance(30);
    l.totals(0) == [0; 8]
}
