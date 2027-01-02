//! Windows Processor Information(_Total) ActualFrequency and its base.
//! Two adjacent snapshots give a machine-wide interval estimate, not a core clock.
use super::*;

#[derive(Default)]
pub struct Clock {
    previous: Option<(u64, u32)>,
    last: u64,
    retry: u64,
    pub valid: u32,
    pub low: u32,
    pub high: u32,
}

fn parse(b: &[u32]) -> Option<(u64, u32)> {
    // PERF_DATA_HEADER and two successful PERF_SINGLE_COUNTER blocks.
    if b.len() != 28
        || b[..2] != [112, 2]
        || b[12..18] != [0, 1, 32, 0, 8, 16]
        || b[20..26] != [0, 1, 32, 0, 4, 16]
    {
        return None;
    }
    Some(((b[19] as u64) << 32 | b[18] as u64, b[26]))
}

#[inline(never)]
unsafe fn read() -> Option<(u64, u32)> {
    let mut q = 0;
    if PerfOpenQueryHandle(0, &mut q) != 0 {
        return None;
    }
    // Processor Information GUID and UTF-16 "_Total". No wildcard per-core scan.
    let mut ids = [[
        0xb4fc721au32,
        0x476f0378,
        0xa7a5ba89,
        0x360b819f,
        0,
        56,
        33,
        0xffffffff,
        0,
        0,
        0x0054005f,
        0x0074006f,
        0x006c0061,
        0,
    ]; 2];
    ids[1][6] = 34;
    let mut buf = [0u64; 14];
    let mut n = 0;
    let ok = PerfAddCounters(q, ids.as_mut_ptr().cast(), 112) == 0
        && ids.iter().all(|id| id[4] == 0)
        && PerfQueryCounterData(q, buf.as_mut_ptr().cast(), 112, &mut n) == 0
        && n == 112;
    PerfCloseQueryHandle(q);
    if !ok {
        return None;
    }
    parse(core::slice::from_raw_parts(buf.as_ptr().cast(), 28))
}

fn average(prev: (u64, u32), next: (u64, u32)) -> Option<u32> {
    let ticks = next.1.wrapping_sub(prev.1) as u64;
    if ticks == 0 || ticks > i32::MAX as u64 {
        return None;
    }
    let mhz = next.0.checked_sub(prev.0)?.checked_add(ticks / 2)? / ticks;
    (100..=15000).contains(&mhz).then_some(mhz as u32)
}

impl Clock {
    pub fn reset(&mut self) {
        self.previous = None;
        self.retry = 0;
    }
    pub unsafe fn sample(&mut self, now: u64) -> Option<u32> {
        if now < self.retry {
            return None;
        }
        let Some(pair) = read() else {
            self.previous = None;
            self.retry = now + 300000;
            return None;
        };
        let old = self.previous.replace(pair);
        let gap = now.saturating_sub(self.last);
        self.last = now;
        if !(15000..=45000).contains(&gap) {
            return None;
        }
        let v = average(old?, pair)?;
        self.valid += 1;
        if self.low == 0 || v < self.low {
            self.low = v
        }
        self.high = self.high.max(v);
        Some(v)
    }
}

#[cfg(stall_probe)]
pub fn tests() -> bool {
    let mut b = [0; 28];
    b[..2].copy_from_slice(&[112, 2]);
    b[12..18].copy_from_slice(&[0, 1, 32, 0, 8, 16]);
    b[20..26].copy_from_slice(&[0, 1, 32, 0, 4, 16]);
    b[18] = 12;
    b[19] = 1;
    b[26] = 100;
    if parse(&b) != Some(((1u64 << 32) + 12, 100)) {
        return false;
    }
    b[20] = 1;
    parse(&b).is_none()
        && parse(&b[..26]).is_none()
        && average((0, u32::MAX - 9), (48000, 10)) == Some(2400)
        && average((100, 10), (99, 20)).is_none()
        && average((100, 10), (2400, 10)).is_none()
        && average((100, 10), (u64::MAX, 11)).is_none()
}
