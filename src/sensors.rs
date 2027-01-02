//! Read-only component telemetry. Values in tenths of Celsius, zero means unknown.
//! Never feed external readings into the automatic thermal guard.
use super::*;
type Temps = [u16; 4];
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleW(name: usize) -> H;
    fn GetProcAddress(h: H, name: *const u8) -> usize;
    fn GetDriveTypeW(path: *const u16) -> u32;
    fn GetFileInformationByHandle(file: H, info: *mut u32) -> i32;
    fn SetFilePointerEx(file: H, pos: i64, new_pos: *mut i64, origin: u32) -> i32;
}

pub fn tagged(name: &[u16], out: &mut Temps, temp: u32) {
    let name = name.split(|&x| x == 0).next().unwrap_or_default();
    let mut leaf = name
        .rsplit(|&x| x == 46 || x == 92)
        .next()
        .unwrap_or_default();
    while matches!(leaf.last(), Some(48..=57)) {
        leaf = &leaf[..leaf.len() - 1];
    }
    let i = if eq(leaf, "CPU") || eq(leaf, "TCPU") || eq(leaf, "CPUZ") {
        0
    } else if eq(leaf, "GPU") || eq(leaf, "TGPU") || eq(leaf, "GPUZ") {
        1
    } else if eq(leaf, "SSD") || eq(leaf, "NVME") {
        2
    } else if eq(leaf, "MB") || eq(leaf, "MBTZ") || eq(leaf, "MOTHERBOARD") {
        3
    } else {
        return;
    };
    out[i] = out[i].max(temp as u16);
}

#[repr(C)]
struct Query {
    handle: u32,
    kind: u32,
    data: *mut u64,
    len: u32,
}
#[inline(never)]
unsafe fn graphics() -> u16 {
    let m = GetModuleHandleW(tray::wide::<16>("gdi32.dll").as_ptr() as usize);
    if m == 0 {
        return 0;
    }
    let a = GetProcAddress(m, b"D3DKMTEnumAdapters\0".as_ptr());
    let b = GetProcAddress(m, b"D3DKMTQueryAdapterInfo\0".as_ptr());
    let c = GetProcAddress(m, b"D3DKMTCloseAdapter\0".as_ptr());
    if a == 0 || b == 0 || c == 0 {
        return 0;
    }
    let enumerate: unsafe extern "system" fn(*mut u32) -> i32 = core::mem::transmute(a);
    let query: unsafe extern "system" fn(*mut Query) -> i32 = core::mem::transmute(b);
    let close: unsafe extern "system" fn(*const u32) -> i32 = core::mem::transmute(c);
    // D3DKMT_ENUMADAPTERS, 16 D3DKMT_ADAPTERINFO records.
    let mut adapters = [0u32; 81];
    if enumerate(adapters.as_mut_ptr()) != 0 {
        return 0;
    }
    let mut high = 0;
    for row in adapters[1..].chunks_exact(5).take(adapters[0] as usize) {
        let mut perf = [0u64; 8];
        let mut q = Query {
            handle: row[0],
            kind: 62,
            data: perf.as_mut_ptr(),
            len: 64,
        };
        let status = query(&mut q);
        close(&row[0]);
        let temp = perf[7] as u32;
        if status == 0 && (10..=1300).contains(&temp) {
            high = high.max(temp)
        }
    }
    high as u16
}

