//! Compare completed normal-priority windows with actual, restored memory trials.
//! Only the gate at the existing application boundary can choose a holdout.
use super::*;
const DAY:u32=1440;
fn minute()->u32 {(utc_ms()/60000) as u32}

#[derive(Default,Copy,Clone,PartialEq,Eq)]
struct Key { app:u8, power:u8, token:[u8;16] }
impl Key {
    fn new(i:usize,token:[u8;16],power:u8)->Self {
        Self{app:i.min(COUNT) as u8,power,token}
    }
    fn valid(self)->bool {
        matches!(self.power,1|2) && self.app<=COUNT as u8 &&
            (self.app==COUNT as u8)==(self.token!=[0;16])
    }
}
#[derive(Default,Copy,Clone)]
struct Sample {
    delay:u16, // seconds from the end of the window to foreground
    mib:u16, free:u16, reply:u16, faults:u16, read:u16, // KiB read
    probe:u16, // ms from foreground to the reply probe
    paging:u8, // cost class at the comparison boundary
}
impl Sample {
    fn valid(self)->bool {
        (1..=1800).contains(&self.delay) && self.mib>0 && self.reply<=450 &&
            self.probe<=5000 && self.paging<=1
    }
    fn matches(self,b:Self)->bool {
        self.valid() && b.valid() && self.paging==b.paging &&
        self.delay.abs_diff(b.delay)<=self.delay.min(b.delay)/4 &&
        self.mib.abs_diff(b.mib)<=self.mib.min(b.mib)/4 &&
        self.free.abs_diff(b.free)<=128 && self.probe.abs_diff(b.probe)<=1000
    }
    // 1 = faster return without significant extra I/O. 2 = neutral, 3 = regression.
    fn result(self,kept:Self)->u8 {
        if !self.matches(kept) {return 0;}
        if kept.reply>=self.reply+16 {return 3;}
        if self.reply>=kept.reply+16 && kept.read<=self.read.saturating_add(256)
            && kept.faults<=self.faults.saturating_add(64) {return 1;}
        2
    }
}

#[derive(Default,Copy,Clone)]
struct Row { key:Key, at:u32, base:Sample, wins:u8, result:u8, kept:u16 }
impl Row {
    fn live(self,now:u32)->bool {
        self.key.valid() && self.at!=0 && now.wrapping_sub(self.at)<14*DAY &&
            self.base.valid() && self.wins<=2 && self.result<=3 && self.kept<=450
    }
    fn blocked(self,now:u32)->bool {
        self.live(now) && self.result==1 && now-self.at<if self.wins>=2 {7*DAY} else {DAY}
    }
    fn encode(self,b:&mut [u8]) {
        b.fill(0);
        b[..16].copy_from_slice(&self.key.token);
        b[16..20].copy_from_slice(&self.at.to_le_bytes());
        b[20..25].copy_from_slice(&[self.key.app,self.key.power,self.wins,self.result,self.base.paging]);
        let a=self.base;
        for (p,v) in b[25..].chunks_exact_mut(2).zip([a.delay,a.mib,a.free,a.reply,a.faults,a.read,a.probe,self.kept]) {
            p.copy_from_slice(&v.to_le_bytes());
        }
    }
    fn decode(b:&[u8])->Self {
        let n=|i|u16::from_le_bytes([b[i],b[i+1]]);
        Self{key:Key{app:b[20],power:b[21],token:b[..16].try_into().unwrap()},
            at:u32::from_le_bytes(b[16..20].try_into().unwrap()),wins:b[22],result:b[23],kept:n(39),
            base:Sample{paging:b[24],delay:n(25),mib:n(27),free:n(29),reply:n(31),
                faults:n(33),read:n(35),probe:n(37)}}
    }
}

#[derive(Default,Copy,Clone)]
struct Pending {
    owner:Seen, key:Key, slot:usize, at:u64, returned:u64,
    reads:u64, faults:u32, sample:Sample, keep:bool,
}
unsafe fn counters(h:H)->Option<(u64,u32)> {
    let mut m:Mem=zeroed();
    m.cb=size_of::<Mem>() as u32;
    let mut io=[0u64;6];
    if K32GetProcessMemoryInfo(h,&mut m,m.cb)==0 || GetProcessIoCounters(h,io.as_mut_ptr())==0 {return None;}
    Some((io[3],m.faults))
}

