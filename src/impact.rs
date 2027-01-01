//! Evidence may veto an action, never authorize one by itself.
use super::*;
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    pub born: u64,
}
#[derive(Default, Clone, Copy)]
struct Reading {
    at: u64,
    cpu: u64,
    bytes: u64,
    mib: u32,
}
unsafe fn older(p: Process, child: u32) -> bool {
    let h = OpenProcess(0x1000, 0, child);
    if h == 0 {
        return false;
    }
    let ok = times(h).is_some_and(|(b, _)| p.born <= b);
    CloseHandle(h);
    ok
}
impl Process {
    unsafe fn read(self, now: u64) -> Option<Reading> {
        let h = OpenProcess(0x1000, 0, self.id);
        if h == 0 {
            return None;
        }
        let mut m: Mem = zeroed();
        m.cb = size_of::<Mem>() as u32;
        let mut io = [0u64; 6];
        let sample = times(h);
        let ok = GetProcessIoCounters(h, io.as_mut_ptr()) != 0
            && K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0;
        CloseHandle(h);
        let (born, cpu) = sample?;
        if !ok || born != self.born {
            return None;
        }
        Some(Reading {
            at: now,
            cpu,
            bytes: io[3].checked_add(io[4])?,
            mib: (m.private_ws as u64 / M) as u32,
        })
    }
}

