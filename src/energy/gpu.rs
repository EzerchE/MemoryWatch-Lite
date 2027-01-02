//! Windows GPU Engine running time (100 ns). Only volatile keys and totals survive a read.
use super::*;

#[derive(Clone, Copy, Default)]
struct Point {
    key: u64,
    ticks: u64,
    pid: u32,
    percent: u16,
}
pub(crate) struct Gpu {
    points: [Point; 256],
    len: usize,
    last: u64,
    retry: u64,
    #[cfg(qa)]
    pub peak_kib: u32,
}
#[derive(Clone, Copy, Default)]
struct Node {
    key: u64,
    busy: u64,
}

fn keys(name: &[u8]) -> Option<(u32, u64)> {
    let mut hash = 0xcbf29ce484222325u64;
    let mut pid = 0u32;
    let mut split = false;
    let mut n = 0;
    for c in name.chunks_exact(2) {
        if c[1] != 0 {
            return None;
        }
        let x = c[0];
        if x == 0 {
            return (split && n > 20).then_some((pid, hash));
        }
        if n < 4 {
            if x != b"pid_"[n] {
                return None;
            }
        } else if !split {
            if x == b'_' && n > 4 {
                split = true;
            } else if x.is_ascii_digit() {
                pid = pid.checked_mul(10)?.checked_add((x - 48) as u32)?;
            } else {
                return None;
            }
        } else {
            hash = (hash ^ x as u64).wrapping_mul(0x100000001b3);
        }
        n += 1;
    }
    None
}
fn word(b: &[u8], off: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?) as usize)
}
impl Gpu {
    // Keep each process on its busiest engine. Parallel engines are not additive.
    pub(crate) fn share(&self, pid: u32) -> Option<u8> {
        self.points[..self.len]
            .iter()
            .filter(|p| p.pid == pid)
            .map(|p| (p.percent / 100) as u8)
            .max()
    }
    #[inline(never)]
    pub(crate) fn group(&self, belongs: impl Fn(u32) -> bool) -> Option<u8> {
        let mut nodes = [Node::default(); 64];
        let mut n = 0;
        for p in &self.points[..self.len] {
            if !belongs(p.pid) {
                continue;
            }
            let j = nodes[..n].iter().position(|x| x.key == p.key).unwrap_or(n);
            let x = nodes.get_mut(j)?;
            if j == n {
                x.key = p.key;
                n += 1;
            }
            x.busy += p.percent as u64;
        }
        nodes[..n]
            .iter()
            .map(|x| (x.busy / 100).min(100) as u8)
            .max()
    }
    pub fn reset(&mut self) {
        self.len = 0;
        self.last = 0;
        self.retry = 0;
    }
    #[inline(never)]
    fn decode(&mut self, b: &[u8], ms: u64) -> Option<u32> {
        if b.len() < 72
            || word(b, 0)? != b.len()
            || word(b, 4)? != 1
            || word(b, 48)? != 0
            || word(b, 52)? != 4
            || word(b, 56)? != b.len() - 48
            || word(b, 64)? != b.len() - 64
        {
            return None;
        }
        let rows = word(b, 68)?;
        if !(1..=2048).contains(&rows) {
            return None;
        }
        let mut nodes = [Node::default(); 64];
        let mut count = 0;
        let mut start = 72;
        let mut used = 0;
        let mut matched = 0;
        for _ in 0..rows {
            let size = word(b, start)?;
            if !(16..=1024).contains(&size) || size % 8 != 0 {
                return None;
            }
            let end = start + size;
            let name = b.get(start + 8..end)?;
            if word(b, end)? != 8 || word(b, end + 4)? != 16 {
                return None;
            }
            let ticks = u64::from_le_bytes(b.get(end + 8..end + 16)?.try_into().ok()?);
            start = end + 16;
            if ticks == 0 {
                continue;
            }
            let (pid, engine) = keys(name)?;
            if used == self.points.len() {
                return None;
            }
            let mut percent = 0;
            // Keep unmatched previous entries in the tail, even when rows reorder.
            if let Some(j) = self.points[used..self.len]
                .iter()
                .position(|p| p.pid == pid && p.key == engine)
            {
                self.points.swap(used, used + j);
                if let Some(delta) = ticks.checked_sub(self.points[used].ticks) {
                    let idx = nodes[..count]
                        .iter()
                        .position(|n| n.key == engine)
                        .unwrap_or(count);
                    let node = nodes.get_mut(idx)?;
                    if idx == count {
                        node.key = engine;
                        count += 1;
                    }
                    if (15000..=45000).contains(&ms) {
                        percent = (delta / ms).min(10000) as u16;
                    }
                    node.busy = node.busy.checked_add(delta)?;
                    matched += 1;
                }
            } else if self.len < self.points.len() {
                self.points[self.len] = self.points[used];
                self.len += 1;
            }
            self.points[used] = Point {
                key: engine,
                ticks,
                pid,
                percent,
            };
            used += 1;
        }
        if start != b.len() {
            return None;
        }
        self.len = used;
        if !(15000..=45000).contains(&ms) || (used != 0 && matched == 0) {
            return Some(101);
        }
        let peak = nodes[..count].iter().map(|n| n.busy).max().unwrap_or(0);
        if peak > ms * 10500 {
            return Some(101);
        }
        Some((peak / (ms * 100)).min(100) as u32)
    }
    #[inline(never)]
    pub unsafe fn sample(&mut self, now: u64) -> Option<u32> {
        if now < self.retry {
            return None;
        }
        let mut q = 0;
        let mut id = [
            0x978c167du32,
            0x4d9c4764,
            0x74142498,
            0x81dc5173,
            0,
            48,
            2,
            u32::MAX,
            0,
            0,
            42,
            0,
        ];
        let mut out = None;
        if PerfOpenQueryHandle(0, &mut q) == 0 {
            if PerfAddCounters(q, id.as_mut_ptr(), 48) == 0 && id[4] == 0 {
                const CAP: usize = 192 * 1024;
                let ptr = pool_alloc(0, CAP, 0x3000, 4);
                if !ptr.is_null() {
                    let mut n = 0;
                    if PerfQueryCounterData(q, ptr.cast(), CAP as u32, &mut n) == 0
                        && n as usize <= CAP
                    {
                        let ms = if self.last == 0 {
                            0
                        } else {
                            now.saturating_sub(self.last)
                        };
                        out = self.decode(core::slice::from_raw_parts(ptr, n as usize), ms);
                    }
                    #[cfg(qa)]
                    {
                        let mut m: Mem = zeroed();
                        m.cb = size_of::<Mem>() as u32;
                        if K32GetProcessMemoryInfo(-1, &mut m, m.cb) != 0 {
                            self.peak_kib = self.peak_kib.max((m.private_ws / 1024) as u32);
                        }
                    }
                    VirtualFree(ptr as usize, 0, 0x8000);
                }
            }
            PerfCloseQueryHandle(q);
        }
        if out.is_none() {
            self.reset();
            self.retry = now + 300000;
        } else {
            self.last = now;
        }
        out.filter(|&x| x <= 100)
    }
}