// IOCTL_STORAGE_QUERY_PROPERTY on the OS volume only, no raw disk access.
unsafe fn property<'a>(h: H, input: &[u32], buf: &'a mut [u64; 128]) -> Option<&'a [u8]> {
    let mut n = 0;
    if signals::DeviceIoControl(
        h,
        0x2d1400,
        input.as_ptr() as H,
        (input.len() * 4) as u32,
        buf.as_mut_ptr(),
        1024,
        &mut n,
        0,
    ) == 0
        || n > 1024
    {
        return None;
    }
    Some(core::slice::from_raw_parts(buf.as_ptr().cast(), n as usize))
}
fn word(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}
fn smart(b: &[u8]) -> Option<u16> {
    // STORAGE_PROTOCOL_DATA_DESCRIPTOR + NVMe SMART/Health log page 02h.
    if word(b, 0)? != 48
        || word(b, 4)? != 48
        || word(b, 8)? != 3
        || word(b, 12)? != 2
        || word(b, 16)? != 2
    {
        return None;
    }
    let offset = word(b, 24)? as usize;
    let size = word(b, 28)? as usize;
    if offset < 40 || size < 512 || 8 + offset + size > b.len() {
        return None;
    }
    let kelvin = u16::from_le_bytes([b[offset + 9], b[offset + 10]]);
    (274..=403).contains(&kelvin).then(|| (kelvin - 273) * 10)
}
fn descriptor(b: &[u8]) -> Option<u16> {
    let count = u16::from_le_bytes(b.get(12..14)?.try_into().ok()?) as usize;
    let n = word(b, 4)? as usize;
    if n > b.len() || n < 24 + 16 * count {
        return None;
    }
    b[24..24 + 16 * count]
        .chunks_exact(16)
        .map(|r| u16::from_le_bytes([r[2], r[3]]))
        .filter(|v| (1..=130).contains(v))
        .max()
        .map(|v| v * 10)
}
#[inline(never)]
unsafe fn disk(h: H) -> Option<u16> {
    let mut buf = [0u64; 128];
    let nvme = word(property(h, &[0, 0, 0], &mut buf)?, 28)? == 17;
    if !nvme && *property(h, &[7, 0, 0], &mut buf)?.get(8)? != 0 {
        return None;
    }
    if nvme {
        // Try the device and then its adapter. Both are read-only SMART queries.
        for kind in [50,49]{
            if let Some(t)=property(h,&[kind,0,3,2,2,0,40,512,0,0,0,0],&mut buf).and_then(smart){
                return Some(t)
            }
        }
    }
    descriptor(property(h, &[52, 0, 0], &mut buf)?)
}
#[inline(never)]
unsafe fn storage() -> u16 {
    let mut dir = [0u16; 260];
    if !(3..260).contains(&signals::GetWindowsDirectoryW(dir.as_mut_ptr(), 260)) || dir[1] != 58 {
        return 0;
    }
    let mut path = tray::wide::<8>(r"\\.\C:");
    path[4] = dir[0];
    let h = CreateFileW(path.as_ptr(), 0, 3, 0, 3, 0, 0);
    if h == -1 {
        return 0;
    }
    let t = disk(h).unwrap_or(0);
    CloseHandle(h);
    t
}

