//! Read-only, bounded incident attribution. All evidence expires with this process.
use super::*;
#[path="store_cpu.rs"]
mod store_cpu;
#[path="families.rs"]
pub(crate) mod families;

const CAP: usize = 384;

#[derive(Clone, Copy, Default)]
struct Point {
    pid: u32,
    born: u64,
    cpu: u64,
    mib: u32,
    core: u32,
    growth: u32,
    reads:u64,
    trend:background::attribution::Trend,
    link:families::Link,
}

impl Point {
    fn compare(&mut self, old: Self, ms: u64) -> (u32, u32) {
        if self.pid != old.pid || self.born == 0 || self.born != old.born
            || !(15000..=45000).contains(&ms) || self.cpu < old.cpu {
            return (0, 0);
        }
        // GetProcessTimes counts 100 ns units. 100% means one logical CPU.
        self.core = ((self.cpu - old.cpu) / (ms * 100)).min(100000) as u32;
        if old.mib != u32::MAX && self.mib != u32::MAX {
            self.growth = self.mib.saturating_sub(old.mib);
        }
        let cpu = self.core.min(old.core);
        let growth = self.growth.min(old.growth);
        (if cpu >= 25 {cpu} else {0}, if growth >= 16 {growth} else {0})
    }
}

#[derive(Clone, Copy, Default)]
struct Hit {
    pid: u32,
    born: u64,
    score: u32,
    name: [u16; 32],
    kind: u8,
    at: u64,
}

impl Hit {
    fn thermal_id(self,now:u64)->Option<(u32,u64)> {
        (self.kind==3 && self.at==now && self.pid>4 && self.born!=0 && self.score>=50).then_some((self.pid,self.born))
    }
    fn rank(&mut self, p: Point, score: u32, name: &[u16], now: u64) {
        if score > self.score {
            self.pid = p.pid;
            self.born = p.born;
            self.score = score;
            self.at = now;
            self.name.copy_from_slice(&name[..32]);
        }
    }
    unsafe fn identify(&mut self, list: Option<&services::List>) {
        if self.score == 0 { return; }
        let Some(list) = list else { return };
        let h = OpenProcess(0x1000, 0, self.pid);
        if h == 0 { return; }
        let valid = times(h).is_some_and(|(born, _)| born == self.born);
        CloseHandle(h);
        if valid {
            self.kind = match list.identity(self.pid, &mut self.name) {
                0 => 3, // verified process, distinct from an unavailable service list
                other => other,
            };
        }
    }
    fn describe(&self, t: &mut Text, now: u64, cpu: bool) {
        if self.score == 0 || now.saturating_sub(self.at) > 600000 {
            let _ = local_write!(t, "Insufficient evidence", "Yetersiz veri");
            return;
        }
        self.name_only(t);
        self.amount(t,cpu);
    }
    fn name_only(&self,t:&mut Text){
        let kind = match self.kind {
            1 => loc!("Service", "Hizmet"),
            2 => loc!("Shared host", "Ortak işlem"),
            _ => loc!("Process", "İşlem"),
        };
        let _ = write!(t, "{} ", kind);
        for c in core::char::decode_utf16(self.name.iter().copied().take_while(|&v| v != 0)) {
            let c = c.unwrap_or('?');
            let _ = write!(t, "{}", if c.is_control() { '?' } else { c });
        }
        if !self.name.contains(&0) { let _ = write!(t, "…"); }
    }
    fn amount(&self,t:&mut Text,cpu:bool){
        if cpu {
            let _ = local_write!(t, " ≥{}% of one core", " ≥%{} tek çekirdek", self.score);
        } else {
            let _ = local_write!(t, " +{} MiB or more per interval", " aralık başına en az +{} MiB", self.score);
        }
    }
}