#[derive(Default, Clone, Copy)]
pub struct Cost {
    pub mib: u32,
    pub cpu: u32,
    pub score: u32,
    pub at: u64,
}
#[derive(Default, Clone, Copy)]
struct Meter {
    base: Reading,
    ram: [u32; 3],
    cpu: [u32; 3],
    n: u8,
}
impl Meter {
    fn push(&mut self, s: Reading, total: u32) -> Option<Cost> {
        let old = self.base;
        let dt = s.at.saturating_sub(old.at);
        if old.at == 0 || dt > 45000 || s.cpu < old.cpu || total == 0 {
            *self = Self {
                base: s,
                ..Default::default()
            };
            return Some(Cost::default());
        }
        if dt < 30000 {
            return None;
        }
        self.base = s;
        self.ram.rotate_left(1);
        self.cpu.rotate_left(1);
        self.ram[2] = s.mib.min(old.mib);
        // Tenths of a percent of a single logical processor.
        self.cpu[2] = ((s.cpu - old.cpu) / (dt * 10)).min(1000) as u32;
        self.n = (self.n + 1).min(3);
        if self.n < 3 {
            return None;
        }
        let mib = *self.ram.iter().min().unwrap();
        let cpu = *self.cpu.iter().min().unwrap();
        let floor = (total / 64).clamp(96, 384);
        let score = (mib.saturating_mul(100) / floor).max(cpu * 2);
        Some(Cost {
            mib,
            cpu,
            score,
            at: s.at,
        })
    }
}
#[derive(Default, Clone, Copy)]
struct Track {
    process: Process,
    last: Reading,
    quiet: bool,
    peer: u32,
    hit: u64,
    until: u64,
}
impl Track {
    fn update(&mut self, s: Reading, peer: u32, switched: u64, direct: bool) -> bool {
        let old = self.last;
        self.last = s;
        let dt = s.at.saturating_sub(old.at);
        let valid =
            old.at != 0 && (3000..=12000).contains(&dt) && s.cpu >= old.cpu && s.bytes >= old.bytes;
        let mut linked = direct;
        if valid {
            let cpu = s.cpu - old.cpu;
            let io = s.bytes - old.bytes;
            // Only count a burst crossing a distinct focus change after a quiet interval.
            if self.quiet
                && peer != 0
                && switched > old.at
                && switched <= s.at
                && (cpu >= 600000 || io >= 131072)
            {
                if peer == self.peer
                    && (15000..=1800000).contains(&switched.saturating_sub(self.hit))
                {
                    linked = true
                }
                self.peer = peer;
                self.hit = switched;
            }
            self.quiet = cpu < 100000 && io < 16384;
        } else {
            self.quiet = false
        }
        if linked {
            self.until = s.at + 1800000
        }
        linked
    }
}
pub struct Graph {
    tracks: [Track; 6 + background::SLOTS],
    meters: [Meter; 6],
    pub due: u64,
    window: H,
    front: u32,
    peer: u32,
    switched: u64,
    pub checks: u32,
    pub pairs: u32,
    pub linked: u32,
}
impl Graph {
    pub fn reset(&mut self) {
        unsafe { core::ptr::write_bytes(self, 0, 1) }
    }
    pub fn focus(&mut self, w: H, id: u32, key: &[u8; 64], now: u64) {
        if self.window == w && self.front == id {
            return;
        }
        self.window = w;
        self.front = id;
        self.peer = checksum(key);
        self.switched = now;
    }
    pub fn interrupt(&mut self) {
        self.switched = 0;
        for t in &mut self.tracks {
            t.last = Default::default();
            t.quiet = false
        }
    }
    pub fn describe(&self, t: &mut Text, now: u64) {
        let n = self.tracks.iter().filter(|a| a.until > now).count();
        let _ = write!(
            t,
            "Indirect use | {} protected | {} activity samples",
            n, self.pairs
        );
    }
}
impl focus::Observer {
    pub unsafe fn dependencies(&mut self, now: u64, total: u32) {
        let g = &mut self.graph;
        let h = &mut self.history;
        if now >= g.due {
            g.due = now + 300000;
            h.bind(self.session);
        }
        let w = focus::GetForegroundWindow();
        let mut fg = 0;
        focus::GetWindowThreadProcessId(w, &mut fg);
        if fg == 0 || w != g.window || fg != g.front {
            g.interrupt();
            return;
        }
        g.checks = g.checks.saturating_add(1);
        let (child, parent) = self.signals.family;
        for i in 0..g.tracks.len() {
            let startup = i < 6;
            let p = if startup {
                h.clients[i]
            } else {
                self.target.provider(i - 6, now)
            };
            let t = &mut g.tracks[i];
            if t.process != p {
                *t = Track {
                    process: p,
                    ..Default::default()
                };
                if startup {
                    g.meters[i] = Meter::default();
                    h.cost[i] = Cost::default()
                }
            }
            if p.id == 0 {
                continue;
            }
            let Some(s) = p.read(now) else {
                t.last = Reading::default();
                t.quiet = false;
                if startup {
                    g.meters[i] = Meter::default();
                    h.cost[i] = Cost::default()
                }
                continue;
            };
            g.pairs = g.pairs.saturating_add(1);
            let direct = child == fg && parent == p.id && fg != p.id && older(p, child);
            if p.id == fg {
                t.quiet = false;
                t.last = s;
                if startup {
                    h.used_now(i, false)
                }
            } else if t.update(s, g.peer, g.switched, direct) {
                g.linked = g.linked.saturating_add(1);
                if startup {
                    h.used_now(i, true)
                } else {
                    self.target.protect_provider(i - 6, p, t.until)
                }
            }
            if startup {
                if let Some(cost) = g.meters[i].push(s, total) {
                    h.rate(i, cost, now)
                }
            }
        }
    }
}
#[cfg(history_probe)]
pub fn tests() -> bool {
    let mut t = Track::default();
    for n in 1..=6 {
        let burst = n == 3 || n == 6;
        let s = Reading {
            at: n * 5000,
            bytes: (n / 3) * 131072,
            ..Default::default()
        };
        if t.update(s, 7, if burst { s.at - 1000 } else { 0 }, false) != (n == 6) {
            return false;
        }
    }
    let mut continuous = Track::default();
    for n in 1..=10 {
        let s = Reading {
            at: n * 5000,
            cpu: n * 900000,
            ..Default::default()
        };
        if continuous.update(s, 8, s.at - 1000, false) {
            return false;
        }
    }
    if !continuous.update(
        Reading {
            at: 56000,
            ..Default::default()
        },
        7,
        0,
        true,
    ) {
        return false;
    }
    for (ram, cpu, spike, want) in [
        (4, 0, false, false),
        (180, 0, true, false),
        (128, 0, false, true),
        (4, 15000000, false, true),
        (4, 14999999, false, false),
    ] {
        let mut m = Meter::default();
        let mut last = Cost::default();
        for n in 0..=3 {
            let s = Reading {
                at: 1 + n * 30000,
                cpu: n * cpu,
                mib: if spike && n != 2 { 1 } else { ram },
                bytes: 0,
            };
            if let Some(c) = m.push(s, 8192) {
                last = c
            }
        }
        if (last.score >= 100) != want {
            return false;
        }
        if m.push(
            Reading {
                at: 200000,
                ..Default::default()
            },
            8192,
        )
        .unwrap()
        .score
            != 0
        {
            return false;
        }
    }
    true
}

#[cfg(bg_probe)]
#[derive(Default)]
pub struct Probe {
    meter: Meter,
    confirmed: bool,
}
#[cfg(bg_probe)]
impl Probe {
    pub unsafe fn step(&mut self, id: u32, born: u64, now: u64, n: u32) -> bool {
        let mut family = (0, 0);
        let mut session = 0;
        if ProcessIdToSessionId(id, &mut session) == 0 {
            return false;
        }
        signals::scan(session, id, &mut family);
        if family.0 != id || family.1 == 0 {
            return false;
        }
        let h = OpenProcess(0x1000, 0, family.1);
        if h == 0 {
            return false;
        }
        let parent = times(h);
        CloseHandle(h);
        let Some((stamp, _)) = parent else {
            return false;
        };
        if !older(
            Process {
                id: family.1,
                born: stamp,
            },
            id,
        ) {
            return false;
        }
        let p = Process { id, born };
        let Some(s) = p.read(now) else { return false };
        if let Some(c) = self.meter.push(s, 8192) {
            if c.score >= 100 {
                return false;
            }
            if c.at != 0 {
                self.confirmed = true
            }
        }
        n != 6 || self.confirmed
    }
}
