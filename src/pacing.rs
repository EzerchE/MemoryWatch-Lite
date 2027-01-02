//! Read-only Windows commit accounting. All waits are extra eligibility guards.
use super::*;
#[path="storage.rs"]
mod storage;

#[repr(C)]
struct Perf {
    cb:u32, total:usize, limit:usize, peak:usize, physical:usize, available:usize,
    cache:usize, kernel:usize, paged:usize, nonpaged:usize, page:usize,
    handles:u32, processes:u32, threads:u32,
}
#[repr(C)]
struct FileInfo { cb:u32, reserved:u32, size:usize, used:usize, peak:usize }
type Callback = unsafe extern "system" fn(*mut Files,*const FileInfo,*const u16)->i32;
#[link(name="kernel32",kind="raw-dylib")]
extern "system" {
    fn K32GetPerformanceInfo(p:*mut Perf, n:u32)->i32;
    fn K32EnumPageFilesW(cb:Callback, data:*mut Files)->i32;
}
#[repr(C)]
#[derive(Default)]
struct Files { used:usize, size:usize, invalid:bool }
unsafe extern "system" fn count(out:*mut Files, info:*const FileInfo, _: *const u16)->i32 {
    let f=&mut *out;
    if info.is_null() || (*info).cb<size_of::<FileInfo>() as u32 || (*info).used>(*info).size {
        f.invalid=true;
        return 0;
    }
    f.used=f.used.saturating_add((*info).used);
    f.size=f.size.saturating_add((*info).size);
    1
}
fn files()->Option<(usize,usize)> {
    let mut f=Files::default();
    if unsafe {K32EnumPageFilesW(count,&mut f)}==0 || f.invalid {return None;}
    // Windows x64 uses 4 KiB base pages.
    Some((f.used/256,f.size/256))
}
#[derive(Default)]
pub struct Timing {
    io:storage::Cost,
    sampled:u64,
    reply_at:u64,
    stall_until:u64,
    store:u32,
    latency:u32,
    free:u32,
    percent:u32,
    valid:bool,
}
impl Timing {
    pub fn storage(&mut self,now:u64,disk:Option<(u64,u32)>)->bool {self.io.sample(now,disk)}
    pub fn disk_busy(&self,now:u64)->bool {self.io.busy(now)}
    pub fn paging(&self,now:u64)->Option<bool> {self.io.expensive(now)}
    pub fn save_disk(&self,b:&mut [u8]) {self.io.save(b)}
    pub fn load_disk(&mut self,b:&[u8],age:u32) {self.io.load(b,age)}
    pub fn refresh(&mut self,now:u64,store:Option<u32>) {
        self.sampled=now;
        self.store=store.unwrap_or_default();
        let mut p:Perf=unsafe{zeroed()};
        p.cb=size_of::<Perf>() as u32;
        self.valid=unsafe {K32GetPerformanceInfo(&mut p,p.cb)}!=0 && p.limit!=0
            && p.total<=p.limit && p.page==4096;
        if self.valid {
            self.free=((p.limit-p.total)/256).min(u32::MAX as usize) as u32;
            self.percent=(p.total.saturating_mul(100)/p.limit) as u32;
        }
    }
    pub fn reply(&mut self,now:u64,ms:u64,stall:bool) {
        if ms>450 {return;}
        if stall { self.stall_until=now+30000; }
        let cost=if stall {180} else {ms as u32};
        self.latency=if self.reply_at==0 || now.wrapping_sub(self.reply_at)>15000 {cost}
            else {(self.latency*3+cost+2)/4};
        self.reply_at=now;
    }
    fn fresh(&self,now:u64)->bool {self.sampled!=0 && now.wrapping_sub(self.sampled)<=45000}
    pub fn pause(&self,now:u64)->bool {
        now<self.stall_until || (self.fresh(now) && self.valid && self.percent>=95)
    }
    pub fn delay(&self,now:u64,cpu:bool)->u64 {
        let latency=if now<self.stall_until {60} else if now.wrapping_sub(self.reply_at)<=15000 {
            (self.latency.saturating_sub(24)/2).min(60)
        } else {0};
        let compression=if !cpu && self.fresh(now) {
            (self.store.saturating_sub(50)/5).min(60)
        } else {0};
        let io=if cpu {0} else {self.io.wait(now)};
        ((latency+compression) as u64+io)*1000
    }
    pub fn describe(&self,now:u64,t:&mut Text) {
        if self.valid && self.fresh(now) {
            let _=local_write!(t,"Commit {}% | {} MiB left\n","Taahhüt %{} | {} MiB kaldı\n",self.percent,self.free);
        }
        if let Some((used,total))=files() {
            let _=local_write!(t,"Page file {}/{} MiB | ","Disk belleği {}/{} MiB | ",used,total);
        }
        let _=local_write!(t,"Extra idle time RAM {}s / CPU {}s\n","Ek bekleme RAM {} sn / CPU {} sn\n",self.delay(now,false)/1000,self.delay(now,true)/1000);
        self.io.describe(now,t);
        if self.pause(now) {
            let _=write!(t,"{}",loc!("Learning trials on hold\n","Öğrenme denemeleri beklemede\n"));
        }
    }
    #[cfg(qa)]
    pub fn metrics(&self)->(u32,u32,usize,usize,u64,[u32;6]) {
        let (used,size)=files().unwrap_or((0,0));
        (self.percent,self.free,used,size,self.delay(unsafe{GetTickCount64()},false)/1000,self.io.metrics())
    }
}
#[cfg(bg_probe)]
pub(super) fn tests()->bool {
    if !storage::tests() {return false;}
    let mut t=Timing{sampled:1000,valid:true,percent:94,store:150,..Default::default()};
    if t.pause(1000) || t.delay(1000,false)!=20000 || t.delay(1000,true)!=0 {return false;}
    t.reply(1200,64,false);
    if t.delay(1200,false)!=40000 || t.delay(1200,true)!=20000 {return false;}
    t.percent=95;
    if !t.pause(17000) || t.delay(17000,false)!=20000 || t.pause(47000) {return false;}
    t.reply(50000,180,true);
    if !t.pause(79000) || t.delay(79000,false)!=60000 || t.pause(80000) {return false;}
    t.refresh(90000,None);
    let mut buf=[0;320];
    let mut text=Text{buf:&mut buf,len:0};
    t.describe(90000,&mut text);
    t.delay(90000,false)==0 && text.len>0
}
