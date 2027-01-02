//! Windows x64 process accounting. No system process handle or resident query.
use super::*;
type Query = unsafe extern "system" fn(u32,*mut u8,u32,*mut u32)->i32;
#[link(name="kernel32",kind="raw-dylib")]
extern "system" {
    #[link_name="GetModuleHandleW"]
    fn module(name:usize)->H;
    fn GetProcAddress(h:H, name:*const u8)->usize;
}

#[derive(Default,Copy,Clone)]
struct Raw { born:u64, cpu:u64, pid:u32 }

// Parse only the fixed x64 prefix. Never dereference a returned name pointer.
fn parse(bytes:&[u8]) -> Option<Raw> {
    let mut row = bytes;
    let mut found = None;
    loop {
        let read = |i:usize| Some(u64::from_le_bytes(row.get(i..i+8)?.try_into().ok()?));
        let step = read(0)? as u32 as usize;
        let size = if step==0 {row.len()} else {step};
        if size<256 || size>row.len() || size%8!=0 {return None;}
        if read(56)? as u16 == 36 && read(100)? as u32 == 0 {
            let offset = (read(64)? as usize).checked_sub(row.as_ptr() as usize)?;
            let name = row[..size].get(offset..offset.checked_add(36)?)?;
            if name.chunks_exact(2).zip(b"Memory Compression").all(|(w,b)|w==[*b,0]) {
                let pid = u32::try_from(read(80)?).ok()?;
                let born = read(32)?;
                if pid<=4 || born==0 || found.is_some() {return None;}
                found = Some(Raw {born,pid,cpu:read(40)?.checked_add(read(48)?)?});
            }
        }
        if step==0 {return found;}
        row=&row[step..];
    }
}

fn percent(a:Raw,b:Raw,ms:u64)->Option<u32> {
    if a.born==0 || (a.born,a.pid)!=(b.born,b.pid) || !(15000..=45000).contains(&ms) {
        return None;
    }
    // Tenths of a percent of one logical CPU, using 100 ns CPU time.
    u32::try_from(b.cpu.checked_sub(a.cpu)?/(ms*10)).ok()
}

#[derive(Default)]
pub(crate) struct Meter {
    previous:Raw,
    last:u64,
    next:u64,
    hint:u32,
    extra:u32,
    value:Option<u32>,
    #[cfg(qa)]
    pub reads:u32,
    #[cfg(qa)]
    pub pairs:u32,
    #[cfg(qa)]
    pub peak_kib:usize,
    #[cfg(qa)]
    pub sum:u64,
}
unsafe fn resident() -> Option<usize> {
    let mut m:Mem=zeroed();
    m.cb=size_of::<Mem>() as u32;
    (K32GetProcessMemoryInfo(-1,&mut m,m.cb)!=0 && m.private_ws!=0).then_some(m.private_ws)
}
impl Meter {
    unsafe fn read(&mut self)->Option<Raw> {
        let h=module(tray::wide::<16>("ntdll.dll").as_ptr() as usize);
        if h==0 {return None;}
        let addr=GetProcAddress(h,b"NtQuerySystemInformation\0".as_ptr());
        if addr==0 {return None;}
        let query:Query=core::mem::transmute(addr);
        let mut len=self.hint;
        if len==0 {
            if query(5,core::ptr::null_mut(),0,&mut len) as u32 != 0xc0000004 {return None;}
        }
        // One spare page normally, allow more only after process churn.
        let size=(len as usize + self.extra.max(4096) as usize).next_multiple_of(4096);
        if len<256 || size>768*1024 || resident()?.saturating_add(size)>1984*1024 {
            self.hint=0;
            return None;
        }
        let p=pool_alloc(0,size,0x3000,4);
        if p.is_null() {return None;}
        let status=query(5,p,size as u32,&mut len);
        #[cfg(qa)]
        {self.peak_kib=self.peak_kib.max(resident().unwrap_or(0)/1024);}
        let result=if status==0 && len as usize<=size {
            self.hint=len;
            self.extra=(self.extra/2).max(4096);
            parse(core::slice::from_raw_parts(p,len as usize))
        } else {
            self.hint=0;
            if status as u32==0xc0000004 {self.extra=16384;}
            None
        };
        VirtualFree(p as usize,0,0x8000);
        result
    }
    pub unsafe fn sample(&mut self,now:u64,urgent:bool) {
        if now<self.next && !(urgent && now.saturating_sub(self.last)>=15000) {return;}
        self.next=now+if urgent {15000} else {30000};
        let elapsed=now.saturating_sub(self.last);
        self.last=now;
        self.value=None;
        let Some(raw)=self.read() else {self.previous=Raw::default();return;};
        self.value=percent(self.previous,raw,elapsed);
        self.previous=raw;
        #[cfg(qa)]
        {
            self.reads+=1;
            if let Some(n)=self.value {self.pairs+=1; self.sum+=n as u64;}
        }
    }
    pub fn current(&self,now:u64)->Option<u32> {
        self.value.filter(|_|now.wrapping_sub(self.last)<=45000)
    }
}

#[cfg(history_probe)]
#[inline(never)]
pub(super) fn tests()->bool {
    let mut row=[0u8;304];
    let name=row.as_ptr() as u64+256;
    for (i,v) in [(32,10u64),(48,100),(56,36),(64,name),(80,9)] {
        row[i..i+8].copy_from_slice(&v.to_le_bytes());
    }
    for (i,b) in b"Memory Compression".iter().enumerate(){row[256+2*i]=*b;}
    let Some(a)=parse(&row) else {return false;};
    let b=Raw {cpu:15_000_100,..a};
    if percent(a,b,15000)!=Some(100) || percent(a,a,15000)!=Some(0)
        || percent(b,a,15000).is_some() || percent(a,b,45001).is_some()
        || percent(a,Raw{born:11,..b},15000).is_some() {return false;}
    row[0]=8;
    if parse(&row).is_some() {return false;}
    row[0]=0;
    row[64..72].fill(255);
    parse(&row).is_none() && parse(&row[..72]).is_none()
}