// Prefix [0,n) holds this scan. Tail [n,end) holds unconsumed old samples.
// If both populations together exceed CAP, drop one old sample, never
// compare a new process to an unrelated one.
fn take_previous(rows:&mut [Point], n:usize, end:&mut usize, current:Point)->Option<Point> {
    if let Some(offset)=rows[n..*end].iter().position(|old|
        old.pid==current.pid && old.born==current.born) {
        rows.swap(n,n+offset);
        return Some(rows[n]);
    }
    if *end<rows.len() {
        if n<*end {rows[*end]=rows[n];}
        *end+=1;
    }
    None
}

pub struct Monitor {
    hot: Hit,
    leaders:[Hit;4],
    #[cfg(qa)]
    pub load_stats:[u32;7],
    hot_run: u8,
    hot_retry: u64,
    pub hot_matches: u32,
    points: [Point; CAP],
    len: usize,
    last: u64,
    current: [Hit; 2],
    opening: [Hit; 2],
    events: [Hit; 2],
    active: [bool; 2],
    compression: Option<(u64,u32)>,
    pub(crate) meter: store_cpu::Meter,
    pub scans: u32,
    pub matched: u32,
}

impl Monitor {
    pub fn reset(&mut self) {
        // Only integer fields and booleans. Clear names as soon as learning stops.
        unsafe { core::ptr::write_bytes(self, 0, 1); }
    }

    #[inline(never)]
    unsafe fn collect(&mut self, now: u64, target:&mut background::Target,session:u32) -> [Hit; 2] {
        self.compression = None;
        let mut best = [Hit::default(); 2];
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap == -1 {
            self.len = 0;
            return best;
        }
        let dt = now.saturating_sub(self.last);
        let mut n = 0;
        let mut end = self.len;
        let mut e: Entry = zeroed();
        e.size = size_of::<Entry>() as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        let me = GetCurrentProcessId();
        while ok != 0 && n < CAP {
            if e.pid > 4 && e.pid != me {
                let h = OpenProcess(0x1000, 0, e.pid);
                if h != 0 {
                    if let Some((born, cpu)) = times(h) {
                        let mut m: Mem = zeroed();
                        m.cb = size_of::<Mem>() as u32;
                        let mib = if K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0 {
                            (m.private_ws as u64 / M) as u32
                        } else { u32::MAX };
                        let mut io=[0u64;6];
                        let reads=if GetProcessIoCounters(h,io.as_mut_ptr())!=0{io[3]}else{u64::MAX};
                        let mut link=families::Link::read(h,e.pid,e.parent,session);
                        if mib!=u32::MAX {link.commit=(m.commit as u64/M) as u32;}
                        let mut p = Point { pid: e.pid, born, cpu, mib,reads,link, ..Default::default() };
                        if let Some(old) = take_previous(&mut self.points,n,&mut end,p) {
                            let (c, g) = p.compare(old, dt);
                            if born!=0 && cpu>=old.cpu && (15000..=45000).contains(&dt){
                                p.trend=old.trend;
                                let bytes=if reads==u64::MAX{None}else{reads.checked_sub(old.reads)};
                                p.link.interval(cpu-old.cpu,bytes);
                                let gpu=target.balance.share(e.pid);
                                let values=p.trend.advance(dt,p.core,gpu,bytes,mib);
                                target.observe_load(e.pid,born,values,now);
                                #[cfg(qa)] {
                                    self.load_stats[4]+=1;
                                    self.load_stats[5]+=gpu.is_some() as u32;
                                    self.load_stats[6]+=bytes.is_some() as u32;
                                    for k in 0..4 {self.load_stats[k]+=(values[k]>0) as u32;}
                                }
                                let flags=target.balance.flags(now);
                                for k in 0..4{
                                    if flags & (1<<k)!=0 {
                                        self.leaders[k].rank(p,values[k] as u32,&e.name,now);
                                    }
                                }
                            }
                            self.matched = self.matched.saturating_add(1);
                            if e.name[..19] == tray::wide::<19>("Memory Compression")
                                && (15000..=45000).contains(&dt) && cpu >= old.cpu && born != 0 {
                                // Use the raw interval. The incident score c suppresses values below 25%.
                                self.compression = Some((now,p.core));
                            }
                            best[0].rank(p, c, &e.name, now);
                            best[1].rank(p, g, &e.name, now);
                        }
                        self.points[n] = p;
                        n += 1;
                    }
                    CloseHandle(h);
                }
            }
            ok = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
        target.families.scan(&mut self.points[..n],&target.balance,now,dt);
        self.len = n;
        self.last = now;
        self.scans += 1;
        best
    }

