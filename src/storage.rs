//! Checkpointed read latency and demand paging estimates. No disk benchmark.
use super::*;

// SystemPerformanceInformation, x64. Unstable native layout, read only
// the fixed prefix through PageReadIoCount. Unsupported layouts fail open.
unsafe fn paging() -> Option<(u32,u32)> {
    #[link(name="kernel32",kind="raw-dylib")]
    extern "system" {
        #[link_name="GetModuleHandleW"]
        fn module(name:usize)->H;
        fn GetProcAddress(h:H,name:*const u8)->usize;
    }
    type Query=unsafe extern "system" fn(u32,*mut u8,u32,*mut u32)->i32;
    let h=module(tray::wide::<16>("ntdll.dll").as_ptr() as usize);
    if h==0 {return None;}
    let addr=GetProcAddress(h,b"NtQuerySystemInformation\0".as_ptr());
    if addr==0 {return None;}
    let query:Query=core::mem::transmute(addr);
    let mut data=[0u64;64];
    let mut len=0;
    if query(2,data.as_mut_ptr().cast(),512,&mut len)!=0 || !(312..=512).contains(&len) {
        return None;
    }
    Some((data[10] as u32,(data[10]>>32) as u32))
}

#[derive(Default,Copy,Clone)]
struct Raw { time:u64, ticks:u64, reads:u32, pages:u32, ios:u32 }

#[derive(Default)]
pub(super) struct Cost {
    prev:Raw,
    at:u64,
    latency:u32,
    pages:u32,
    cost:u32,
    typical_us:u32,
    typical_cost:u32,
    count:u32,
    hot:u8,
    slow:u8,
    restored:u8,
    #[cfg(qa)]
    delayed:u32,
}

impl Cost {
    pub(super) fn save(&self,b:&mut [u8]) {
        b[..4].copy_from_slice(&self.typical_us.to_le_bytes());
        b[4..8].copy_from_slice(&self.typical_cost.to_le_bytes());
        b[8..].copy_from_slice(&self.count.min(8).to_le_bytes());
    }
    pub(super) fn load(&mut self,b:&[u8],age:u32) {
        *self=Self::default();
        let read=|n| u32::from_le_bytes(b[n..n+4].try_into().unwrap());
        let (us,cost,count)=(read(0),read(4),read(8));
        if age>=14 || !(1..=1_000_000).contains(&us) || cost>100_000 || !(1..=8).contains(&count) {return;}
        self.count=count>>(age/7);
        self.restored=self.count as u8;
        self.typical_us=us;
        self.typical_cost=cost;
    }
    pub(super) fn busy(&self,now:u64)->bool {self.fresh(now) && (self.slow>=2 || self.hot>=2)}
    pub(super) fn expensive(&self,now:u64)->Option<bool> {
        (self.at!=0 && now.wrapping_sub(self.at)<=5000 && self.count>=4)
            .then_some(self.cost>=20 && self.cost>=self.typical_cost.saturating_mul(2))
    }
    pub(super) fn sample(&mut self, now:u64, disk:Option<(u64,u32)>)->bool {
        let point=disk.and_then(|(ticks,reads)| {
            let (pages,ios)=unsafe{paging()}?;
            Some(Raw{time:now,ticks,reads,pages,ios})
        });
        self.observe(point.unwrap_or_default());
        self.at!=0
    }