fn category(id: &[u8]) -> Option<usize> {
    let mut parts = id.rsplit(|&x| x == 47);
    let index = parts.next()?;
    if index.is_empty() || !index.iter().all(u8::is_ascii_digit) || parts.next()? != b"temperature"
    {
        return None;
    }
    match id.strip_prefix(b"/")?.split(|&x| x == 47).next()? {
        b"intelcpu" | b"amdcpu" => Some(0),
        b"gpu-intel-integrated" | b"gpu-intel-discrete" | b"gpu-nvidia" | b"gpu-amd" => Some(1),
        b"nvme" | b"ssd" => Some(2),
        b"lpc" | b"motherboard" => Some(3),
        _ => None,
    }
}
fn decimal(b: &[u8]) -> Option<u16> {
    let mut p = b.split(|&x| x == 46);
    let whole = p.next()?;
    if !(1..=3).contains(&whole.len()) || !whole.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut t = whole.iter().fold(0u16, |n, x| n * 10 + (x - 48) as u16) * 10;
    if let Some(f) = p.next() {
        if !f.iter().all(u8::is_ascii_digit) || p.next().is_some() {
            return None;
        }
        t += (*f.first()? - 48) as u16;
    }
    (10..=1300).contains(&t).then_some(t)
}
fn csv(head: &[u8], tail: &[u8], clock: &[u16; 8]) -> Option<Temps> {
    let line = |s: &u8| *s == 10;
    let header = &head[..head.iter().position(line)?];
    let header = header.strip_suffix(b"\r").unwrap_or(header);
    let mut rev = tail.rsplit(line);
    if !rev.next()?.is_empty() {
        return None;
    }
    let row = rev.next()?;
    rev.next()?; // require complete last record
    let mut fields = row.strip_suffix(b"\r").unwrap_or(row).split(|&x| x == 44);
    let ts = fields.next()?;
    // InvariantCulture "G" local timestamp, validate both file and row age.
    if ts.len() != 19 {
        return None;
    }
    let num = |i: usize, n: usize| {
        ts[i..i + n].iter().try_fold(0u32, |v, x| {
            x.is_ascii_digit().then(|| v * 10 + (x - 48) as u32)
        })
    };
    if num(0, 2)? != clock[1] as u32
        || num(3, 2)? != clock[3] as u32
        || num(6, 4)? != clock[0] as u32
    {
        return None;
    }
    let h = num(11, 2)?;
    let m = num(14, 2)?;
    let s = num(17, 2)?;
    let now = clock[4] as u32 * 3600 + clock[5] as u32 * 60 + clock[6] as u32;
    if h > 23 || m > 59 || s > 59 || now.checked_sub(h * 3600 + m * 60 + s)? > 60 {
        return None;
    }
    let mut result = [0u16; 4];
    for id in header.strip_prefix(b",")?.split(|&x| x == 44) {
        let val = fields.next()?;
        if let Some(i) = category(id) {
            result[i] = result[i].max(decimal(val).unwrap_or(0))
        }
    }
    fields.next().is_none().then_some(result)
}
unsafe fn read(h: H, buf: &mut [u8]) -> Option<()> {
    let mut n = 0;
    (ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut n, 0) != 0 && n as usize == buf.len())
        .then_some(())
}
unsafe fn log_data(h: H, time: &[u16; 8]) -> Option<Temps> {
    let mut info = [0u32; 13];
    if GetFileInformationByHandle(h, info.as_mut_ptr()) == 0 || info[0] & 0x410 != 0 {
        return None;
    }
    let modified = ((info[6] as u64) << 32 | info[5] as u64) / 10000;
    if utc_ms().checked_sub(modified)? > 60000 {
        return None;
    }
    let mut len = 0;
    if GetFileSizeEx(h, &mut len) == 0 || len <= 0 {
        return None;
    }
    const N: usize = 16384;
    let size = (len as usize).min(2 * N);
    let ptr = pool_alloc(0, size, 0x3000, 4);
    if ptr.is_null() {
        return None;
    }
    let buf = core::slice::from_raw_parts_mut(ptr, size);
    let result = (|| {
        if len as usize <= size {
            read(h, buf)?;
            csv(buf, buf, time)
        } else {
            let (head, tail) = buf.split_at_mut(N);
            read(h, head)?;
            if SetFilePointerEx(h, len - N as i64, core::ptr::null_mut(), 0) == 0 {
                return None;
            }
            read(h, tail)?;
            csv(head, tail, time)
        }
    })();
    VirtualFree(ptr as usize, 0, 0x8000);
    result
}
#[inline(never)]
unsafe fn external(pid: u32) -> Option<Temps> {
    let p = OpenProcess(0x1000, 0, pid);
    if p == 0 {
        return None;
    }
    let mut path = [0u16; 512];
    let mut len = 512;
    let ok = QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut len);
    CloseHandle(p);
    if ok == 0
        || len > 512
        || path[1] != 58
        || path[2] != 92
        || GetDriveTypeW([path[0], 58, 92, 0].as_ptr()) != 3
    {
        return None;
    }
    let base = path[..len as usize].iter().rposition(|&x| x == 92)? + 1;
    if !eq(&path[base..len as usize], "LibreHardwareMonitor.exe") || base + 64 > 512 {
        return None;
    }
    let mut time = [0u16; 8];
    GetLocalTime(time.as_mut_ptr());
    let mut t = Text {
        buf: &mut [0; 64],
        len: 0,
    };
    write!(
        t,
        "LibreHardwareMonitorLog-{:04}-{:02}-{:02}.csv",
        time[0], time[1], time[3]
    )
    .ok()?;
    for (dst, src) in path[base..].iter_mut().zip(t.buf.iter()) {
        *dst = *src as u16
    }
    let h = CreateFileW(path.as_ptr(), 0x80000000, 7, 0, 3, 0x00200000, 0);
    if h == -1 {
        return None;
    }
    let data = log_data(h, &time);
    CloseHandle(h);
    data
}