#[derive(Default)]
pub struct Comparisons {
    rows:[Row;4], pending:Pending,
    pub pairs:u32, pub skipped:u32,
}
impl Comparisons {
    #[cfg(history_probe)]
    pub fn fixture(&mut self,seed:bool)->bool {
        let key=Key::new(1,[0;16],2);
        let s=Sample{delay:100,mib:50,free:300,reply:70,probe:900,..Default::default()};
        if seed {
            self.learn(key,s,false,minute());
            self.learn(key,Sample{reply:12,..s},true,minute());
        }
        self.policy(1,[0;16],2)==(true,false)
    }
    pub fn save(&self,data:&mut [u8]) {
        for (row,b) in self.rows.iter().zip(data.chunks_exact_mut(41)) {row.encode(b);}
    }
    pub fn load(&mut self,data:&[u8]) {
        *self=Self::default();
        let now=minute();
        for (row,b) in self.rows.iter_mut().zip(data.chunks_exact(41)) {
            let r=Row::decode(b);
            if r.live(now) {*row=r;}
        }
    }
    fn find(&self,key:Key,now:u32)->Option<usize> {
        self.rows.iter().position(|r|r.key==key && r.live(now))
    }
    pub(super) fn policy(&self,i:usize,token:[u8;16],power:u8)->(bool,bool) {
        let now=minute();
        let Some(j)=self.find(Key::new(i,token,power),now) else {return (false,false);};
        let r=self.rows[j];
        (r.blocked(now),r.result==0)
    }
    pub(super) fn cancel(&mut self) {self.pending=Pending::default();}
    pub(super) fn back(&mut self,s:Seen) {
        let p=&mut self.pending;
        if p.at==0 || p.returned!=0 || p.owner.id!=s.id {return;}
        if p.owner.born!=s.born || p.owner.window!=s.window {self.cancel();return;}
        p.returned=s.at;
    }
    fn learn(&mut self,key:Key,s:Sample,keep:bool,now:u32)->bool {
        if !key.valid() || !s.valid() {return false;}
        let index=self.find(key,now);
        if keep {
            let Some(i)=index else {return false;};
            let r=&mut self.rows[i];
            if r.result!=0 {return false;}
            let result=r.base.result(s);
            if result==0 {
                self.skipped=self.skipped.saturating_add(1);
                *r=Row::default();
            } else {
                self.pairs=self.pairs.saturating_add(1);
                r.wins=if result==1 {(r.wins+1).min(2)} else {0};
                r.result=result;
                r.kept=s.reply;
                r.at=now;
            }
            return true;
        }
        let i=index.or_else(||self.rows.iter().position(|r|!r.live(now)))
            .or_else(||(0..4).filter(|&i|!self.rows[i].blocked(now)).min_by_key(|&i|self.rows[i].at));
        let Some(i)=i else {return false;};
        let wins=if index.is_some(){self.rows[i].wins}else{0};
        self.rows[i]=Row{key,at:now,base:s,wins,..Default::default()};
        true
    }
    pub fn describe(&self,t:&mut Text) {
        let now=minute();
        if let Some(r)=self.rows.iter().filter(|r|r.live(now) && r.result!=0).max_by_key(|r|r.at) {
            let name=APPS.get(r.key.app as usize).map(|x|x.1).unwrap_or(loc!("Discovered app","Keşfedilen uygulama"));
            let action=if r.blocked(now) {loc!("Keep priority","Öncelik korunuyor")}
                else {loc!("Monitoring","İzleniyor")};
            let _=local_write!(t,"{} | Reply kept {} vs reduced {} ms | {}\n","{} | Yanıt korunduğunda {} / düşürüldüğünde {} ms | {}\n",name,r.kept,r.base.reply,action);
        } else {
            let _=write!(t,"{}",loc!("Waiting for comparable RAM returns\n","Benzer RAM dönüşleri bekleniyor\n"));
        }
    }
}

