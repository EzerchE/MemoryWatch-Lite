//! Read-only SCM snapshots. A shared process is a single accounting unit.
use super::*;
#[repr(C)]
struct Row {
    name: *const u16,
    display: *const u16,
    kind: u32,
    state: u32,
    controls: u32,
    exit: u32,
    specific: u32,
    point: u32,
    wait: u32,
    pid: u32,
    flags: u32,
}
#[repr(C)]
struct Config {
    kind: u32,
    start: u32,
    error: u32,
    path: H,
    group: H,
    tag: u32,
    requires: *const u16,
    account: H,
    display: H,
}
#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn OpenSCManagerW(machine: H, db: H, rights: u32) -> H;
    fn CloseServiceHandle(h: H) -> i32;
    fn EnumServicesStatusExW(
        h: H,
        level: u32,
        kind: u32,
        state: u32,
        buf: *mut u8,
        len: u32,
        need: *mut u32,
        count: *mut u32,
        resume: usize,
        group: usize,
    ) -> i32;
    fn OpenServiceW(h: H, name: *const u16, rights: u32) -> H;
    fn QueryServiceConfigW(h: H, buf: *mut u8, len: u32, need: *mut u32) -> i32;
    fn EnumDependentServicesW(
        h: H,
        state: u32,
        buf: *mut u8,
        len: u32,
        need: *mut u32,
        n: *mut u32,
    ) -> i32;
}
const CAP: usize = 256 * 1024;
const SCRATCH: usize = 8192;
struct List {
    sc: H,
    buf: *mut u8,
    n: usize,
}
impl Drop for List {
    fn drop(&mut self) {
        unsafe {
            if !self.buf.is_null() {
                VirtualFree(self.buf as usize, 0, 0x8000);
            }
            CloseServiceHandle(self.sc);
        }
    }
}
impl List {
    unsafe fn get() -> Option<Self> {
        let sc = OpenSCManagerW(0, 0, 5); // CONNECT | ENUMERATE_SERVICE
        if sc == 0 {
            return None;
        }
        let mut s = Self {
            sc,
            buf: pool_alloc(0, CAP + SCRATCH, 0x3000, 4),
            n: 0,
        };
        let (mut need, mut n) = (0, 0);
        if s.buf.is_null()
            || EnumServicesStatusExW(sc, 0, 0x30, 1, s.buf, CAP as u32, &mut need, &mut n, 0, 0)
                == 0
            || n as usize > CAP / size_of::<Row>()
        {
            return None;
        }
        s.n = n as usize;
        Some(s)
    }
    fn rows(&self) -> &[Row] {
        unsafe { core::slice::from_raw_parts(self.buf.cast(), self.n) }
    }
    unsafe fn links(sc: H, name: *const u16, p: *mut u8) -> (Option<u32>, Option<u32>) {
        let mut need = 0;
        let mut requires = None;
        let mut dependents = None;
        let h = OpenServiceW(sc, name, 1); // QUERY_CONFIG
        if h != 0 {
            if QueryServiceConfigW(h, p, SCRATCH as u32, &mut need) != 0 {
                let start = (*p.cast::<Config>()).requires;
                if start.is_null() {
                    requires = Some(0);
                } else if (start as usize) >= p as usize && (start as usize) < p as usize + SCRATCH
                {
                    let mut cur = start;
                    let mut n = 0;
                    let mut first = true;
                    while (cur as usize) + 2 <= p as usize + SCRATCH {
                        if *cur == 0 && first {
                            requires = Some(n);
                            break;
                        }
                        if first {
                            n += 1;
                        }
                        first = *cur == 0;
                        cur = cur.add(1);
                    }
                }
            }
            CloseServiceHandle(h);
        }
        let h = OpenServiceW(sc, name, 8); // ENUMERATE_DEPENDENTS
        if h != 0 {
            let mut n = 0;
            if EnumDependentServicesW(h, 1, p, SCRATCH as u32, &mut need, &mut n) != 0 {
                dependents = Some(n);
            }
            CloseServiceHandle(h);
        }
        (requires, dependents)
    }
}
pub unsafe fn non_service(pid: u32) -> bool {
    pid != 0 && List::get().is_some_and(|s| !s.rows().iter().any(|r| r.pid == pid))
}
#[derive(Clone, Copy)]
struct Sample {
    pid: u32,
    born: u64,
    cpu: u64,
    io: u64,
}
unsafe fn sample(pid: u32) -> Option<(Sample, u64)> {
    let h = OpenProcess(0x1000, 0, pid);
    if h == 0 {
        return None;
    }
    let time = times(h);
    let mut m: Mem = zeroed();
    m.cb = size_of::<Mem>() as u32;
    let mut io = [0u64; 6];
    let ok = K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0;
    let bytes = if GetProcessIoCounters(h, io.as_mut_ptr()) != 0 {
        io[3].saturating_add(io[4])
    } else {
        u64::MAX
    };
    CloseHandle(h);
    if !ok {
        return None;
    }
    let (born, cpu) = time?;
    Some((
        Sample {
            pid,
            born,
            cpu,
            io: bytes,
        },
        m.commit as u64 / M,
    ))
}
pub struct Monitor {
    pub due: u64,
    start: u64,
    base: [Sample; 256],
    n: usize,
    pub running: u32,
    pub hosts: u32,
    pub measured: u32,
    pub shared: u32,
    pub linked: u32,
    pub protected: u32,
    pending: usize,
    queue: [[u16; 80]; 256],
    scratch: [u64; SCRATCH / 8],
    pub commit: u64,
    pub cpu_ms: u64,
    result: [u8; 384],
    len: usize,
}
impl Monitor {
    pub unsafe fn report_once(&mut self) -> u32 {
        let pause = CreateEventW(0, 0, 0, core::ptr::null());
        if pause == 0 {
            return 50;
        }
        self.due = 1;
        self.tick(GetTickCount64());
        if self.start != 0 {
            WaitForSingleObject(pause, 15000);
            self.tick(GetTickCount64());
            while self.pending != 0 {
                self.batch();
                WaitForSingleObject(pause, 10);
            }
        }
        CloseHandle(pause);
        if !cfg!(qa) {
            self.show(0);
        }
        if self.measured == 0 {
            51
        } else {
            0
        }
    }
    pub fn reset(&mut self) {
        self.due = 0;
        self.start = 0;
        self.n = 0;
        self.len = 0;
        self.result.fill(0);
        self.queue.fill([0; 80]);
        self.scratch.fill(0);
        self.pending = 0;
        self.base.fill(Sample {
            pid: 0,
            born: 0,
            cpu: 0,
            io: 0,
        });
        self.linked = 0;
        self.protected = 0;
    }
    // Piggyback on the existing responsiveness wakeup. Never wait for a host CPU handle.
    pub unsafe fn batch(&mut self) {
        if self.pending == 0 {
            return;
        }
        let sc = OpenSCManagerW(0, 0, 1);
        if sc == 0 {
            self.pending = 0;
            self.queue.fill([0; 80]);
            return;
        }
        let start = GetTickCount64();
        for _ in 0..12 {
            if self.pending == 0 {
                break;
            }
            self.pending -= 1;
            let name = &mut self.queue[self.pending];
            let (req, dep) = List::links(sc, name.as_ptr(), self.scratch.as_mut_ptr().cast());
            name.fill(0);
            if let (Some(n), Some(d)) = (req, dep) {
                self.linked += 1;
                if n != 0 || d != 0 {
                    self.protected += 1;
                }
            }
            if GetTickCount64().saturating_sub(start) >= 10 {
                break;
            }
        }
        CloseServiceHandle(sc);
        self.scratch.fill(0);
    }
    pub fn show(&self, w: H) {
        let text = if self.len > 0 {
            core::str::from_utf8(&self.result[..self.len]).unwrap_or("Unavailable")
        } else {
            "Collecting two read-only service snapshots. Open again in about 40 seconds."
        };
        unsafe {
            let mut b = [0; 512];
            let mut t = Text {
                buf: &mut b,
                len: 0,
            };
            let _ = write!(t, "{}", text);
            if self.running != 0 && self.len > 0 {
                let _ = write!(
                    t,
                    "\n\nDependency checks {}/{} | {} with links{}",
                    self.linked,
                    self.running,
                    self.protected,
                    if self.pending > 0 { " (sampling)" } else { "" }
                );
            }
            setup::message(
                w,
                core::str::from_utf8(&t.buf[..t.len]).unwrap_or(text),
                false,
            );
        }
    }
    pub unsafe fn tick(&mut self, now: u64) {
        if self.due == 0 {
            self.due = now + 20_000;
            return;
        }
        self.due = now + 900_000;
        let Some(list) = List::get() else {
            self.start = 0;
            self.len = 0;
            self.running = 0;
            let mut t = Text {
                buf: &mut self.result,
                len: 0,
            };
            let _ = write!(t, "Service information unavailable. No changes made.");
            self.len = t.len;
            return;
        };
        let rows = list.rows();
        let first = self.start == 0 || now.saturating_sub(self.start) > 30_000;
        if first {
            self.start = now;
            self.n = 0;
            self.due = now + 15_000;
        }
        let mut high = None;
        let (mut hosts, mut measured, mut shared, mut commit, mut cpu) = (0, 0, 0, 0u64, 0u64);
        let mut running = 0;
        for (i, r) in rows.iter().enumerate() {
            if r.state != 4 || r.pid == 0 {
                continue;
            }
            running += 1;
            if rows[..i].iter().any(|v| v.pid == r.pid && v.state == 4) {
                continue;
            }
            hosts += 1;
            let group = rows
                .iter()
                .filter(|v| v.pid == r.pid && v.state == 4)
                .count();
            if group > 1 {
                shared += 1;
            }
            let Some((s, mem)) = sample(r.pid) else {
                continue;
            };
            if first {
                if self.n < self.base.len() {
                    self.base[self.n] = s;
                    self.n += 1;
                }
                continue;
            }
            let Some(old) = self.base[..self.n]
                .iter()
                .find(|v| v.pid == r.pid && v.born == s.born)
            else {
                continue;
            };
            let Some(delta) = s.cpu.checked_sub(old.cpu) else {
                continue;
            };
            measured += 1;
            commit += mem;
            cpu += delta;
            let io = if s.io == u64::MAX {
                None
            } else {
                s.io.checked_sub(old.io)
            };
            let score = (delta, mem);
            if high.is_none_or(|(best, _, _, _)| score > best) {
                high = Some((score, i, group, io));
            }
        }
        if first {
            return;
        }
        let dt = now - self.start;
        self.start = 0;
        self.running = running;
        self.hosts = hosts;
        self.measured = measured;
        self.shared = shared;
        self.commit = commit;
        self.cpu_ms = cpu / 10000;
        self.linked = 0;
        self.protected = 0;
        self.pending = 0;
        for row in rows
            .iter()
            .filter(|r| r.state == 4 && r.pid != 0)
            .take(self.queue.len())
        {
            let dest = &mut self.queue[self.pending];
            for (i, x) in dest.iter_mut().enumerate() {
                *x = *row.name.add(i);
                if *x == 0 {
                    self.pending += 1;
                    break;
                }
            }
        }
        let mut t = Text {
            buf: &mut self.result,
            len: 0,
        };
        let _=write!(t,"{} visible running services in {} processes ({} shared). Measured {} over {} s.\n{} MiB private commit, {} ms CPU.\n",running,hosts,shared,measured,dt/1000,commit,self.cpu_ms);
        if let Some(((delta, mem), i, group, io)) = high {
            let r = &rows[i];
            let _ = write!(
                t,
                "\nTop CPU host PID {} | {} ms, {} MiB",
                r.pid,
                delta / 10000,
                mem
            );
            if let Some(bytes) = io {
                let _ = write!(t, ", {} KiB read/write", bytes / 1024);
            }
            if group > 1 {
                let _ = write!(t, "\nShared by {} services. Host totals only.", group);
            }
            let _ = write!(t, "\nService ");
            for j in 0..48 {
                let c = *r.name.add(j);
                if c == 0 {
                    break;
                }
                let _ = write!(
                    t,
                    "{}",
                    if (32..127).contains(&c) {
                        c as u8 as char
                    } else {
                        '?'
                    }
                );
            }
            let (req, dep) = List::links(list.sc, r.name, list.buf.add(CAP));

            let _ = write!(t, "\nPrerequisites ");
            if let Some(v) = req {
                let _ = write!(t, "{}", v);
            } else {
                let _ = write!(t, "unknown");
            }
            let _ = write!(t, " | Active dependents ");
            if let Some(v) = dep {
                let _ = write!(t, "{}", v);
            } else {
                let _ = write!(t, "unknown");
            }
        }
        self.len = t.len;
    }
}
