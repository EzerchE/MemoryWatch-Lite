//! Bounded return predictors. Signals can veto a memory hint, never authorize one.
use super::*;

#[derive(Default, Copy, Clone)]
struct Resume {
    left: u32, // whole uptime seconds, biased by one so zero means absent
    interval: u32,
    latency: u16,
    visits: u8,
    probes: u8,
}
impl Resume {
    fn depart(&mut self, now: u64) {
        self.left = (now / 1000 + 1).try_into().unwrap_or(0);
    }
    fn elapsed(self, now:u64) -> u64 {
        now.wrapping_sub(self.left.saturating_sub(1) as u64 * 1000)
    }
    fn back(&mut self, now: u64) -> bool {
        let away = self.elapsed(now);
        if core::mem::take(&mut self.left) == 0 || !(1000..=1_800_000).contains(&away) {
            return false;
        }
        self.visits = (self.visits + 1).min(4);
        let n = self.visits as u32;
        self.interval = ((n - 1) * self.interval + away as u32) / n;
        true
    }
    fn sample(&mut self, ms: u16) {
        self.probes = (self.probes + 1).min(4);
        let n = self.probes as u16;
        self.latency = ((n - 1) * self.latency + ms) / n;
    }
    fn protect(self, now: u64, costly: bool, falling: bool, error:u8) -> bool {
        if self.left == 0 {return false;}
        let elapsed = self.elapsed(now);
        if elapsed > 1_800_000 {return false;}
        let slow = self.probes >= 2 && self.latency >= 48;
        let margin = if costly || slow {120_000} else if falling {60_000} else {35_000};
        let margin = (margin + error as u64 * 1000).min(120_000);
        (slow && (costly || falling)) || (self.visits >= 2 &&
            elapsed.abs_diff(self.interval as u64) <= margin)
    }
}

#[link(name="kernel32", kind="raw-dylib")]
extern "system" {
    fn QueryPerformanceCounter(out: &mut i64) -> i32;
    fn QueryPerformanceFrequency(out: &mut i64) -> i32;
}
pub(super) fn clock() -> i64 {
    let mut t = 0;
    unsafe { QueryPerformanceCounter(&mut t); }
    t
}

#[derive(Default)]
pub(super) struct Forecast {
    apps: [Resume; N],
    // Smoothed absolute pre-update prediction error in seconds.
    errors: [u8; N],
    // Two bits per app. A slow return during expensive paging is correlation only.
    reuse: [u8; N/4],
    pending: (H,u32,u64),
    frequency: i64,
    pub(super) codec_ns: u32,
    pub(super) samples: u32,
    pub(super) returns: u32,
    pub(super) last_ms: u16,
    last_stall: bool,
    high: u8,
    until: u64,
}
impl Forecast {
    pub(super) fn reset(&mut self) {
        self.pending = (0,0,0);
        for a in &mut self.apps {a.left = 0;}
        self.high = 0;
        self.until = 0;
    }
    fn score(&self,i:usize)->u8 { (self.reuse[i/4] >> (2*(i%4))) & 3 }
    fn set_score(&mut self,i:usize,value:u8) {
        let shift=2*(i%4);
        self.reuse[i/4]=(self.reuse[i/4] & !(3<<shift)) | ((value&3)<<shift);
    }
    fn retain(&self,i:usize,now:u64)->bool {
        let a=self.apps[i];
        if a.left==0 || a.visits<2 || a.probes<2 || self.score(i)<2 {return false;}
        let elapsed=a.elapsed(now);
        elapsed<=1_800_000 && elapsed.abs_diff(a.interval as u64)<=180_000
    }
    pub(super) fn forget(&mut self, i: usize) { self.apps[i] = Resume::default(); self.errors[i] = 0; self.set_score(i,0); }
    pub(super) fn switch(&mut self, from: usize, to: usize, now: u64) {
        self.pending = (0,0,0);
        if from != 0 {
            self.apps[from-1].depart(now);
            let old = self.apps[to];
            if self.apps[to].back(now) {
                if old.visits >= 2 {
                    let error = (old.elapsed(now).abs_diff(old.interval as u64)/1000).min(120);
                    self.errors[to] = ((3*self.errors[to] as u64 + error + 2)/4) as u8;
                }
                self.pending.2 = now;
            }
        }
    }
    pub(super) fn timing(&mut self, start: i64, end: i64, now: u64) {
        if self.frequency == 0 { unsafe {QueryPerformanceFrequency(&mut self.frequency);} }
        if self.frequency <= 0 || start <= 0 || end < start {return;}
        let ns = (end-start).saturating_mul(1_000_000_000) / self.frequency;
        // Reject long scheduling gaps and require repeated elevated costs.
        if ns > 5_000_000 {self.high=0;return;}
        let n = self.samples.min(7) + 1;
        self.samples = self.samples.saturating_add(1);
        self.codec_ns = ((n-1)*self.codec_ns + ns as u32)/n;
        self.high = if ns >= 50_000 {(self.high+1).min(2)} else {0};
        if self.high >= 2 {self.until = now + 60_000;}
    }
}