    pub unsafe fn tick(&mut self, now: u64, opening: bool, e: &energy::Energy, pressure: bool,target:&mut background::Target,session:u32) {
        self.leaders=[Hit::default();4];
        self.meter.sample(now,opening || pressure);
        let flags = [e.load.is_some_and(|v| v >= 85), pressure];
        let sustained = [e.health.cpu.sustained(), e.health.memory.sustained()];
        let hot = e.status(now).2 >= 850 || (e.status(now).2 != 0 && e.heat.throttled());
        self.hot = Hit::default();
        if !hot || now.saturating_sub(self.last)>45000 { self.hot_run=0; }
        // At most one extra three-snapshot burst per two minutes after completion.
        let extra = hot && now >= self.hot_retry;
        if extra {
            self.hot_run+=1;
            if self.hot_run==3 { self.hot_retry=now+120000; self.hot_run=0; }
        }
        if !extra && !opening && !flags[0] && !flags[1] && !target.balance.needs_evidence() && !target.families.needs_scan(now) {
            self.len = 0;
            self.active = flags;
            return;
        }
        if now.saturating_sub(self.last) > 45000 { self.active = [false; 2]; }
        let mut hits = self.collect(now,target,session);
        let list = if hits.iter().chain(&self.leaders).any(|h| h.score > 0) { services::List::get() } else { None };
        for h in &mut self.leaders {h.identify(list.as_ref());}
        for i in 0..2 {
            let h = &mut hits[i];
            h.identify(list.as_ref());
            if i==0 && hot && h.score>0 {
                self.hot=*h;
                self.hot_matches=self.hot_matches.saturating_add(1);
            }
            if opening && h.score > self.opening[i].score { self.opening[i] = *h; }
            if !self.active[i] || !flags[i] { self.current[i] = Hit::default(); }
            if sustained[i] && h.score > self.current[i].score { self.current[i] = *h; }
            if sustained[i] { self.events[i] = self.current[i]; }
        }
        self.active = flags;
    }

    pub fn hot_core(&self)->u32 { self.hot.score }
    pub fn hot_candidate(&self, now:u64)->Option<(u32,u64)> {
        self.hot.thermal_id(now)
    }
    pub fn contributors(&self,t:&mut Text,now:u64){
        for (k,h) in self.leaders.iter().enumerate(){
            if h.score==0 || h.kind==0 || now.wrapping_sub(h.at)>45000 {continue;}
            let label=["CPU","GPU",loc!("Read I/O","Okuma G/Ç"),"RAM"][k];
            let _=write!(t,"{} · ",label);
            h.name_only(t);
            let unit=["%","%"," MiB/s"," MiB"][k];
            let _=writeln!(t," {}{}{}",if h.score==255 {"≥"}else{"~"},h.score*if k==3{8}else{1},unit);
        }
    }

    pub fn describe_hot(&self,t:&mut Text,now:u64) {
        if self.hot.score!=0 && now.saturating_sub(self.hot.at)<=45000 {
            let _=local_write!(t,"Possible heat contributor: ","Olası ısı kaynağı: ");
            self.hot.describe(t,now,true);
            let _=writeln!(t);
        }
    }

    pub fn opening_candidate(&self, cpu: bool, now: u64) -> (u32,u64,u64) {
        let h = self.opening[(!cpu) as usize];
        if h.kind == 3 && h.score > 0 && now.saturating_sub(h.at) <= 45000 {
            (h.pid, h.born, h.at + 45000)
        } else { (0,0,0) }
    }