impl Target {
    pub(super) unsafe fn capture_return(&mut self,now:u64,app:Seen) {
        let l=&self.lease;
        let Some((reads,faults))=counters(l.handle) else {return;};
        let m=performance::read();
        if m.total==0 || m.power!=l.power || !app.minimized() {return;}
        let Some(paging)=self.timing.paging(now) else {return;};
        let Ok(mib)=u16::try_from(l.pair_mib) else {return;};
        self.comparison.pending=Pending{owner:app,slot:self.slot,at:now,
            key:Key::new(self.slot,l.token,l.power),reads,faults,keep:l.keep,
            sample:Sample{free:m.available.min(65535) as u16,mib,paging:paging as u8,..Default::default()},
            ..Default::default()};
    }
    pub unsafe fn compare_reply(&mut self,w:H,id:u32,at:u64,ms:u64,stall:bool)->bool {
        let p=self.comparison.pending;
        if p.at==0 || p.returned==0 {return false;}
        self.comparison.cancel();
        if !self.accepts(p.slot) || self.lease.failed || p.owner.window!=w || p.owner.id!=id ||
            at.wrapping_sub(p.returned)>5000 || p.returned.wrapping_sub(p.at)>1_800_000 ||
            GetForegroundWindow()!=w || pid(w)!=id || ms>450 || stall {return false;}
        let h=OpenProcess(0x1400,0,id);
        if h==0 {return false;}
        let data=counters(h);
        let valid=self.check_id(h,p.slot,id)==Some(p.owner.born) && priority(h)==Some(5);
        CloseHandle(h);
        let Some((reads,faults))=data else {return false;};
        if !valid || performance::read().power!=p.key.power {return false;}
        let mut s=p.sample;
        s.delay=((p.returned-p.at)/1000) as u16;
        s.probe=(at-p.returned) as u16;
        s.reply=ms as u16;
        let Ok(kib)=u16::try_from(reads.wrapping_sub(p.reads)/1024) else {return false;};
        let Ok(faults)=u16::try_from(faults.wrapping_sub(p.faults)) else {return false;};
        s.read=kib;
        s.faults=faults;
        self.comparison.learn(p.key,s,p.keep,minute())
    }
}

#[cfg(any(bg_probe,history_probe))]
pub(super) fn tests()->bool {
    let mut c=Comparisons::default();
    let key=Key::new(1,[0;16],2);
    let base=Sample{delay:100,mib:110,free:300,reply:60,faults:100,read:400,probe:900,paging:1};
    let fast=Sample{reply:20,..base};
    let now=minute();
    if c.learn(key,fast,true,now) || !c.learn(key,base,false,now)
        || c.learn(Key{power:1,..key},fast,true,now) || c.learn(Key{app:2,..key},fast,true,now)
        || !c.learn(key,fast,true,now) || c.pairs!=1 || !c.rows[0].blocked(now)
        || c.rows[0].blocked(now+DAY) || c.learn(key,fast,true,now) {return false;}
    let mut b=[0;164];
    c.save(&mut b);
    c.load(&b);
    if c.policy(1,[0;16],2)!=(true,false) || c.policy(1,[0;16],1)!=(false,false) {return false;}
    c.learn(key,base,false,now+DAY);
    c.learn(key,fast,true,now+DAY);
    if !c.rows[0].blocked(now+7*DAY) || c.rows[0].blocked(now+8*DAY) {return false;}
    for bad in [Sample{free:600,..fast},Sample{delay:200,..fast},Sample{paging:0,..fast},
        Sample{mib:60,..fast},Sample{probe:2200,..fast}] {
        if base.result(bad)!=0 {return false;}
    }
    if base.result(Sample{read:800,..fast})!=2 || base.result(Sample{faults:200,..fast})!=2 ||
        fast.result(base)!=3 || base.result(base)!=2 {return false;}
    c.learn(key,base,false,now+8*DAY);
    c.learn(key,Sample{delay:200,..fast},true,now+8*DAY);
    c.skipped==1 && !c.rows[0].live(now+8*DAY)
}