#[cfg(bg_probe)]
#[inline(never)]
pub(crate) fn tests(g: &mut Gpu) -> bool {
    let mut b = [0u8; 360];
    let put = |b: &mut [u8], i: usize, x: u32| b[i..i + 4].copy_from_slice(&x.to_le_bytes());
    for (i, x) in [(0, 360), (4, 1), (52, 4), (56, 312), (64, 296), (68, 3)] {
        put(&mut b, i, x);
    }
    for i in 0..3 {
        let p = 72 + 96 * i;
        put(&mut b, p, 80);
        for (j, c) in b"pid_1_luid_0_phys_0_eng_0".iter().enumerate() {
            b[p + 8 + j * 2] = *c;
        }
        b[p + 16] += i as u8;
        if i == 2 {
            b[p + 8 + 24 * 2] = 49;
        }
        put(&mut b, p + 80, 8);
        put(&mut b, p + 84, 16);
        put(&mut b, p + 88, 1);
    }
    if g.decode(&b, 0) != Some(101) {
        return false;
    }
    for (i, v) in [60000001, 75000001, 90000001].iter().enumerate() {
        put(&mut b, 160 + 96 * i, *v);
    }
    b[72..].rotate_left(96);
    let ok = g.decode(&b, 15000) == Some(90)
        && g.share(1) == Some(40)
        && g.share(2) == Some(50)
        && g.share(3) == Some(60)
        && g.share(4) == None
        && g.group(|_| true) == Some(90)
        && g.group(|pid| pid != 2) == Some(60)
        && g.group(|pid| pid == 4).is_none();
    put(&mut b, 72, u32::MAX);
    let bad = g.decode(&b, 15000).is_none();
    g.reset();
    ok && bad
}