#[derive(Default)]
pub struct Devices {
    pub zones: Temps,
    pub values: Temps,
    sources: [u8; 4],
    direct: Temps,
    extra: Temps,
    shared: Temps,
    pub shared_samples:u32,
    pid: u32,
    next: [u64; 6],
    gpuz:u16,
    core:u16,
    last: u64,
}
impl Devices {
    pub unsafe fn refresh(&mut self, now: u64, pid: u32) {
        self.last = now;
        for i in 0..2 {
            if now >= self.next[i] {
                let v = if i == 0 { graphics() } else { storage() };
                self.direct[i + 1] = v;
                self.next[i] = now + if v == 0 { 300000 } else { 60000 };
            }
        }
        if now >= self.next[3] {
            self.shared=hwinfo::sample().unwrap_or_default();
            let live=self.shared!=[0;4];
            self.shared_samples+=live as u32;
            self.next[3]=now+if live {15000} else {60000};
        }
        if now>=self.next[5] {
            self.gpuz=hwinfo::gpu_z();
            self.next[5]=now+if self.gpuz==0 {60000}else{15000};
        }
        if now>=self.next[4] {
            self.core=hwinfo::core_temp();
            self.next[4]=now+if self.core==0 {60000}else{15000};
        }
        if self.pid != pid || now >= self.next[2] {
            self.pid = pid;
            self.extra = if pid == 0 {
                [0; 4]
            } else {
                external(pid).unwrap_or_default()
            };
            self.next[2] = now + 60000;
        }
        for i in 0..4 {
            self.values[i] = self.zones[i];
            self.sources[i] = 0;
            for (s, v) in [(1, self.direct[i]), (3, self.shared[i]), (2, self.extra[i])] {
                if v > self.values[i] {
                    self.values[i] = v;
                    self.sources[i] = s
                }
            }
        }
        if self.gpuz>self.values[1]{self.values[1]=self.gpuz;self.sources[1]=5;}
        if self.core>self.values[0]{self.values[0]=self.core;self.sources[0]=4;}
    }
    pub fn fallback(&self,now:u64)->Option<(usize,u16)>{
        if now.saturating_sub(self.last)>90000{return None}
        [0,1,3,2].into_iter().find(|&i|self.values[i]!=0).map(|i|(i,self.values[i]))
    }
    pub fn describe(&self, t: &mut Text, now: u64) {
        for (i, name) in ["CPU", "GPU", "SSD", loc!("Board/IO", "Anakart/IO")]
            .iter()
            .enumerate()
        {
            let _ = write!(t, "{} ", name);
            let v = self.values[i];
            if v == 0 || now.saturating_sub(self.last) > 90000 {
                let _ = write!(t, "— ");
            } else {
                let src = match self.sources[i] {
                    5 => "GPU-Z",
                    4 => "Core Temp",
                    3 => "HWiNFO",
                    2 => "LHM",
                    1 => "Win",
                    _ => loc!("zone", "bölge"),
                };
                let _ = write!(t, "{}.{}°C ({}) ", v / 10, v % 10, src);
            }
        }
        let _ = writeln!(t);
        if self.values[0]==0 {
            let _=local_write!(t,"CPU unavailable. Check Core Temp or HWiNFO shared memory.\n","CPU verisi yok. Core Temp veya HWiNFO bellek paylaşımını kontrol edin.\n");
        }
    }
}

#[cfg(stall_probe)]
pub fn tests() -> bool {
    let header=b",/intelcpu/0/temperature/0,/amdcpu/0/temperature/2,/gpu-amd/0/temperature/0,/nvme/0/temperature/2,/lpc/it/0/temperature/0,/intelcpu/0/load/0\r\n";
    let tail = b"Time,...\r\n01/02/2027 03:04:05,40,55.25,42,37,60,99\r\n";
    let clock = [2027, 1, 0, 2, 3, 4, 7, 0];
    let mut z = [0; 4];
    tagged(&tray::wide::<16>(r"\_TZ.TZ01"), &mut z, 600);
    tagged(&tray::wide::<16>(r"\_TZ.CPU0"), &mut z, 440);
    let mut b = [0u8; 40];
    b[4] = 40;
    b[12] = 1;
    b[26] = 42;
    let mut d=Devices::default();
    d.last=100;
    if d.fallback(100).is_some(){return false}
    d.values=[0,0,460,0];
    if d.fallback(101)!=Some((2,460)){return false}
    d.values=[630,520,460,0];
    d.fallback(102)==Some((0,630)) && d.fallback(90101).is_none() &&
    z == [440, 0, 0, 0]
        && descriptor(&b) == Some(420)
        && descriptor(&b[..39]).is_none()
        && smart(&b).is_none()
        && csv(header, tail, &clock) == Some([552, 420, 370, 600])
        && csv(header, &tail[..tail.len() - 1], &clock).is_none()
        && csv(header, tail, &[2027, 1, 0, 2, 3, 6, 0, 0]).is_none()
        && decimal(b"NaN").is_none()
        && decimal(b"131").is_none()
}
