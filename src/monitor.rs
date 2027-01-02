#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
// x86_64 Windows 11. No elevation, telemetry or global memory purges.
#[link(name = "vcruntime140", kind = "raw-dylib")]
extern "C" {
    fn __CxxFrameHandler3();
}
#[used]
static EH: unsafe extern "C" fn() = __CxxFrameHandler3;
#[no_mangle]
static _fltused: i32 = 0;
use core::{
    fmt::{self, Write},
    mem::{size_of, zeroed},
};
type H = isize;
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    base: i32,
    flags: u32,
    name: [u16; 260],
}
#[repr(C)]
struct Mem {
    cb: u32,
    faults: u32,
    peak: usize,
    ws: usize,
    paged_peak: usize,
    paged: usize,
    np_peak: usize,
    np: usize,
    pagefile: usize,
    peakfile: usize,
    commit: usize,
    private_ws: usize,
    shared_commit: u64,
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn ExitProcess(c: u32) -> !;
    fn GetLastError() -> u32;
    fn GetCurrentProcessId() -> u32;
    fn GetTickCount64() -> u64;
    fn GetLocalTime(t: *mut u16);
    fn ReadFile(h: H, buf: *mut u8, len: u32, n: *mut u32, overlap: usize) -> i32;
    fn GetModuleFileNameW(m: H, p: *mut u16, n: u32) -> u32;
    fn CreateEventW(a: usize, manual: i32, initial: i32, n: *const u16) -> H;
    fn SetEvent(h: H) -> i32;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn CloseHandle(h: H) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> H;
    fn Process32FirstW(h: H, e: *mut Entry) -> i32;
    fn Process32NextW(h: H, e: *mut Entry) -> i32;
    fn ProcessIdToSessionId(pid: u32, s: *mut u32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> H;
    fn QueryFullProcessImageNameW(h: H, f: u32, p: *mut u16, len: *mut u32) -> i32;
    fn K32EmptyWorkingSet(h: H) -> i32;
    fn K32GetProcessMemoryInfo(h: H, p: *mut Mem, n: u32) -> i32;
    fn GetProcessIoCounters(h: H, p: *mut u64) -> i32;
    fn GetProcessTimes(h: H, c: *mut u64, e: *mut u64, k: *mut u64, u: *mut u64) -> i32;
    fn GetProcessInformation(h: H, t: u32, p: *mut u32, n: u32) -> i32;
    fn SetProcessInformation(h: H, t: u32, p: *const u32, n: u32) -> i32;
    fn GlobalMemoryStatusEx(p: *mut u64) -> i32;
    fn CreateFileW(
        p: *const u16,
        a: u32,
        s: u32,
        sec: usize,
        mode: u32,
        attrs: u32,
        template: H,
    ) -> H;
    fn GetFileSizeEx(h: H, n: *mut i64) -> i32;
    fn WriteFile(h: H, p: *const u8, len: u32, w: *mut u32, o: usize) -> i32;
}
#[link(name = "ntdll", kind = "raw-dylib")]
extern "system" {
    fn NtQueryInformationProcess(h: H, k: u32, buf: *mut u16, len: u32, out: *mut u32) -> i32;
}
#[link(name = "msvcrt", kind = "raw-dylib")]
extern "C" {
    fn memmove(a: *mut u8, b: *const u8, n: usize) -> *mut u8;
    fn memcpy(a: *mut u8, b: *const u8, n: usize) -> *mut u8;
    fn memset(a: *mut u8, b: i32, n: usize) -> *mut u8;
    fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32;
}
#[used]
static MOVE: unsafe extern "C" fn(*mut u8, *const u8, usize) -> *mut u8 = memmove;
#[used]
static COPY: unsafe extern "C" fn(*mut u8, *const u8, usize) -> *mut u8 = memcpy;
#[used]
static SET: unsafe extern "C" fn(*mut u8, i32, usize) -> *mut u8 = memset;
#[used]
static CMP: unsafe extern "C" fn(*const u8, *const u8, usize) -> i32 = memcmp;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { ExitProcess(90) }
}
#[cfg(any(tray, selftest))]
#[macro_use]
mod ui;
include!("groups.rs");
const MAX_APPS: usize = 16;
include!("analysis.rs");
include!("hosts.rs");
include!("learning.rs");
include!("pool.rs");
include!("state.rs");
#[cfg(any(tray, selftest))]
mod alerts;
#[cfg(tray)]
mod background;
#[cfg(tray)]
mod benefit;
#[cfg(tray)]
mod cost;
#[cfg(any(tray, selftest))]
mod energy;
#[cfg(any(tray, selftest))]
mod health;
#[cfg(any(tray, selftest))]
mod startup;
#[cfg(tray)]
mod focus;
#[cfg(tray)]
mod evidence;
#[cfg(tray)]
mod followup;
#[cfg(any(tray, selftest))]
mod habits;
#[cfg(tray)]
mod history;
#[cfg(tray)]
mod impact;
#[cfg(any(tray, selftest))]
mod performance;
#[cfg(tray)]
mod routes;
#[cfg(all(qa, tray))]
mod sampler;
#[cfg(tray)]
mod services;
#[cfg(tray)]
mod setup;
#[cfg(tray)]
mod signals;
#[cfg(tray)]
mod sensors;
#[cfg(tray)]
mod hwinfo;
#[cfg(tray)]
mod heat;
#[cfg(tray)]
mod stall;
#[cfg(tray)]
mod tray;
#[cfg(tray)]
mod update;
#[cfg(any(tray, selftest))]
mod workload;
#[cfg(any(tray, selftest))]
mod yielding;