    fn observe(&mut self, b:Raw) {
        let a=core::mem::replace(&mut self.prev,b);
        let previous=self.at;
        self.at=0;
        let ms=b.time.saturating_sub(a.time);
        if a.time==0 || !(4000..=9000).contains(&ms) || b.reads<=a.reads ||
            b.ticks<=a.ticks || b.pages<a.pages || b.ios<a.ios {return;}
        let reads=b.reads-a.reads;
        let ios=b.ios-a.ios;
        let pages=b.pages-a.pages;
        if reads<4 || ios>pages || (ios==0 && pages!=0) {return;}
        // DISK_PERFORMANCE ReadTime accumulates 100 ns units.
        let us=(b.ticks-a.ticks)/reads as u64/10;
        if us==0 || us>1_000_000 {return;}
        let cost=(us*ios as u64/ms).min(100_000) as u32;
        self.pages=(pages as u64*1000/ms).min(u32::MAX as u64) as u32;
        self.latency=us as u32;
        self.cost=cost;
        self.at=b.time;
        // Require independent evidence of paging and meaningful aggregate cost.
        // Score before learning. Limit the influence of bursts on both baselines.
        let high=self.count>=4 && ios as u64*1000>=ms*4 && cost>=20 &&
            (cost>=self.typical_cost.saturating_mul(3).max(60) ||
             self.latency>=self.typical_us.saturating_mul(2).max(1000));
        let slow=reads as u64*1000>=ms*4 && self.latency>=10000 &&
            (self.latency>=30000 || (self.count>=4 && self.latency>=self.typical_us.saturating_mul(2)));
        self.slow=if !slow {0} else if previous==a.time {self.slow.saturating_add(1)}else{1};
        self.hot=if !high {0} else if previous==a.time {self.hot.saturating_add(1)} else {1};
        #[cfg(qa)]
        if self.hot>=2 {self.delayed=self.delayed.saturating_add(1);}
        let learn=|old:u32,v:u32| if self.count==0 {v}
            else {(old*7+v.min(old.saturating_mul(4).max(16))+4)/8};
        self.typical_us=learn(self.typical_us,self.latency);
        self.typical_cost=learn(self.typical_cost,cost);
        self.count=self.count.saturating_add(1);
    }

    fn fresh(&self,now:u64)->bool {self.at!=0 && now.wrapping_sub(self.at)<=12000}
    pub(super) fn wait(&self,now:u64)->u64 {
        if self.hot>=2 && self.fresh(now) {(10+self.cost/4).min(60) as u64} else {0}
    }
    pub(super) fn describe(&self,now:u64,t:&mut Text) {
        if self.restored!=0 {
            let _=write!(t,"{}",loc!("Disk profile loaded\n","Disk profili yüklendi\n"));
        }
        if self.fresh(now) {
            let _=local_write!(t,"Volume read {} us (usual {}) | {} pages/s\nPaging estimate {} ms/s | RAM wait +{} s\n","Birim okuma {} µs (olağan {}) | {} sayfa/sn\nSayfalama tahmini {} ms/sn | RAM bekleme +{} sn\n",self.latency,self.typical_us,self.pages,self.cost,self.wait(now));
        } else {
            let _=write!(t,"{}",loc!("Waiting for volume and paging data\n","Disk ve sayfalama verileri bekleniyor\n"));
        }
    }
    #[cfg(qa)]
    pub(super) fn metrics(&self)->[u32;6] {
        [self.count.saturating_sub(self.restored as u32),self.latency,self.typical_us,self.pages,self.cost,self.delayed]
    }
}
#[cfg(bg_probe)]
pub(super) fn tests()->bool {
    let mut c=Cost::default();
    let mut r=Raw{time:1000,..Default::default()};
    c.observe(r);
    let step=|c:&mut Cost,r:&mut Raw,us:u64,ios:u32| {
        r.time+=5000;
        r.reads+=500;
        r.ticks+=us*5000;
        r.pages+=ios*2;
        r.ios+=ios;
        c.observe(*r);
        c.wait(r.time)
    };
    for _ in 0..4 {if step(&mut c,&mut r,200,10)!=0 {return false;}}
    if c.typical_us!=200 || c.pages!=4 || step(&mut c,&mut r,4000,100)!=0 ||
        step(&mut c,&mut r,4000,100)!=30 || c.cost!=80 || c.wait(r.time+12001)!=0 {return false;}
    if step(&mut c,&mut r,5000,0)!=0 {return false;}
    step(&mut c,&mut r,5000,400);
    r.reads=0;
    r.time+=5000;
    c.observe(r);
    if step(&mut c,&mut r,5000,400)!=0 || step(&mut c,&mut r,5000,400)!=60 {return false;}
    let mut bytes=[0;12];
    c.save(&mut bytes);
    let mut loaded=Cost::default();
    loaded.load(&bytes,0);
    if loaded.typical_us!=c.typical_us || loaded.wait(r.time)!=0 || loaded.restored==0 {return false;}
    loaded.load(&bytes,14);
    if loaded.count!=0 {return false;}
    loaded.load(&[255;12],0);
    if loaded.count!=0 {return false;}
    c.observe(Raw::default());
    if c.wait(r.time)!=0 || c.busy(r.time) {return false;}
    c.observe(r);
    step(&mut c,&mut r,30000,0);
    if c.busy(r.time){return false;}
    step(&mut c,&mut r,30000,0);
    if !c.busy(r.time) || c.busy(r.time+12001){return false;}
    step(&mut c,&mut r,200,0);
    !c.busy(r.time)
}