impl Model {
    #[cfg(tray)]
    pub fn save_reuse(&self,out:&mut [u8]) {
        let f=&self.forecast;
        for (i,row) in out.chunks_exact_mut(8).enumerate() {
            let a=f.apps[i];
            row[..2].copy_from_slice(&((a.interval/1000) as u16).to_le_bytes());
            row[2..4].copy_from_slice(&a.latency.to_le_bytes());
            row[4..].copy_from_slice(&[a.visits,a.probes,f.errors[i],f.score(i)]);
        }
    }
    #[cfg(tray)]
    pub fn load_reuse(&mut self,data:&[u8],age:u32) {
        let f=&mut self.forecast;
        for (i,row) in data.chunks_exact(8).enumerate() {
            f.forget(i);
            let secs=u16::from_le_bytes([row[0],row[1]]);
            let latency=u16::from_le_bytes([row[2],row[3]]);
            if self.ids[i]==0 || age>=14 || !(1..=1800).contains(&secs) || latency>450 ||
                !(1..=4).contains(&row[4]) || row[5]>row[4] || row[6]>120 || row[7]>3 || row[7]>row[5] {continue;}
            let shift=age/7;
            f.apps[i]=Resume{left:0,interval:secs as u32*1000,latency,
                visits:row[4]>>shift,probes:row[5]>>shift};
            f.errors[i]=row[6];
            f.set_score(i,row[7]>>shift);
        }
    }
    #[cfg(tray)]
    pub fn return_count(&self)->u32 {self.forecast.returns}
    pub fn bind_return(&mut self, w:H, pid:u32) {
        if self.forecast.pending.2 != 0 {
            self.forecast.pending.0 = w;
            self.forecast.pending.1 = pid;
        }
    }
    pub fn probe_return(&mut self,w:H,pid:u32,now:u64,ms:u64,stall:bool,paging:Option<bool>) {
        let f = &mut self.forecast;
        let (window,id,at) = core::mem::take(&mut f.pending);
        if at == 0 || self.current == 0 || (window,id) != (w,pid)
            || now.wrapping_sub(at)>5000 || ms>450 {return;}
        f.last_ms = ms as u16;
        f.last_stall = stall;
        f.apps[self.current-1].sample(if stall {180} else {f.last_ms});
        let i=self.current-1;
        let score=f.score(i);
        if !stall && ms<48 {
            f.set_score(i,score.saturating_sub(1));
        } else if paging==Some(true) {
            f.set_score(i,(score+1).min(3));
        }
        f.returns = f.returns.saturating_add(1);
    }
    pub fn defer_memory(&self, name: &Name, now:u64, system_busy:bool) -> bool {
        let costly = system_busy || self.forecast.until > now;
        let falling = self.expected(now).is_some_and(|drop|drop>=32);
        if costly && falling {return true;}
        self.names.iter().position(|x|x==name)
            .is_some_and(|i| self.forecast.retain(i,now) || self.forecast.apps[i].protect(now,costly,falling,self.forecast.errors[i]))
    }

    #[cfg(tray)]
    pub fn forecast_details(&self, t:&mut Text) {
        let f = &self.forecast;
        if self.current != 0 {
            let score=self.accuracy[self.current-1];
            if score.n != 0 {
                let _ = local_write!(t,"Recent next-app hits {}/{}\n","Son geçiş isabeti {}/{}\n",score.bits.count_ones(),score.n);
            }
            if f.apps[self.current-1].visits>=3 {
                let _ = local_write!(t,"Return timing error {} s\n","Dönüş zamanı hatası {} sn\n",f.errors[self.current-1]);
            }
        }
        let now=unsafe{GetTickCount64()};
        if let Some(i)=(0..N).find(|&i| self.names[i][0]!=0 && f.retain(i,now)) {
            let _=local_write!(t,"Likely return | Keep RAM priority for {}\n","Yakın dönüş | RAM önceliğini koru {}\n",label(&self.names[i]));
        }
        if f.samples > 0 {
            let _ = local_write!(t,"Model update {} ns | Return probes {}", "Model güncelleme {} ns | Dönüş ölçümü {}", f.codec_ns, f.returns);
            if f.last_stall {
                let _ = write!(t,"{}", loc!(" | Return stalled"," | Dönüşte takılma"));
            } else if f.returns > 0 {
                let _ = local_write!(t," | Last reply {} ms"," | Son yanıt {} ms", f.last_ms);
            }
            let _ = writeln!(t);
        }
    }
}

#[cfg(selftest)]
pub(super) fn tests(model: &mut Model) -> bool {
    let f = &mut model.forecast;
    let mut a=Resume::default();
    if a.back(15000) {return false;}
    for start in [1000,201000] {
        a.depart(start);
        if !a.back(start+180000) {return false;}
    }
    a.depart(401000);
    if !a.protect(555000,false,false,0) || a.protect(500000,false,true,0)
        || !a.protect(500000,true,false,0) || a.protect(2300000,true,true,0) {return false;}
    if a.protect(530000,false,false,0) || !a.protect(530000,false,false,30) {return false;}
    f.apps[0] = a;
    f.switch(2,0,701000);
    if f.errors[0]!=30 {return false;}
    f.forget(0);
    if f.errors[0]!=0 {return false;}
    a.sample(50);
    a.sample(54);
    if !a.protect(410000,false,true,0) || a.protect(410000,false,false,0) {return false;}
    f.apps[0]=a;
    f.set_score(0,1);
    if f.retain(0,410000) {return false;}
    f.set_score(0,2);
    if !f.retain(0,410000) || f.retain(0,800000) {return false;}
    f.forget(0);
    if f.score(0)!=0 {return false;}
    f.frequency=1_000_000;
    f.timing(10,60,1000);
    if f.until!=0 {return false;}
    f.timing(20,80,2000);
    let ok=f.until==62000 && f.codec_ns==55000;
    f.apps[0] = a;
    model.names[0] = [1;64];
    let guarded = model.defer_memory(&[1;64],410000,true)
        && !model.defer_memory(&[2;64],410000,true)
        && !model.defer_memory(&[1;64],410000,false)
        && model.defer_memory(&[1;64],555000,false);
    model.clear();
    ok && guarded
}