    // Only a fresh top interval with a verified non-service identity may rank a trial.
    pub fn compression_cpu(&self, now:u64) -> Option<u32> {
        self.meter.current(now).or_else(|| self.compression.filter(|(at,_)| now.wrapping_sub(*at)<=45000).map(|(_,cpu)|cpu.saturating_mul(10)))
    }
    pub fn candidate(&self, cpu: bool, now: u64) -> Option<(u32, u64)> {
        let h = self.events[(!cpu) as usize];
        (h.kind == 3 && h.score != 0 && h.at == now).then_some((h.pid, h.born))
    }

    pub fn describe(&self, t: &mut Text, now: u64, e: &energy::Energy) {
        if e.startup.slow {
            let _ = local_write!(t, "Slow sign-in candidates: ", "Yavaş açılış adayları: ");
            self.opening[0].describe(t, now, true);
            let _ = write!(t, " | ");
            self.opening[1].describe(t, now, false);
            let _ = writeln!(t);
        }
        for (i, count) in [e.health.cpu.episodes, e.health.memory.episodes].iter().enumerate() {
            if *count == 0 { continue; }
            let label = if i == 0 {loc!("CPU candidate", "CPU adayı")} else {loc!("RAM candidate", "RAM adayı")};
            let _ = write!(t, "{}: ", label);
            self.events[i].describe(t, now, i == 0);
            let _ = writeln!(t);
        }
    }
}

#[cfg(history_probe)]
pub fn tests() -> bool {
    if !store_cpu::tests() {return false;}
    let first = Point { pid: 7, born: 8, mib: 100, ..Default::default() };
    let hot=Hit{kind:3,at:123,pid:7,born:8,score:50,..Default::default()};
    if hot.thermal_id(123)!=Some((7,8)) || hot.thermal_id(124).is_some()
        || (Hit{score:49,..hot}).thermal_id(123).is_some()
        || (0..3).any(|kind|(Hit{kind,..hot}).thermal_id(123).is_some()){return false;}
    let second = Point {pid:8,..first};
    let new = Point {pid:9,..first};
    let mut small = [first, second, Point::default()];
    let mut end = 2;
    if take_previous(&mut small,0,&mut end,new).is_some() || end!=3 {return false;}
    small[0]=new;
    if take_previous(&mut small,1,&mut end,first).map(|p|p.pid)!=Some(7)
        || take_previous(&mut small,2,&mut end,second).map(|p|p.pid)!=Some(8)
        || take_previous(&mut small,0,&mut end,Point{born:99,..new}).is_some() || end!=3 {return false;}
    let mut low = Point {cpu: 15000000, ..first};
    if low.compare(first,15000).0 != 0 || low.core != 10 {return false;}
    let mut next = Point { cpu: 45000000, mib: 124, ..first };
    if next.compare(first, 15000) != (0, 0) { return false; }
    let mut last = Point { cpu: 82500000, mib: 140, ..first };
    if last.compare(next, 15000) != (25, 16) { return false; }
    let mut reused = Point { born: 9, ..last };
    if reused.compare(next, 15000) != (0, 0) || last.compare(next, 46000) != (0,0) {return false;}
    let mut missing = Point { mib: u32::MAX, ..first };
    missing.cpu = next.cpu;
    if missing.compare(next, 15000) != (0,0) { return false; }
    let mut hit = Hit::default();
    let mut name = tray::wide::<32>("viewer.exe");
    name[31] = 65; // bytes after the terminator must not trigger truncation
    hit.rank(last, 25, &name, 1000);
    hit.rank(next, 24, &tray::wide::<32>("other.exe"), 2000);
    let mut buf = [0; 160];
    let mut t = Text {buf: &mut buf, len: 0};
    ui::set(false);
    hit.describe(&mut t, 1000, true);
    if &t.buf[..t.len] != "Process viewer.exe ≥25% of one core".as_bytes() {return false}
    hit.kind = 2;
    ui::set(true);
    t.len = 0;
    hit.describe(&mut t, 2000, false);
    if !t.buf[..t.len].starts_with("Ortak işlem viewer.exe".as_bytes()) {return false}
    t.len = 0;
    hit.describe(&mut t, 601001, false);
    ui::set(false);
    &t.buf[..t.len] == b"Yetersiz veri"
}
