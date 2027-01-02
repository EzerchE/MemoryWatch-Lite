//! Persist only bounded usage averages, never live power readings or actions. Automatic thermal decisions refer to Windows thermal zones.
#[cfg(tray)]
use super::*;
#[cfg(tray)]
pub(super) mod frequency;
#[cfg(tray)]
pub(crate) mod gpu;
#[cfg(tray)]
#[link(name = "powrprof", kind = "raw-dylib")]
extern "system" {
    fn CallNtPowerInformation(level: u32, input: H, il: u32, out: *mut u32, len: u32) -> i32;
}
#[cfg(tray)]
#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn PerfOpenQueryHandle(machine: H, q: *mut H) -> u32;
    fn PerfAddCounters(q: H, ids: *mut u32, n: u32) -> u32;
    fn PerfQueryCounterData(q: H, buf: *mut u32, size: u32, used: *mut u32) -> u32;
    fn PerfCloseQueryHandle(q: H) -> u32;
}
#[cfg(tray)]
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetSystemPowerStatus(s: *mut u32) -> i32;
}

#[cfg(all(tray,qa))]
pub unsafe fn test_zone()->u16 {
    let mut v=[0u16;2];
    if setup::GetEnvironmentVariableW(tray::wide::<24>("MWL_ZONE_TEST").as_ptr(),v.as_mut_ptr(),2)==1 {
        return v[0].saturating_sub(48);
    }
    0
}

// One PERF_MULTIPLE_INSTANCES block, each instance followed by a DWORD value.
// Validate lengths and alignment before consuming the next record. Only explicit labels identify a component.
#[cfg(selftest)]
fn decode(b:&[u32],standard:bool)->Option<u32>{ decode_tags(b,standard,&mut [0;4]) }
#[cfg(selftest)]
fn decode_tags(b:&[u32],standard:bool,tags:&mut [u16;4])->Option<u32>{
    decode_all(b,standard,tags).map(|x|x.0)
}
fn decode_all(b:&[u32],standard:bool,tags:&mut [u16;4])->Option<(u32,u32,Option<u32>,Option<u32>)>{
    if b.len()<18 || b[0] as usize!=b.len()*4 || !(1..=2).contains(&b[1]) || b[14]%4!=0{return None}
    let end=12+b[14] as usize/4;
    if b[1]==1 && end!=b.len(){return None}
    let mut local=None;
    let (t,key)=block(b.get(12..end)?,standard,tags,None,&mut local)?;
    let reason=if b[1]==2 {block(&b[end..],false,&mut [0;4],Some(key),&mut local).map(|x|x.0)}else{None};
    Some((t,key,reason,local))
}
fn block(b:&[u32],standard:bool,_tags:&mut [u16;4],target:Option<u32>,local:&mut Option<u32>)->Option<(u32,u32)>{
    let mut key=0;
    let mut matched=false;

    if b.len()<6 || b[0]!=0 || b[1]!=4 || b[2] as usize!=b.len()*4
        || b[4]!=b[2]-16 || b[5]==0
    {
        return None;
    }
    let mut i = 6;
    let mut high = 0;
    for _ in 0..b[5] {
        let size = *b.get(i)?;
        if size < 8 || size % 8 != 0 {
            return None;
        }
        let start=i+2;
        i += (size / 4) as usize;
        if *b.get(i)? != 4 {
            return None;
        }
        let bytes = *b.get(i + 1)?;
        if bytes < 12 || bytes % 8 != 0 {
            return None;
        }
        let raw = *b.get(i + 2)?;
        // Counter 0 reports whole kelvin, counter 3 reports tenths of kelvin.
        let value=if standard && (274..=403).contains(&raw) {
            (raw-273)*10
        } else if !standard && (2733..=4032).contains(&raw) {
            raw-2732
        } else {0};
        // Match the same UTF-16 instance even when the reason counter is reordered.
        let mut id=0u32;
        for c in b[start..i].iter().flat_map(|x|[*x&65535,*x>>16]).take_while(|&x|x!=0){
            id=id.wrapping_mul(33)^c;
        }
        if let Some(wanted)=target {
            if raw>3{return None}
            if id==wanted && id!=0 {
                *local=if matched {None}else{Some(raw)};
                matched=true;
            }
            high|=raw;
            i+=(bytes/4) as usize;
            continue;
        }
        if value>high {
            key=id;
            high=value;
        }
        #[cfg(tray)]
        if value!=0 {
            let name=&b[start..i];
            sensors::tagged(unsafe{core::slice::from_raw_parts(name.as_ptr().cast(),name.len()*2)},_tags,value);
        }
        i += (bytes / 4) as usize;
    }
    (i==b.len() && (target.is_some()||high!=0)).then_some((high,key))
}
#[cfg(tray)]
#[inline(never)]
unsafe fn zone(standard:bool,tags:&mut [u16;4],meta:&mut (u32,Option<u32>,Option<u32>)) -> u32 {
    #[cfg(qa)]
    match test_zone() {
        1 if !standard=>return 0,
        2=>return 0,
        _=>{}
    }
    let mut q = 0;
    if PerfOpenQueryHandle(0, &mut q) != 0 {
        return 0;
    }
    // Thermal Zone Information, counter 3 (High Precision Temperature), all zones.
    let mut id = [
        0x52bc5412, 0x449cdac2, 0x4496c28b, 0x6bfe8838, 0, 48, if standard {0} else {3}, 0xffffffff, 0, 0, 42, 0,
    ];
    let mut buf = [0u64; 256];
    let mut used = 0;
    let mut ptr=buf.as_mut_ptr().cast::<u32>();
    let mut cap=2048;
    let mut status=if PerfAddCounters(q,id.as_mut_ptr(),48)==0 && id[4]==0 {
        // Counter 2 reports thermal (bit 0) and electrical (bit 1) limits.
        // Register separately so devices lacking this counter still report temperature.
        let mut reason=id;
        reason[6]=2;
        reason[9]=0;
        PerfAddCounters(q,reason.as_mut_ptr(),48);
        PerfQueryCounterData(q,ptr,cap,&mut used)
    } else {1};
    // PERF returns ERROR_NOT_ENOUGH_MEMORY and the required byte count.
    let mut extra=core::ptr::null_mut();
    if status==8 && (2049..=16384).contains(&used) {
        cap=used;
        extra=pool_alloc(0,cap as usize,0x3000,4);
        if !extra.is_null() {
            ptr=extra.cast();
            status=PerfQueryCounterData(q,ptr,cap,&mut used);
        }
    }
    PerfCloseQueryHandle(q);
    let value=if status==0 && used<=cap && used%8==0 {
        let mut found=[0;4];
        decode_all(core::slice::from_raw_parts(ptr,used as usize/4),standard,&mut found)
            .map(|(v,k,r,l)|{*tags=found;*meta=(k,r,l);v}).unwrap_or(0)
    } else {0};
    if !extra.is_null() {VirtualFree(extra as usize,0,0x8000);}
    value
}

