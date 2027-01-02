//! Recent per-process evidence. Slots never grant permission to change a process.
use super::*;
pub const CPU: usize = 0;
pub const GPU: usize = 1;
pub const IO: usize = 2;
pub const RAM: usize = 3;

// CPU % of one logical processor, busiest GPU engine %, read MiB/s, private resident 8 MiB units.
#[derive(Default, Clone, Copy)]
pub struct Trend {
    mean: [u8; 4],
    previous: [u8; 4],
}
fn clip(v: u64) -> u8 {
    v.min(255) as u8
}
impl Trend {
    pub fn advance(
        &mut self,
        ms: u64,
        cpu: u32,
        gpu: Option<u8>,
        reads: Option<u64>,
        mib: u32,
    ) -> [u8; 4] {
        if !(15000..=45000).contains(&ms) {
            *self = Self::default();
            return [0; 4];
        }
        let raw = [
            clip(cpu as u64),
            gpu.unwrap_or(0),
            clip(reads.unwrap_or(0).saturating_mul(1000) / ms / (1024 * 1024)),
            if mib == u32::MAX {
                0
            } else {
                clip(mib as u64 / 8)
            },
        ];
        let mut out = [0; 4];
        for i in 0..4 {
            let x = raw[i];
            let old = self.previous[i];
            let mean = if old == 0 || x == 0 {
                x
            } else {
                ((self.mean[i] as u16 * 3 + x as u16 + 2) / 4) as u8
            };
            self.mean[i] = mean;
            self.previous[i] = x;
            let floor = [25, 10, 1, 8][i];
            if old >= floor && x >= floor {
                out[i] = mean.min(x);
            }
        }
        out
    }
}
#[derive(Default, Clone, Copy)]
pub(super) struct Evidence {
    id: u32,
    born: u64,
    at: u64,
    values: [u8; 4],
}
impl Evidence {
    fn protected(self, a: Seen, now: u64) -> bool {
        let v = self.current(a, now);
        v[GPU] > 0 || v[IO] > 0
    }
    fn current(self, a: Seen, now: u64) -> [u8; 4] {
        if self.id == a.id
            && self.born == a.born
            && self.born != 0
            && now.wrapping_sub(self.at) <= 45000
        {
            self.values
        } else {
            [0; 4]
        }
    }
}
fn rank(values: [u8; 4], cpu: bool, proof: u64, base: u64) -> u64 {
    if proof == 0 {
        return base;
    }
    let strength = if cpu {
        values[CPU].min(100) as u64
    } else {
        (values[RAM] as u64 * 100 / 64).min(100)
    };
    // Matched outcomes outrank exploratory trials. Combine proof and contribution,
    // leaving age, recurrence and startup ranking as tie breakers.
    1_000_000 + proof * (100 + strength) * 10 + base
}
impl Target {
    pub fn observe_load(&mut self, id: u32, born: u64, values: [u8; 4], now: u64) {
        if let Some(i) = self.seen.iter().position(|a| a.id == id && a.born == born) {
            self.loads[i] = Evidence {
                id,
                born,
                at: now,
                values,
            };
        }
    }
    pub(super) fn group_member(&self, i: usize, now: u64) -> bool {
        let a = self.seen[i];
        self.families.protects(a.id, a.born, now)
    }
    pub(super) fn active_work(&self, i: usize, now: u64) -> bool {
        self.loads[i].protected(self.seen[i], now)
    }
    pub(super) fn utility(&self, i: usize, cpu: bool, proof: u64, base: u64, now: u64) -> u64 {
        rank(self.loads[i].current(self.seen[i], now), cpu, proof, base)
    }
}
#[cfg(bg_probe)]
pub(super) fn tests() -> bool {
    let mut t = Trend::default();
    if t.advance(15000, 80, Some(22), Some(30 << 20), 128) != [0; 4] {
        return false;
    }
    let v = t.advance(15000, 80, Some(22), Some(30 << 20), 128);
    if v != [80, 22, 2, 16]
        || t.advance(15000, 0, None, None, u32::MAX) != [0; 4]
        || t.advance(45001, 80, Some(22), Some(30 << 20), 128) != [0; 4]
    {
        return false;
    }
    let a = Seen {
        id: 7,
        born: 10,
        ..Default::default()
    };
    let e = Evidence {
        id: 7,
        born: 10,
        at: 100,
        values: v,
    };
    e.protected(a, 101)
        && !e.protected(a, 45101)
        && (Evidence {
            values: [0, 0, 1, 0],
            ..e
        })
        .protected(a, 101)
        && (Evidence {
            values: [0, 15, 0, 0],
            ..e
        })
        .protected(a, 101)
        && !(Evidence {
            values: [80, 0, 0, 16],
            ..e
        })
        .protected(a, 101)
        && e.current(a, 45100) == v
        && e.current(Seen { born: 11, ..a }, 101) == [0; 4]
        && e.current(a, 45101) == [0; 4]
        && rank(v, true, 60, 0) > rank(v, false, 60, 2000)
        && rank(v, false, 120, 0) > rank(v, true, 60, 2000)
        && rank([0, 0, 0, 80], false, 60, 0) > rank([0, 0, 0, 80], true, 60, 0)
        && rank(v, false, 0, 20) == 20
}