#[cfg(any(tray, selftest))]
include!("live.rs");
#[cfg(probe)]
include!("probe.rs");
const M: u64 = 1048576;
#[derive(Copy, Clone, Default)]
struct Tot {
    count: u32,
    miss: u32,
    ws: u64,
    commit: u64,
    helpers: u32,
    lower: u32,
    lower_ws: u64,
    helper_ws: u64,
    risk: u32,
    growth: u64,
    observed: u32,
    trims: u32,
    drop: u64,
    checks: u32,
    retained: u64,
    returned: u64,
    denied: u32,
    long_checks: u32,
    minimum: u64,
    at_five: u64,
    skipped: u32,
    trials: u32,
    score: u64,
    profile: usize,
}
#[derive(Copy, Clone, Default)]
struct Slot {
    pid: u32,
    born: u64,
    cpu: u64,
    io: u64,
    last: u64,
    idle: u64,
    owned: bool,
    role: bool,
    valid: bool,
    trend: Trend,
    outcome: Outcome,
    history: History,
}
struct Watch {
    #[cfg(tray)]
    observer: focus::Observer,
    totals: [Tot; MAX_APPS],
    table: Pool,
    groups: [[u8; 64]; MAX_APPS],
    group_count: usize,
    history: [[u64; 10]; MAX_APPS],
    round: usize,
    pressure: bool,
    can_trim: bool,
    hosts: Hosts,
    learner: Learner,
    state_status: u8,
    restored: usize,
    session: u32,
    command: [u16; 8192],
    output: [u8; 8192],
}
struct Text<'a> {
    buf: &'a mut [u8],
    len: usize,
}
impl Write for Text<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let n = self.len + s.len();
        if n > self.buf.len() {
            return Err(fmt::Error);
        }
        self.buf[self.len..n].copy_from_slice(s.as_bytes());
        self.len = n;
        Ok(())
    }
}
fn eq(s: &[u16], v: &str) -> bool {
    s.len() == v.len()
        && s.iter()
            .zip(v.bytes())
            .all(|(&c, b)| c < 128 && (c as u8).eq_ignore_ascii_case(&b))
}
fn starts(s: &[u16], v: &str) -> bool {
    s.len() >= v.len() && eq(&s[..v.len()], v)
}
fn ends(s: &[u16], v: &str) -> bool {
    s.len() >= v.len() && eq(&s[s.len() - v.len()..], v)
}
fn app(watch: &Watch, s: &[u16]) -> Option<usize> {
    let n = s.iter().position(|&x| x == 0).unwrap_or(s.len());
    if n < 5 || !ends(&s[..n], ".exe") {
        return None;
    }
    (0..watch.group_count).find(|&i| eq(&s[..n - 4], watch.label(i)))
}
// Custom groups remain read-only. Only machine-wide, standard browser
// installations are eligible in the separate opt-in build.
fn allowed(i: usize, p: &[u16]) -> bool {
    let known = match APPS.get(i).copied().unwrap_or("") {
        "chrome" => ends(p, r"\Google\Chrome\Application\chrome.exe"),
        "msedge" => ends(p, r"\Microsoft\Edge\Application\msedge.exe"),
        "msedgewebview2" => {
            ends(p, r"\msedgewebview2.exe")
                && (starts(
                    p,
                    r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\",
                ) || starts(p, r"C:\Program Files\Microsoft\EdgeWebView\Application\"))
        }
        _ => false,
    };
    known && (starts(p, r"C:\Program Files\") || starts(p, r"C:\Program Files (x86)\"))
}
fn arg(cmd: &[u16], name: &str) -> bool {
    cmd.split(|&x| x == 32 || x == 9).any(|s| eq(s, name))
}
// Query only the known app. Never log arguments. Unknown roles stay read-only.
unsafe fn helper(h: H, i: usize, buf: &mut [u16]) -> bool {
    if !cfg!(adaptive) || i >= APPS.len() || APPS[i] == "firefox" {
        return false;
    }
    let mut len = buf.len() as u32;
    if QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) == 0
        || !allowed(i, &buf[..len as usize])
    {
        return false;
    }
    let mut used = 0;
    let base = buf.as_mut_ptr() as usize;
    if NtQueryInformationProcess(h, 60, buf.as_mut_ptr(), (buf.len() * 2) as u32, &mut used) != 0
        || used < 16
    {
        return false;
    }
    let off = core::ptr::read_unaligned(buf.as_ptr().add(4) as *const usize).wrapping_sub(base);
    let n = buf[0] as usize;
    if off < 16
        || off > used as usize
        || off % 2 != 0
        || off + n > used as usize
        || off + n > buf.len() * 2
    {
        return false;
    }
    let cmd = &buf[off / 2..(off + n) / 2];
    let ok = arg(cmd, "--type=crashpad-handler")
        || (arg(cmd, "--type=utility")
            && arg(cmd, "--utility-sub-type=storage.mojom.StorageService"));
    buf.fill(0);
    ok
}
fn pressure(prev: bool, free: u64) -> bool {
    free < 1024 || (prev && free < 1536)
}
fn classify(low: bool, ws: u64, growth: i64, total: u64, count: u32, miss: u32) -> &'static str {
    if miss > 0 {
        "partial"
    } else if count == 0 {
        "absent"
    } else if low && ws >= total / 10 {
        "large_under_pressure"
    } else if low && growth >= 128 {
        "growing_under_pressure"
    } else if growth >= 128 {
        "growing"
    } else {
        "normal"
    }
}
unsafe fn times(h: H) -> Option<(u64, u64)> {
    let (mut b, mut e, mut k, mut u) = (0, 0, 0, 0);
    if GetProcessTimes(h, &mut b, &mut e, &mut k, &mut u) == 0 || e != 0 {
        None
    } else {
        Some((b, k + u))
    }
}
unsafe fn change(s: &mut Slot, lower: bool) {
    if !s.owned && !lower {
        return;
    }
    let h = OpenProcess(0x1200, 0, s.pid);
    if h == 0 {
        return;
    }
    let mut prior = 0;
    if times(h).map(|x| x.0) == Some(s.born) && GetProcessInformation(h, 0, &mut prior, 4) != 0 {
        if prior != 4 {
            s.owned = false
        }
        if (lower && prior == 5) || (!lower && s.owned && prior == 4) {
            let v = if lower { 4 } else { 5 };
            if SetProcessInformation(h, 0, &v, 4) != 0 {
                s.owned = lower
            }
        }
    }
    CloseHandle(h);
}

fn label(group: &[u8; 64]) -> &str {
    let n = group.iter().position(|&b| b == 0).unwrap_or(64);
    core::str::from_utf8(&group[..n]).unwrap_or("")
}
impl Watch {
    fn label(&self, i: usize) -> &str {
        label(&self.groups[i])
    }
    fn add(&mut self, name: &str) -> bool {
        let n = name.trim();
        if n.is_empty() || n.starts_with('#') {
            return true;
        }
        if n.len() > 63
            || !n.as_bytes()[0].is_ascii_alphanumeric()
            || !n
                .bytes()
                .all(|x| x.is_ascii_alphanumeric() || b".-_ ".contains(&x))
        {
            return false;
        }
        if (0..self.group_count).any(|i| self.label(i).eq_ignore_ascii_case(n)) {
            return true;
        }
        if self.group_count == MAX_APPS {
            return false;
        }
        let a = &mut self.groups[self.group_count][..n.len()];
        a.copy_from_slice(n.as_bytes());
        a.make_ascii_lowercase();
        self.group_count += 1;
        true
    }
    #[inline(never)]
    unsafe fn load(&mut self) -> bool {
        for n in APPS {
            if !self.add(n) {
                return false;
            }
        }
        let mut path = [0u16; 512];
        let n = GetModuleFileNameW(0, path.as_mut_ptr(), 512) as usize;
        if n == 0 || n > 480 {
            return false;
        }
        let Some(ix) = path[..n].iter().rposition(|&x| x == 92) else {
            return false;
        };
        for (k, b) in "extra-apps.txt\0".encode_utf16().enumerate() {
            path[ix + 1 + k] = b
        }
        let h = CreateFileW(path.as_ptr(), 0x80000000, 1, 0, 3, 128, 0);
        if h == -1 {
            return GetLastError() == 2;
        }
        let mut bytes = [0u8; 2049];
        let mut got = 0;
        let ok = ReadFile(h, bytes.as_mut_ptr(), 2049, &mut got, 0);
        CloseHandle(h);
        if ok == 0 || got > 2048 {
            return false;
        }
        let Ok(text) = core::str::from_utf8(&bytes[..got as usize]) else {
            return false;
        };
        text.trim_start_matches('\u{feff}')
            .lines()
            .all(|line| self.add(line))
    }

    #[inline(never)]
    unsafe fn sample(&mut self, pid: u32, parent: u32, i: usize, t: &mut Tot, now: u64) {
        let mut session = 0;
        if ProcessIdToSessionId(pid, &mut session) == 0 || session != self.session {
            return;
        }
        t.count += 1;
        let web = i == 3;
        let node = WebNode {
            pid,
            parent,
            miss: 1,
            ..Default::default()
        };
        let h = OpenProcess(0x1000, 0, pid);
        if h == 0 {
            if web {
                self.hosts.push(node);
            }
            t.miss += 1;
            return;
        }
        let mut m: Mem = zeroed();
        m.cb = size_of::<Mem>() as u32;
        if K32GetProcessMemoryInfo(h, &mut m, m.cb) == 0 {
            if web {
                self.hosts.push(node);
            }
            t.miss += 1;
            CloseHandle(h);
            return;
        }
        t.ws += m.private_ws as u64;
        t.commit += m.commit as u64;
        {
            let identity = times(h);
            if web {
                self.hosts.push(WebNode {
                    born: identity.map_or(0, |x| x.0),
                    ws: m.private_ws as u64,
                    commit: m.commit as u64,
                    miss: 0,
                    ..node
                });
            }
            if let Some((born, cpu)) = identity {
                if let Some(index) = self.table.find(pid) {
                    let s = &mut self.table[index];
                    if s.pid != pid || s.born != born {
                        *s = Slot {
                            pid,
                            born,
                            role: !cfg!(selftest) && helper(h, i, &mut self.command),
                            ..Default::default()
                        };
                    }
                    t.observed += 1;
                    let growth =
                        s.trend
                            .observe(now, m.commit as u64, now.saturating_sub(s.last) > 65000);
                    if growth > 0 {
                        t.risk += 1;
                        t.growth = t.growth.max(growth);
                    }
                    if s.role {
                        let gap = now.saturating_sub(s.last) > 65000;
                        let ws = m.private_ws as u64;
                        s.outcome.follow(now, ws, t);
                        if cfg!(reclaim) {
                            s.history.observe(ws, gap);
                            s.history.candidate = false;
                            let id = s.history.profile;
                            if id != 0 {
                                s.history.check(
                                    now,
                                    gap,
                                    ws,
                                    &mut s.outcome,
                                    &mut self.learner.models[id],
                                    t,
                                );
                            }
                        }
                        t.helpers += 1;
                        t.helper_ws += m.private_ws as u64;
                        let mut io = [0; 6];
                        let ok = GetProcessIoCounters(h, io.as_mut_ptr()) != 0;
                        let ops = io[0] + io[1] + io[2];
                        if !ok
                            || !s.valid
                            || s.cpu != cpu
                            || ops != s.io
                            || now.saturating_sub(s.last) > 65000
                        {
                            s.idle = now
                        }
                        s.valid = ok;
                        s.cpu = cpu;
                        s.io = ops;
                        change(
                            s,
                            self.pressure && ok && now.saturating_sub(s.idle) >= 60000,
                        );
                        if cfg!(reclaim)
                            && self.can_trim
                            && s.owned
                            && ok
                            && s.outcome.eligible(
                                now,
                                now.saturating_sub(s.idle),
                                self.pressure,
                                m.private_ws as u64,
                            )
                        {
                            s.history.candidate = true;
                            s.history.group = i;
                        }
                        if s.owned {
                            t.lower += 1;
                            t.lower_ws += m.private_ws as u64
                        }
                    }
                    s.last = now;
                }
            }
        }
        CloseHandle(h);
    }

    #[inline(never)]
    unsafe fn tick(&mut self) -> bool {
        let mut ram = [0u64; 8];
        ram[0] = 64;
        if GlobalMemoryStatusEx(ram.as_mut_ptr()) == 0 {
            return false;
        }
        let now = GetTickCount64();
        let free = ram[2] / M;
        self.pressure = pressure(self.pressure, free);
        self.can_trim = free < 1024;
        self.hosts.reset();
        self.totals.fill(Tot::default());
        let h = CreateToolhelp32Snapshot(2, 0);
        if h == -1 {
            return false;
        }
        let mut e: Entry = zeroed();
        e.size = size_of::<Entry>() as u32;
        let mut ok = Process32FirstW(h, &mut e);
        if ok == 0 {
            CloseHandle(h);
            return false;
        }
        while ok != 0 {
            if let Some(i) = app(self, &e.name) {
                let mut values = self.totals[i];
                self.sample(e.pid, e.parent, i, &mut values, now);
                self.totals[i] = values;
            }
            ok = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
        if cfg!(reclaim) && self.can_trim {
            self.select_helper(now);
        }
        for s in self.table.iter_mut() {
            if s.pid != 0 && s.last != now {
                change(s, false);
                if !s.owned || times_dead(s) {
                    *s = Slot::default()
                }
            }
        }
        self.table.compact();
        if cfg!(reclaim)
            && self.state_status != 2
            && (self.state_status == 3 || self.totals.iter().any(|t| t.long_checks != 0))
        {
            self.state_status = if self.learner.persist(&mut self.output) {
                1
            } else {
                3
            };
        }
        self.log(free, ram[1])
    }

    #[inline(never)]
    unsafe fn log(&mut self, free: u64, total: u64) -> bool {
        let mut tm = [0; 8];
        GetLocalTime(tm.as_mut_ptr());
        let mut log = Text {
            buf: &mut self.output,
            len: 0,
        };
        for (i, t) in self.totals.iter().take(self.group_count).enumerate() {
            let j = self.round % 10;
            let old = self.history[i][j];
            let ready = self.round >= 10 && old > 0 && t.count != 0 && t.miss == 0;
            let delta = if ready {
                (t.ws as i64 - old as i64) / (M as i64)
            } else {
                0
            };
            self.history[i][j] = if t.miss == 0 { t.ws } else { 0 };
            let state = classify(self.pressure, t.ws, delta, total, t.count, t.miss);
            let candidate = match t.profile {
                0 => "",
                1 | 2 => label(&self.groups[i]),
                id => label(&self.learner.names[id - 3]),
            };
            let result = writeln!(
                log,
                "{}-{:02}-{:02}T{:02}:{:02}:{:02},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                tm[0],
                tm[1],
                tm[3],
                tm[4],
                tm[5],
                tm[6],
                free,
                self.pressure as u8,
                label(&self.groups[i]),
                t.count,
                t.miss,
                t.ws / 1024,
                t.commit / 1024,
                delta,
                t.helpers,
                t.helper_ws / 1024,
                t.lower,
                t.lower_ws / 1024,
                state,
                ready as u8,
                t.observed,
                t.risk,
                t.growth/M,
                t.trims,
                t.drop/1024,
                t.checks,
                t.retained/1024,
                t.returned/1024,
                t.denied,
                t.long_checks,
                t.at_five/1024,
                t.minimum/1024,
                t.skipped,
                t.trials,
                t.score/1024,
                candidate,self.state_status,self.restored
            );
            if result.is_err() {
                return false;
            }
        }
        self.round += 1;
        save(&log.buf[..log.len])
            && (cfg!(selftest) || self.hosts.report(self.session, tm, &mut self.output))
    }
}
unsafe fn times_dead(s: &Slot) -> bool {
    let h = OpenProcess(0x1000, 0, s.pid);
    if h == 0 {
        return GetLastError() == 87;
    }
    let dead = times(h).map(|x| x.0) != Some(s.born);
    CloseHandle(h);
    dead
}
unsafe fn write(h: H, b: &[u8]) -> bool {
    let mut n = 0;
    WriteFile(h, b.as_ptr(), b.len() as u32, &mut n, 0) != 0 && n == b.len() as u32
}
unsafe fn save(data: &[u8]) -> bool {
    save_stream(data, false)
}
#[inline(never)]
unsafe fn save_stream(data: &[u8], hosts: bool) -> bool {
    let mut path = [0u16; 512];
    let n = GetModuleFileNameW(0, path.as_mut_ptr(), 512) as usize;
    if n == 0 || n > 480 {
        return false;
    }
    let Some(ix) = path[..n].iter().rposition(|&x| x == 92) else {
        return false;
    };
    let filename = if hosts {
        "webview-hosts.csv\0"
    } else if cfg!(probe) {
        "probe.csv\0"
    } else if cfg!(selftest) {
        "selfcheck.csv\0"
    } else {
        "apps-v5.csv\0"
    };
    for (k, b) in filename.encode_utf16().enumerate() {
        path[ix + 1 + k] = b
    }
    let mut h = CreateFileW(path.as_ptr(), 4, 1, 0, 4, 128, 0);
    if h == -1 {
        return false;
    }
    let mut size = 0;
    if GetFileSizeEx(h, &mut size) == 0 {
        CloseHandle(h);
        return false;
    }
    if size > 1048576 {
        CloseHandle(h);
        h = CreateFileW(path.as_ptr(), 0x40000000, 1, 0, 2, 128, 0);
        if h == -1 {
            return false;
        }
        size = 0;
    }
    let good = (size > 0
        || write(
            h,
            if hosts {
                b"time,launcher,count,unreadable,privateWSKiB,commitKiB\n"
            } else if cfg!(poolbench) {
                b"seconds,poolKiB,privateWSKiB,commitKiB\n"
            } else if cfg!(probe) {
                b"treatment,beforeKiB,immediateKiB,after60KiB,after120KiB,after300KiB,rewarmedKiB,minKiB,permille,nextScoreKiB\n"
            } else {
                b"time,availableMiB,pressure,app,count,unreadable,privateWSKiB,commitKiB,delta5minMiB,helpers,helperWSKiB,lowered,loweredWSKiB,state,deltaValid,observed,suspects,maxFloorGrowthMiB,trims,dropKiB,followups,retainedKiB,reboundKiB,errors,checks5m,at5mKiB,minRetainedKiB,deferred,priorTrials,scoreKiB,candidateApp,stateStatus,restoredProfiles\n"
            },
        ))
        && write(h, data);
    CloseHandle(h);
    good
}
static mut DATA: core::mem::MaybeUninit<Watch> = core::mem::MaybeUninit::zeroed();
unsafe fn run() -> u32 {
    // Single-threaded entry. DATA contains only integer, bool and array fields.
    let watch = &mut *core::ptr::addr_of_mut!(DATA).cast::<Watch>();
    #[cfg(tray)]
    if let Some(code) = update::dispatch(&mut watch.observer.services) {
        return code;
    }
    #[cfg(all(qa, tray, launcher_probe))]
    if cfg!(launcher_probe) {
        return if update::launch(false) && update::launch(true) {
            0
        } else {
            67
        };
    }
    #[cfg(all(qa, tray, history_probe))]
    if cfg!(history_probe) {
        return history::probe(&mut watch.observer);
    }
    #[cfg(all(qa, tray, setup_probe))]
    if cfg!(setup_probe) {
        return if setup::check() { 0 } else { 51 };
    }
    #[cfg(all(qa, tray, stall_probe))]
    if cfg!(stall_probe) {
        return stall::probe();
    }
    #[cfg(all(qa, tray, bg_probe))]
    if cfg!(bg_probe) {
        return background::probe(&mut watch.observer.target, &mut watch.observer.model);
    }
    #[cfg(all(qa, tray, idle_probe))]
    if cfg!(idle_probe) {
        let h = CreateEventW(0, 1, 0, core::ptr::null());
        WaitForSingleObject(
            h,
            if background::automatic_probe() {
                260000
            } else if background::delayed_probe() {
                215000
            } else {
                43000
            },
        );
        return 0;
    }
    #[cfg(all(qa, tray, replay))]
    if cfg!(replay) {
        return yielding::replay(&mut watch.observer);
    }
    if !cfg!(tray) && !cfg!(stop) && !watch.load() {
        return 17;
    }
    if ProcessIdToSessionId(GetCurrentProcessId(), &mut watch.session) == 0 {
        return 1;
    }
    if cfg!(stateprobe) {
        return state_probe(watch);
    }
    if cfg!(selftest) {
        #[cfg(selftest)]
        if !alerts::tests()
            || !yielding::tests()
            || !energy::tests()
            || !health::tests()
            || !startup::tests()
            || !performance::tests()
            || !habits::tests()
            || !live_tests()
        {
            return 20;
        }
        if !state_tests(&mut watch.learner, &mut watch.output)
            || !pool_tests(&mut watch.table)
            || !ranking_tests(watch)
            || !learning_tests()
            || !host_tests()
            || !analysis_tests()
        {
            return 18;
        }
        if !pressure(false, 1023)
            || pressure(false, 1024)
            || !pressure(true, 1500)
            || pressure(true, 1536)
        {
            return 11;
        }
        if classify(true, 1024 * M, 0, 8192 * M, 1, 0) != "large_under_pressure"
            || classify(true, 200 * M, 150, 8192 * M, 1, 0) != "growing_under_pressure"
            || classify(false, 120 * M, 0, 8192 * M, 1, 1) != "partial"
        {
            return 12;
        }
        if watch.add("=invalid")
            || watch.add("../file")
            || !watch.add("Chrome")
            || app(watch, &[67, 104, 114, 111, 109, 101, 46, 101, 120, 101]) != Some(0)
        {
            return 16;
        }
        let mut tmp = Slot {
            pid: GetCurrentProcessId(),
            born: times(-1).unwrap().0,
            ..Default::default()
        };
        change(&mut tmp, true);
        if !tmp.owned {
            return 13;
        }
        change(&mut tmp, false);
        if tmp.owned {
            return 14;
        }
        return if watch.tick() { 0 } else { 15 };
    }
    let mut name = [0u16; 64];
    let event = if cfg!(qa) {
        r"Local\MemoryWatchLite.Test.v14"
    } else {
        r"Local\MemoryWatchLite.Public.v1"
    };
    for (i, x) in event.encode_utf16().enumerate() {
        name[i] = x
    }
    let quit = CreateEventW(0, 1, 0, name.as_ptr());
    if quit == 0 {
        return 2;
    }
    if cfg!(stop) {
        SetEvent(quit);
        CloseHandle(quit);
        return 0;
    }
    if GetLastError() == 183 {
        #[cfg(all(tray,not(qa)))]
        setup::message(0,loc!("MemoryWatch Lite is already running. Use its tray menu to exit before switching versions.","MemoryWatch Lite zaten çalışıyor. Sürüm değiştirmeden önce simge menüsünden çıkın."),false);
        CloseHandle(quit);
        return 3;
    }
    #[cfg(tray)]
    {
        #[cfg(not(qa))]
        match setup::first_run() {
            0 => {
                CloseHandle(quit);
                return 0;
            }
            2 => {
                CloseHandle(quit);
                return setup::start_installed();
            }
            _ => {}
        }
        return run_live(quit, &mut watch.observer);
    }
    #[cfg(not(tray))]
    {
        run_sampled(watch, quit)
    }
}
#[cfg(not(tray))]
unsafe fn run_sampled(watch: &mut Watch, quit: H) -> u32 {
    if cfg!(reclaim) {
        watch.state_status = if watch.learner.restore(&mut watch.output) {
            1
        } else {
            2
        };
        watch.restored = watch.learner.models.iter().filter(|m| m.trials > 0).count();
    }
    let mut failures = 0;
    loop {
        if watch.tick() {
            failures = 0
        } else {
            failures += 1
        }
        if failures >= 3 {
            break;
        }
        if WaitForSingleObject(quit, 30000) != 258 {
            break;
        }
    }

    for s in watch.table.iter_mut() {
        if s.owned {
            change(s, false)
        }
    }
    CloseHandle(quit);
    0
}
#[no_mangle]
pub extern "system" fn start() -> ! {
    #[cfg(probe)]
    unsafe {
        ExitProcess(probe())
    }
    #[cfg(not(probe))]
    unsafe {
        ExitProcess(run())
    }
}