#[derive(Clone, Copy, Default)]
struct Reading {
    ac: bool,
    dc: bool,
    low: bool,
    mw: u32,
    zone: u32,
}
impl Reading {
    fn from_raw(flags: u32, power: u32, rate: i32, zone: u32) -> Self {
        let source = flags & 255;
        let status = flags >> 8 & 255;
        let percent = flags >> 16 & 255;
        let dc = source == 0 && status != 255 && status & 128 == 0 && power & 0xffff == 0x100;
        let low = dc && (percent <= 20 || status & 6 != 0 || flags >> 24 == 1);
        // SYSTEM_BATTERY_STATE.Rate is signed. Unknown, relative-looking and
        // contradictory readings never train a discharge baseline.
        let mw = if dc && power >> 16 == 0x100 && (-500000..=-100).contains(&rate) {
            (-rate) as u32
        } else {
            0
        };
        Self {
            ac: source == 1,
            dc,
            low,
            mw,
            zone,
        }
    }
}
#[derive(Default)]
struct Trend {
    mean: u32,
    n: u8,
    streak: u8,
}
impl Trend {
    fn learn(&mut self, v: u32, margin: u32) -> bool {
        if v == 0 {
            self.streak = 0;
            return false;
        }
        let high = self.n >= 4 && v >= self.mean + margin;
        self.streak = if high { (self.streak + 1).min(2) } else { 0 };
        self.n = (self.n + 1).min(16);
        let n = self.n as u32;
        self.mean = (self.mean * (n - 1) + v) / n;
        self.streak == 2
    }
}
#[derive(Default)]
#[cfg_attr(selftest, allow(dead_code))]
pub struct Energy {
    pub health: super::health::Health,
    pub startup: super::startup::Startup,
    profiles: [Profile; 2],
    changed: bool,
    checkpoint: bool,
    pub loaded: [bool; 2],
    pub(crate) prev: super::performance::Snapshot,
    constrained:bool,
    switches: u32,
    quiet: u8,
    pub mode: u8,
    pub load: Option<u32>,
    pub adapted: u32,
    last: u64,
    missing_until: u64,
    #[cfg(tray)]
    pub sensor:u8,
    #[cfg(tray)]
    pub devices:sensors::Devices,
    #[cfg(tray)]
    pub heat:heat::Heat,
    #[cfg(tray)]
    pub clock:frequency::Clock,
    pub interval_mhz:Option<u32>,
    pub zone_id:u32,
    #[cfg(tray)]
    pub thermal_cost:cost::Meter,
    #[cfg(tray)]
    pub power_events:u32,
    #[cfg(tray)]
    event_at:u64,
    #[cfg(tray)]
    reprobe:bool,
    reading: Reading,
    drain: [Trend; 2],
    thermal: [Trend; 2],
    cause: u8,
    cool: u8,
    owned: bool,
    blocked: bool,
    pub samples: u32,
    pub on_battery: u32,
    pub rates: u32,
    pub zones: u32,
    pub eco_samples: u32,
    pub reduced: u32,
    pub watts_sum: u64,
    pub max_zone: u32,
}
#[derive(Default)]
struct Average {
    mean: u32,
    n: u8,
}
impl Average {
    fn push(&mut self, x: u32) {
        self.n = (self.n + 1).min(12);
        let n = self.n as u32;
        self.mean = (self.mean * (n - 1) + x + n / 2) / n
    }
}
#[derive(Default)]
struct Profile {
    #[cfg_attr(selftest, allow(dead_code))]
    day: u32,
    active: Average,
    pace: Average,
}
impl Energy {
    #[cfg(tray)]
    pub fn checkpoint(&mut self, today: u32) -> Option<bool> {
        if !core::mem::take(&mut self.changed) {
            return None;
        }
        self.profiles[self.reading.dc as usize].day = today;
        Some(core::mem::take(&mut self.checkpoint))
    }
    #[cfg(tray)]
    pub fn encode(&self, out: &mut [u8]) {
        for (p, b) in self.profiles.iter().zip(out.chunks_exact_mut(8)) {
            b[..4].copy_from_slice(&p.day.to_le_bytes());
            b[4..].copy_from_slice(&[p.active.mean as u8, p.pace.mean as u8, p.active.n, 0]);
        }
    }
    #[cfg(tray)]
    pub fn decode(&mut self, data: &[u8], today: u32) {
        for (i, b) in data.chunks_exact(8).take(2).enumerate() {
            let day = u32::from_le_bytes(b[..4].try_into().unwrap());
            let n = b[6];
            if day == 0
                || today.wrapping_sub(day) >= 30
                || !(1..=12).contains(&n)
                || b[4] > 100
                || b[5] > 60
                || b[7] != 0
            {
                continue;
            }
            self.profiles[i] = Profile {
                day,
                active: Average {
                    mean: b[4] as u32,
                    n,
                },
                pace: Average {
                    mean: b[5] as u32,
                    n,
                },
            };
            self.loaded[i] = true;
        }
    }
    #[cfg(history_probe)]
    pub fn fixture(&mut self, today: u32) {
        let mut now = 0;
        for dc in [false, true] {
            let r = Reading {
                ac: !dc,
                dc,
                ..Default::default()
            };
            for _ in 0..6 {
                now += 15000;
                if !dc {
                    self.switched();
                    self.switched()
                }
                self.train(r, now, false, Some(if dc { 12 } else { 42 }));
                self.record(r, now, false);
                self.checkpoint(today);
            }
        }
    }
    #[cfg(history_probe)]
    pub fn verified(&self, today: u32) -> bool {
        let [a, b] = &self.profiles;
        if self.loaded != [true, true]
            || (a.active.mean, a.pace.mean, a.active.n) != (42, 2, 5)
            || (b.active.mean, b.pace.mean, b.active.n) != (12, 0, 5)
            || self.mode != 0
            || self.owned
            || self.last != 0
        {
            return false;
        }
        let mut data = [0; 16];
        self.encode(&mut data);
        for (i, val) in [(4, 101), (5, 61), (6, 0), (6, 13), (7, 1)] {
            let mut bad = data;
            bad[i] = val;
            let mut e = Self::default();
            e.decode(&bad, today);
            if e.loaded != [false, true] {
                return false;
            }
        }
        for date in [today - 30, today + 1] {
            data[..4].copy_from_slice(&date.to_le_bytes());
            let mut e = Self::default();
            e.decode(&data, today);
            if e.loaded != [false, true] {
                return false;
            }
        }
        true
    }
    fn record(&mut self, r: Reading, now: u64, idle: bool) {
        let gap = now.saturating_sub(self.last) > 60000;
        if gap || self.reading.dc != r.dc {
            self.cause = 0;
            self.cool = 0;
            for t in self.drain.iter_mut().chain(self.thermal.iter_mut()) {
                t.streak = 0
            }
        }
        self.last = now;
        self.reading = r;
        self.samples += 1;
        self.on_battery += r.dc as u32;
        self.rates += (r.mw != 0) as u32;
        self.watts_sum += r.mw as u64;
        self.zones += (r.zone != 0) as u32;
        self.max_zone = self.max_zone.max(r.zone);
        self.drain[(!idle) as usize].streak = 0;
        let d = &mut self.drain[idle as usize];
        let rising = d.learn(r.mw, (d.mean / 4).max(1500));
        let warm = self.thermal[r.dc as usize].learn(r.zone, 60);
        let next = if r.zone >= 850 || (warm && r.zone >= 550) {
            3
        } else if r.low {
            2
        } else if rising {
            1
        } else {
            0
        };
        if next != 0
            || self.cool != 0
            || (self.cause == 3 && r.zone == 0)
            || (self.cause == 1 && r.mw == 0)
        {
            self.cause = next;
            self.cool = 0
        } else if self.cause != 0 {
            self.cool = 1
        }
    }
    #[cfg(tray)]
    pub fn heat_guard(&self,now:u64)->bool {
        self.status(now).4==3
    }
    pub fn saving(&self) -> bool {
        self.cause != 0
    }
    pub fn switched(&mut self) {
        self.switches = self.switches.saturating_add(1);
        self.quiet = 0;
        if self.mode == 1 {
            self.mode = 0
        }
    }
    fn train(&mut self, r: Reading, now: u64, idle: bool, cpu: Option<u32>) {
        let switches = core::mem::take(&mut self.switches);
        let previous = core::mem::take(&mut self.quiet);
        self.mode = 0;
        self.load = None;
        let dt = now.saturating_sub(self.last);
        if self.last == 0
            || !(15000..=45000).contains(&dt)
            || (!r.ac && !r.dc)
            || (r.ac, r.dc) != (self.reading.ac, self.reading.dc)
        {
            return;
        }
        let Some(load) = cpu.filter(|&x| x <= 100) else {
            return;
        };
        self.load = Some(load);
        let p = &mut self.profiles[r.dc as usize];
        let pace = (switches.min(60) * 15000 + dt as u32 / 2) / (dt as u32);
        let ready = p.active.n >= 4;
        // AC favors rapid response. On battery allow ordinary sustained work
        // to stay in economy mode, but protect bursts on either source.
        let burst = (p.pace.mean + if r.dc { 2 } else { 1 }).clamp(3, 10);
        let high = (p.active.mean + if r.dc { 18 } else { 12 }).clamp(55, 90);
        let busy = ready && !idle && (pace >= burst || load >= high);
        let low = if r.dc {
            (p.active.mean + 5).min(35)
        } else {
            (p.active.mean * 3 / 4).clamp(5, 25)
        };
        if ready && switches == 0 && load <= low {
            self.quiet = previous.saturating_add(1).min(2);
        }
        let calm = self.quiet == 2 || (self.quiet == 1 && idle);
        self.mode = if busy {
            2
        } else if calm {
            1
        } else {
            0
        };
        if self.mode != 0 {
            self.adapted += 1
        }
        if !idle {
            p.active.push(load);
            p.pace.push(pace);
            self.changed = true;
            self.checkpoint |= matches!(p.active.n, 1 | 4);
        }
    }
    #[cfg(tray)]
    pub fn status(&self, now: u64) -> (bool, bool, u32, u32, u8, bool, u8, u8) {
        let r = self.reading;
        if self.last == 0 || now.saturating_sub(self.last) > 45000 {
            return (false, false, 0, 0, 0, false, 0, 0);
        }
        (
            r.ac,
            r.dc,
            r.zone,
            r.mw,
            self.cause,
            self.owned,
            self.profiles[0].active.n,
            self.profiles[1].active.n,
        )
    }
    pub fn interval(&self) -> u64 {
        if self.saving() {
            3000
        } else if self.mode == 1 {
            if self.reading.dc {
                4000
            } else {
                3000
            }
        } else {
            2000
        }
    }
    pub fn eco(&self) -> bool {
        self.constrained || self.saving() || self.reading.dc || self.mode == 1
    }
    pub fn service_ms(&self) -> u64 {
        if self.saving() || self.mode == 1 && self.reading.dc {
            1800000
        } else if self.mode == 1 {
            1200000
        } else {
            900000
        }
    }
    pub fn idle_ms(&self) -> u64 {
        if self.saving() {
            15000
        } else if self.mode == 1 {
            if self.reading.dc {
                15000
            } else {
                8000
            }
        } else if self.reading.dc {
            10000
        } else {
            5000
        }
    }
    #[cfg(tray)]
    pub fn power_event(&mut self,now:u64)->bool {
        if self.event_at!=0 && now.saturating_sub(self.event_at)<2000 {return false;}
        self.event_at=now;
        self.power_events=self.power_events.saturating_add(1);
        self.missing_until=0;
        self.reprobe=true;
        self.devices=Default::default();
        self.heat.reset();
        self.clock.reset();
        self.thermal_cost.reset();
        true
    }
    #[cfg(tray)]
    pub unsafe fn refresh(&mut self, now: u64, idle: bool, pressure: bool) {
        if self.last != 0 && now.saturating_sub(self.last) < 15000 {
            return;
        }
        let mut status = [0u32; 3];
        let mut b = [0u32; 8];
        let flags = if GetSystemPowerStatus(status.as_mut_ptr()) != 0 {
            status[0]
        } else {
            0x00ffffff
        };
        if CallNtPowerInformation(5, 0, 0, b.as_mut_ptr(), 32) != 0 {
            b = [0; 8]
        }
        self.devices.zones=[0;4];
        let mut meta=(0,None,None);
        let mut mhz=None;
        if (flags as u8)!=self.reading.ac as u8 || (flags as u8)>1 {self.clock.reset();}
        let temp = if now >= self.missing_until {
            let start=cost::clock();
            let mut standard=!core::mem::take(&mut self.reprobe) && self.sensor==2;
            let mut t=zone(standard,&mut self.devices.zones,&mut meta);
            if t==0 {
                standard=!standard;
                t=zone(standard,&mut self.devices.zones,&mut meta);
            }
            if t!=0 && flags as u8<=1 {mhz=self.clock.sample(now);}
            self.thermal_cost.record(start,t!=0);
            self.sensor=if t==0 {0} else if standard {2} else {1};
            if t==0 {
                let delay=if self.thermal_cost.costly() {
                    self.thermal_cost.save();
                    900000
                } else {300000};
                self.missing_until=now+delay;
            }
            t
        } else {
            0
        };
        let r = Reading::from_raw(flags, b[0], b[4] as i32, temp);
        let s = performance::transition();
        self.train(r, now, idle, s.load(self.prev).map(|v| v as u32));
        self.health.sample(now, self.load, (s.total > 0).then_some(s.available), pressure);
        let source = (r.ac != r.dc).then_some(r.dc);
        if self.startup.sample(now, source, self.load, pressure, history::day()) {
            self.checkpoint = true;
            self.changed = true;
        }
        self.prev = s;
        if (r.ac,r.dc)!=(self.reading.ac,self.reading.dc) || (!r.ac && !r.dc) {self.heat.reset();}
        let zone_key=if meta.0==0 {0} else {meta.0 ^ ((self.sensor as u32)<<30)};
        self.interval_mhz=mhz;
        self.zone_id=zone_key;
        self.heat.sample(now,zone_key,temp,self.load,meta.1,meta.2,source,history::day(),mhz);
        self.record(r, now, idle);
        if self.heat.risk || self.heat.throttled(){self.cause=3;self.cool=0;}
    }
    #[cfg(tray)]
    pub unsafe fn finish(&mut self,enabled:bool,busy:bool){
        self.constrained=busy;
        self.apply(enabled && self.eco());
        self.eco_samples += self.owned as u32;
        self.reduced += (self.saving() || self.mode == 1) as u32;
    }
    #[cfg(tray)]
    pub unsafe fn apply(&mut self, want: bool) {
        // Only the resident monitor. Never change an existing throttle override.
        let h = -1;
        let current = background::qos(h);
        if self.owned {
            if current == Some(background::ECO) {
                if !want && SetProcessInformation(h, 4, background::AUTO.as_ptr(), 12) != 0 {
                    self.owned = background::qos(h) != Some(background::AUTO)
                }
            } else if current.is_some() {
                self.owned = false;
                self.blocked = true
            }
        } else if want && !self.blocked && current == Some(background::AUTO) {
            if SetProcessInformation(h, 4, background::ECO.as_ptr(), 12) != 0 {
                self.owned = true;
                if background::qos(h) != Some(background::ECO) {
                    self.blocked = true;
                    self.apply(false)
                }
            } else {
                self.blocked = true
            }
        }
    }
    #[cfg(tray)]
    pub fn describe(&self, t: &mut Text, now: u64) {
        if self.last == 0 || now.saturating_sub(self.last) > 45000 {
            let _ = local_write!(t, "Energy data pending", "Enerji verileri bekleniyor");
            return;
        }
        let r = self.reading;
        if r.mw > 0 {
            let _ = local_write!(
                t,
                "{}.{:01} W draw | ",
                "{}.{} W tüketim | ",
                r.mw / 1000,
                r.mw / 100 % 10
            );
        }
        if r.zone > 0 {
            if self.sensor==2 {let _=local_write!(t,"Standard ","Standart ");}
            let _ = local_write!(
                t,
                "Zone {}.{} C | ",
                "Isı bölgesi {}.{} °C | ",
                r.zone / 10,
                r.zone % 10
            );
        } else {
            let _ = local_write!(t, "No Windows zone | ", "Windows ısı bölgesi yok | ");
        }
        let _ = write!(
            t,
            "{}{}",
            match self.cause {
                3 => loc!("Heat guard", "Isı koruması"),
                2 => loc!("Low battery", "Düşük pil"),
                1 => loc!("High draw", "Yüksek tüketim"),
                _ if r.dc => loc!("Battery", "Pilde"),
                _ => loc!("Normal", "Normal"),
            },
            if self.owned {
                loc!(" | Monitor EcoQoS", " | İzleyici EcoQoS")
            } else {
                ""
            }
        );
    }
}
#[cfg(selftest)]
pub fn tests() -> bool {
    let mut profile = Energy::default();
    let mut now = 0;
    for dc in [false, true] {
        let r = Reading {
            ac: !dc,
            dc,
            ..Default::default()
        };
        for n in 0..=6 {
            now += 15000;
            profile.train(r, now, false, Some(if dc { 10 } else { 24 }));
            profile.record(r, now, false);
            if n == 0 && profile.load.is_some() {
                return false;
            }
        }
        if profile.mode != dc as u8
            || profile.eco() != dc
            || profile.interval() != if dc { 4000 } else { 2000 }
        {
            return false;
        }
        for _ in 0..5 {
            profile.switched()
        }
        now += 15000;
        profile.train(r, now, false, Some(85));
        profile.record(r, now, false);
        if profile.mode != 2 || profile.interval() != 2000 || profile.service_ms() != 900000 {
            return false;
        }
        now += 15000;
        profile.train(r, now, true, Some(1));
        profile.record(r, now, true);
        if !profile.eco()
            || profile.service_ms() != if dc { 1800000 } else { 1200000 }
            || profile.idle_ms() != if dc { 15000 } else { 8000 }
        {
            return false;
        }
    }
    if profile.profiles[0].active.mean <= profile.profiles[1].active.mean {
        return false;
    }
    profile.train(profile.reading, now + 61000, false, Some(98));
    if profile.mode != 0 || profile.load.is_some() {
        return false;
    }
    let ac = Reading {
        ac: true,
        ..Default::default()
    };
    let mut p = Energy::default();
    for i in 1..=7 {
        p.train(ac, i * 15000, false, Some(if i <= 5 { 30 } else { 6 }));
        p.record(ac, i * 15000, false);
        if p.eco() != (i == 7) {
            return false;
        }
    }
    p.switched();
    if p.eco() || p.interval() != 2000 {
        return false;
    }
    let absent = Reading::from_raw(0x00ff8000, 0, -12000, 0);
    if absent.dc || absent.low || absent.mw != 0 {
        return false;
    }
    let mut adapt = Energy::default();
    for (i, v) in [860, 600, 600].iter().enumerate() {
        adapt.record(
            Reading::from_raw(1, 1, 0, *v),
            15000 * (1 + i as u64),
            false,
        );
        if adapt.saving() != (i < 2) {
            return false;
        }
    }
    let mut b = [0u32; 24];
    b[0] = 96;
    b[1] = 1;
    b[13] = 4;
    b[14] = 48;
    b[16] = 32;
    b[17] = 1;
    b[18] = 8;
    b[20] = 4;
    b[21] = 16;
    b[22] = 3312;
    if decode(&b,false) != Some(580) || decode(&b,true).is_some() {
        return false;
    }
    b[22]=331;
    if decode(&b,true)!=Some(580) || decode(&b,false).is_some() {return false;}
    let mut multi=[0u32;30];
    multi[..24].copy_from_slice(&b);
    multi[24..].copy_from_slice(&b[18..]);
    multi[0]=120;
    multi[14]=72;
    multi[16]=56;
    multi[17]=2;
    multi[28]=350;
    if decode(&multi,true)!=Some(770) {return false;}
    // Two zones in opposite order. A cooler zone alone reports a heat limit.
    let mut pair=[0u32;56];
    pair[..18].copy_from_slice(&multi[..18]);
    pair[0]=224; pair[1]=2;
    for off in [12,34] {
        pair[off+1]=4; pair[off+2]=88; pair[off+4]=72; pair[off+5]=2;
        for j in [off+6,off+14] {
            pair[j]=16; pair[j+4]=4; pair[j+5]=16;
        }
    }
    pair[20]=65; pair[24]=350; pair[28]=66; pair[32]=340;
    pair[42]=66; pair[46]=1; pair[50]=65; pair[54]=0;
    if decode_all(&pair,true,&mut [0;4])!=Some((770,65,Some(1),Some(0))){return false}
    pair[42]=65;
    if decode_all(&pair,true,&mut [0;4])!=Some((770,65,Some(1),None)){return false}
    multi[22]=0;
    multi[28]=u32::MAX;
    if decode(&multi,true).is_some() {return false;}
    b[18] = u32::MAX;
    if decode(&b,false).is_some() {
        return false;
    }
    let mut e = Energy::default();
    for i in 1..=6 {
        let r = Reading::from_raw(
            50 << 16,
            0x1000100,
            if i > 4 { -20000 } else { -10000 },
            500,
        );
        e.record(r, i * 15000, false);
        if e.saving() != (i == 6) || !r.dc || e.idle_ms() < 10000 {
            return false;
        }
    }
    e.record(Reading::from_raw(1, 0x101, 12000, 0), 110000, false);
    if e.saving() || e.idle_ms() != 5000 || e.reading.mw != 0 {
        return false;
    }
    e.record(
        Reading::from_raw(10 << 16, 0x1000100, i32::MIN, 0),
        130000,
        true,
    );
    if e.cause != 2 || e.reading.mw != 0 {
        return false;
    }
    for i in 1..=6 {
        e.record(
            Reading::from_raw(0x00ff8001, 1, 0, if i <= 4 { 560 } else { 680 }),
            130000 + i * 15000,
            false,
        );
    }
    if e.cause != 3 || e.reading.dc {
        return false;
    }
    e.record(Reading::default(), 230000, false);
    !e.saving() && e.idle_ms() == 5000
}
