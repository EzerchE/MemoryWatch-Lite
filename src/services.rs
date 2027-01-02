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
pub(crate) struct List {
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
    // 0: process only, 1: one dedicated running service, 2: host only.
    pub(crate) unsafe fn identity(&self, pid: u32, name: &mut [u16; 32]) -> u8 {
        let Some(row) = self.rows().iter().find(|r| r.pid == pid && pid != 0) else {return 0};
        if !self.dedicated(pid) || row.name.is_null() { return 2; }
        name.fill(0);
        for (i, c) in name.iter_mut().enumerate() {
            *c = *row.name.add(i);
            if *c == 0 { break; }
        }
        1
    }
    pub(crate) fn dedicated(&self, id: u32) -> bool {
        let mut matches = self.rows().iter().filter(|row| row.pid == id);
        id != 0
            && matches
                .next()
                .is_some_and(|r| r.state == 4 && r.kind & 0x30 == 0x10)
            && matches.next().is_none()
    }
    pub(crate) unsafe fn get() -> Option<Self> {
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
#[cfg(history_probe)]
pub unsafe fn test_hosts() -> bool {
    // Stack fixture owns neither an SCM handle nor virtual pages.
    let mut rows: [Row; 2] = zeroed();
    rows[0].pid = 22;
    rows[0].state = 4;
    rows[0].kind = 0x10;
    let fixture = core::mem::ManuallyDrop::new(List {
        sc: 0,
        buf: rows.as_mut_ptr().cast(),
        n: 2,
    });
    if !fixture.dedicated(22) || fixture.dedicated(0) || fixture.dedicated(33) {
        return false;
    }
    let service = [65u16, 66, 0];
    rows[0].name = service.as_ptr();
    let mut name = [0; 32];
    if fixture.identity(22, &mut name) != 1 || name[..3] != service
        || fixture.identity(33, &mut name) != 0 {return false;}
    rows[1].pid = 22;
    if fixture.identity(22, &mut name) != 2 {return false;}
    if fixture.dedicated(22) {
        return false;
    }
    rows[1].pid = 33;
    rows[0].kind = 0x20;
    if fixture.dedicated(22) {
        return false;
    }
    rows[0].kind = 0x10;
    rows[0].state = 3;
    !fixture.dedicated(22)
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
    // Only the on-demand process touches the middle snapshot.
    middle: [Sample; 256],
    split: u64,
    normal: Option<u32>,
    report: Report,
}
#[derive(Default)]
struct Report {
    ready: bool,
    failed: bool,
    dt: u64,
    pid: u32,
    floor: u64,
    delta: u64,
    mem: u64,
    group: usize,
    io: Option<u64>,
    name: [u8; 32],
    tail: [u8; 16],
    req: Option<u32>,
    dep: Option<u32>,
}
// CPU time is in 100 ns units, wall time in ms. A single burst is insufficient.
fn sustained(cpu: [u64; 3], at: [u64; 3]) -> Option<u64> {
    let rate = |i: usize| {
        cpu[i + 1]
            .checked_sub(cpu[i])?
            .checked_div(at[i + 1].checked_sub(at[i])?.checked_mul(100)?)
    };
    Some(rate(0)?.min(rate(1)?))
}
impl Monitor {
    pub unsafe fn report_once(&mut self, normal: Option<u32>) -> u32 {
        if cfg!(qa)
            && (sustained([0, 80000000, 80000000], [0, 10000, 20000]) != Some(0)
                || sustained([0, 50000000, 90000000], [0, 10000, 20000]) != Some(40)
                || sustained([1, 0, 1], [0, 1, 2]).is_some())
        {
            return 52;
        }
        let pause = CreateEventW(0, 0, 0, core::ptr::null());
        if pause == 0 {
            return 50;
        }
        self.due = 1;
        self.tick(GetTickCount64());
        if self.start != 0 {
            self.normal = normal;
            WaitForSingleObject(pause, 10000);
            self.split = GetTickCount64();
            for (i, b) in self.base[..self.n].iter().enumerate() {
                if let Some((s, _)) = sample(b.pid) {
                    self.middle[i] = s;
                }
            }
            WaitForSingleObject(pause, 10000);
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
        self.hosts = 0;
        self.measured = 0;
        self.n = 0;
        self.report = Report::default();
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
        let mut b = [0; 836];
        let mut t = Text {
            buf: &mut b,
            len: 0,
        };
        let r = &self.report;
        if r.failed {
            let _ = local_write!(
                t,
                "Service information unavailable. No changes made.",
                "Hizmet bilgisi alınamadı. Değişiklik yapılmadı."
            );
        } else if !r.ready {
            let _ = local_write!(
                t,
                "Collecting two read-only service snapshots. Open again in about 40 seconds.",
                "İki salt okunur hizmet ölçümü alınıyor. Yaklaşık 40 saniye sonra yeniden açın."
            );
        } else {
            let (running, hosts, shared, measured, commit, dt) = (
                self.running,
                self.hosts,
                self.shared,
                self.measured,
                self.commit,
                r.dt,
            );
            let (floor, delta, mem, group, io) = (r.floor, r.delta, r.mem, r.group, r.io);
            let deep = self.split != 0;
            let _=local_write!(t,"{} visible running services in {} processes ({} shared). Measured {} over {} s.\n{} MiB private commit, {} ms CPU.\n","{} etkin hizmet, {} işlem ({} paylaşımlı). {} işlem ölçüldü, süre {} sn.\n{} MiB ayrılmış özel bellek, {} ms işlemci.\n",running,hosts,shared,measured,dt/1000,commit,self.cpu_ms);
            if deep {
                if let Some(n) = self.normal {
                    let _ = local_write!(
                        t,
                        "Earlier standard sample measured {} hosts. Counts can change.\n",
                        "Önceki standart ölçüm {} işlem içeriyordu. Sayılar değişebilir.\n",
                        n
                    );
                }
            }
            if r.pid != 0 {
                if deep {
                    let _ = local_write!(
                    t,
                    "Highest sustained CPU (lower of two intervals) {}% of one core.\n{}","En yüksek sürekli işlemci yükü (iki aralığın düşüğü) tek çekirdeğin %{} kadarı.\n{}",
                    floor,
                    if floor >= 20 {
                        loc!("Review this host if slowdowns recur. No changes made.","Yavaşlama tekrarlanırsa bu işlemi inceleyin. Değişiklik yapılmadı.")
                    } else {
                        loc!("No sustained CPU use above threshold (20%) detected among measured hosts.","Ölçülen işlemlerde %20 üzerinde sürekli işlemci yükü saptanmadı.")
                    }
                );
                }

                let _ = local_write!(
                    t,
                    "\nSelected host PID {} | {} ms, {} MiB",
                    "\nSeçilen işlem kimliği {} | {} ms, {} MiB",
                    r.pid,
                    delta / 10000,
                    mem
                );
                if let Some(bytes) = io {
                    let _ = local_write!(
                        t,
                        ", {} KiB read/write",
                        ", {} KiB okuma/yazma",
                        bytes / 1024
                    );
                }
                if group > 1 {
                    let _ = local_write!(
                        t,
                        "\nShared by {} services. Host totals only.",
                        "\n{} hizmetin ortak işlemi. Yalnızca toplam değerler.",
                        group
                    );
                }
                let _ = local_write!(t, "\nService ", "\nHizmet ");
                for c in r.name.iter().chain(&r.tail).take_while(|&&c| c != 0) {
                    let _ = write!(t, "{}", *c as char);
                }
                let (req, dep) = (r.req, r.dep);
                let _ = local_write!(t, "\nPrerequisites ", "\nGereksinimler ");
                if let Some(v) = req {
                    let _ = write!(t, "{}", v);
                } else {
                    let _ = local_write!(t, "unknown", "bilinmiyor");
                }
                let _ = local_write!(t, " | Active dependents ", " | Etkin bağımlılar ");
                if let Some(v) = dep {
                    let _ = write!(t, "{}", v);
                } else {
                    let _ = local_write!(t, "unknown", "bilinmiyor");
                }
            }
            if self.running != 0 {
                let _ = local_write!(
                    t,
                    "\n\nDependency checks {}/{} | {} with links{}",
                    "\n\nBağımlılık denetimleri {}/{} | {} bağlantılı{}",
                    self.linked,
                    self.running,
                    self.protected,
                    if self.pending > 0 {
                        loc!(" (sampling)", " (ölçülüyor)")
                    } else {
                        ""
                    }
                );
            }
        }
        unsafe {
            setup::message(
                w,
                core::str::from_utf8(&t.buf[..t.len])
                    .unwrap_or(loc!("Unavailable", "Kullanılamıyor")),
                false,
            );
        }
    }
    pub fn report_valid(&self)->bool {self.report.ready && !self.report.failed}
    pub unsafe fn tick(&mut self, now: u64) {
        if self.due == 0 {
            self.due = now + 20_000;
            return;
        }
        self.due = now + 900_000;
        let Some(list) = List::get() else {
            self.start = 0;
            self.running = 0;
            self.report = Report {
                failed: true,
                ..Default::default()
            };
            return;
        };
        let rows = list.rows();
        let first = self.start == 0 || now.saturating_sub(self.start) > 30_000;
        if first {
            self.start = now;
            self.n = 0;
            self.due = now + 15_000;
        }
        let deep = self.split != 0;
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
            let Some(k) = self.base[..self.n]
                .iter()
                .position(|v| v.pid == r.pid && v.born == s.born)
            else {
                continue;
            };
            let old = self.base[k];
            let Some(delta) = s.cpu.checked_sub(old.cpu) else {
                continue;
            };
            let mut floor = 0;
            if deep {
                let mid = self.middle[k];
                if mid.pid != s.pid || mid.born != s.born {
                    continue;
                }
                let Some(rate) =
                    sustained([old.cpu, mid.cpu, s.cpu], [self.start, self.split, now])
                else {
                    continue;
                };
                floor = rate;
            }
            measured += 1;
            commit += mem;
            cpu += delta;
            let io = if s.io == u64::MAX {
                None
            } else {
                s.io.checked_sub(old.io)
            };
            let score = (floor, delta, mem);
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
        let mut report = Report {
            ready: true,
            dt,
            ..Default::default()
        };
        if let Some(((floor, delta, mem), i, group, io)) = high {
            let r = &rows[i];
            report.pid = r.pid;
            report.floor = floor;
            report.delta = delta;
            report.mem = mem;
            report.group = group;
            report.io = io;
            for (j, dst) in report
                .name
                .iter_mut()
                .chain(report.tail.iter_mut())
                .enumerate()
            {
                let c = *r.name.add(j);
                if c == 0 {
                    break;
                }
                *dst = if (32..127).contains(&c) {
                    c as u8
                } else {
                    b'?'
                };
            }
            (report.req, report.dep) = List::links(list.sc, r.name, list.buf.add(CAP));
        }
        self.report = report;
    }
}
