//! Optional HWiNFO SM2 v1/v2. Do not hold Rust references into a live producer's memory.
use super::*;
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn OpenFileMappingW(access: u32, inherit: i32, name: *const u16) -> H;
    fn MapViewOfFile(h: H, access: u32, hi: u32, lo: u32, bytes: usize) -> *const u8;
    fn UnmapViewOfFile(p: *const u8) -> i32;
}

struct View(*const u8, usize);
impl View {
    fn read<const N: usize>(&self, offset: usize) -> Option<[u8; N]> {
        if offset.checked_add(N)? > self.1 {
            return None;
        }
        let mut b = [0; N];
        for (i, v) in b.iter_mut().enumerate() {
            *v = unsafe { self.0.add(offset + i).read_volatile() };
        }
        Some(b)
    }
    fn word(&self, i: usize) -> Option<usize> {
        Some(u32::from_le_bytes(self.read(i)?) as usize)
    }
}
#[derive(PartialEq)]
struct Layout {
    stamp: u64,
    sensors: usize,
    width: usize,
    count: usize,
    readings: usize,
    stride: usize,
    rows: usize,
    end: usize,
}
impl Layout {
    fn parse(v: &View, now: u64) -> Option<Self> {
        let sig = v.read::<4>(0)?;
        if (&sig != b"SiWH" && &sig != b"HWiS") || !matches!(v.word(4)?, 1 | 2) {
            return None;
        }
        let stamp = u64::from_le_bytes(v.read(12)?);
        if now.checked_sub(stamp)? > 30 {
            return None;
        }
        let (sensors, width, count) = (v.word(20)?, v.word(24)?, v.word(28)?);
        let (readings, stride, rows) = (v.word(32)?, v.word(36)?, v.word(40)?);
        if sensors < 44
            || width < 264
            || stride < 316
            || count > 512
            || rows > 4096
            || readings < sensors + width * count
        {
            return None;
        }
        let end = readings + stride * rows;
        if end > 4 * 1024 * 1024 {
            return None;
        }
        Some(Self {
            stamp,
            sensors,
            width,
            count,
            readings,
            stride,
            rows,
            end,
        })
    }
    fn temps(&self, v: &View, now: u64) -> Option<[u16; 4]> {
        if v.1 < self.end || Self::parse(v, now)? != *self {
            return None;
        }
        let mut t = [0; 4];
        for i in 0..self.rows {
            let r = self.readings + self.stride * i;
            if v.word(r)? != 1 {
                continue;
            }
            let index = v.word(r + 4)?;
            if index >= self.count {
                return None;
            }
            let unit = v.read::<4>(r + 268)?;
            let raw = f64::from_le_bytes(v.read(r + 284)?);
            let val = match &unit {
                b"C\0\0\0" | b"\xc2\xb0C\0" | [176, 67, 0, _] => raw,
                b"F\0\0\0" | b"\xc2\xb0F\0" | [176, 70, 0, _] => (raw - 32.0) / 1.8,
                _ => continue,
            };
            if !(1.0..=130.0).contains(&val) {
                continue;
            }
            let sensor = v.read::<128>(self.sensors + index * self.width + 8)?;
            let label = v.read::<128>(r + 12)?;
            if let Some(k) = class(&sensor, &label) {
                t[k] = t[k].max((val * 10.0 + 0.5) as u16);
            }
        }
        (Self::parse(v, now)? == *self).then_some(t)
    }
}
fn class(sensor: &[u8], label: &[u8]) -> Option<usize> {
    let s = sensor.split(|&x| x == 0).next()?;
    let l = label.split(|&x| x == 0).next()?;
    let starts = |a: &[u8], b: &[u8]| a.get(..b.len()).is_some_and(|x| x.eq_ignore_ascii_case(b));
    // Token-based matching informed by latence-labs/win-hw-sensors.
    // Keep user-defined labels out of automatic classification.
    let token = |word: &[u8]| {
        s.split(|c| !c.is_ascii_alphanumeric())
            .any(|x| x.eq_ignore_ascii_case(word))
    };
    if token(b"GPU")
        || token(b"GeForce")
        || token(b"Radeon")
        || (token(b"Intel") && token(b"Arc"))
        || starts(l, b"GPU ")
    {
        return Some(1);
    }
    if starts(l, b"Motherboard") || starts(l, b"Mainboard") {
        return Some(3);
    }
    if token(b"CPU")
        || starts(l, b"Tctl/Tdie")
        || starts(l, b"CPU ")
        || l.eq_ignore_ascii_case(b"CPU")
    {
        return Some(0);
    }
    if starts(s, b"NVMe")
        || starts(s, b"SSD ")
        || starts(s, b"S.M.A.R.T.")
            && (s.windows(4).any(|x| x.eq_ignore_ascii_case(b"nvme"))
                || s.windows(3).any(|x| x.eq_ignore_ascii_case(b"ssd")))
    {
        return Some(2);
    }
    None
}

unsafe fn mapped(h: H, now: u64) -> Option<[u16; 4]> {
    let p = MapViewOfFile(h, 4, 0, 0, 44);
    if p.is_null() {
        return None;
    }
    let layout = Layout::parse(&View(p, 44), now);
    UnmapViewOfFile(p);
    let layout = layout?;
    let p = MapViewOfFile(h, 4, 0, 0, layout.end);
    if p.is_null() {
        return None;
    }
    let result = layout.temps(&View(p, layout.end), now);
    UnmapViewOfFile(p);
    result
}
pub unsafe fn sample() -> Option<[u16; 4]> {
    let name = tray::wide::<32>(r"Global\HWiNFO_SENS_SM2");
    #[cfg(qa)]
    let name = {
        let mut flag = [0u16; 2];
        if setup::GetEnvironmentVariableW(
            tray::wide::<16>("MWL_SM_TEST").as_ptr(),
            flag.as_mut_ptr(),
            2,
        ) == 1
            && flag[0] == 49
        {
            tray::wide::<32>(r"Local\MemoryWatchLite-QA-SM2")
        } else {
            name
        }
    };
    let h = OpenFileMappingW(4, 0, name.as_ptr());
    if h == 0 {
        return None;
    }
    let t = mapped(h, (utc_ms() / 1000).saturating_sub(11644473600));
    CloseHandle(h);
    t
}

// GPU-Z v1 packed ABI. The first 128 key/value pairs are not sensor records.
// Layout reference: https://github.com/rigaya/NVEnc/blob/master/NVEncCore/gpuz_info.h
const GPU_BASE: usize = 12 + 128 * 1024;
const GPU_LEN: usize = GPU_BASE + 128 * 540;
fn gpu_data(v: &View, now: u32) -> Option<u16> {
    let stamp = v.word(8)? as u32;
    if v.word(0)? != 1 || v.word(4)? != 0 || stamp == 0 || now.wrapping_sub(stamp) > 30000 {
        return None;
    }
    let mut high = 0;
    for i in 0..128 {
        let off = GPU_BASE + i * 540;
        let unit = v.read::<6>(off + 512)?;
        let degree = if unit[..2] == [176, 0] { 2 } else { 0 };
        if unit[degree + 1..degree + 4] != [0, 0, 0] || !matches!(unit[degree], 67 | 70) {
            continue;
        }
        let name = v.read::<8>(off)?;
        if &name != b"G\0P\0U\0 \0" {
            continue;
        }
        let raw = f64::from_le_bytes(v.read(off + 532)?);
        let c = if unit[degree] == 70 {
            (raw - 32.0) / 1.8
        } else {
            raw
        };
        if (1.0..=130.0).contains(&c) {
            high = high.max((c * 10.0 + 0.5) as u16)
        }
    }
    (high > 0 && v.word(4)? == 0 && v.word(8)? as u32 == stamp).then_some(high)
}
pub unsafe fn gpu_z() -> u16 {
    let name = tray::wide::<32>("GPUZShMem");
    #[cfg(qa)]
    let name = {
        let mut flag = [0u16; 2];
        if setup::GetEnvironmentVariableW(
            tray::wide::<16>("MWL_CORE_TEST").as_ptr(),
            flag.as_mut_ptr(),
            2,
        ) == 1
            && flag[0] == 49
        {
            tray::wide::<32>(r"Local\MemoryWatchLite-QA-GPU")
        } else {
            name
        }
    };
    let h = OpenFileMappingW(4, 0, name.as_ptr());
    if h == 0 {
        return 0;
    }
    let ptr = MapViewOfFile(h, 4, 0, 0, GPU_LEN);
    let result = if ptr.is_null() {
        0
    } else {
        let t = gpu_data(&View(ptr, GPU_LEN), GetTickCount64() as u32).unwrap_or_default();
        UnmapViewOfFile(ptr);
        t
    };
    CloseHandle(h);
    result
}
// CoreTempSharedDataEx prefix, https://www.alcpu.com/CoreTemp/developers.html
// No producer timestamp. Display only while the local mapping can be read.
fn cores(v: &View) -> Option<u16> {
    let count = v.word(1536)?;
    let packages = v.word(1540)?;
    let n = count.checked_mul(packages)?;
    let flags = v.read::<2>(2684)?;
    if !(1..=256).contains(&n) || packages > 128 || flags[0] > 1 || flags[1] != 0 {
        return None;
    }
    let mut peak = 0;
    for i in 0..n {
        let raw = f32::from_le_bytes(v.read(1544 + 4 * i)?);
        let c = if flags[0] == 1 {
            (raw - 32.0) * 5.0 / 9.0
        } else {
            raw
        };
        if (1.0..=130.0).contains(&c) {
            peak = peak.max((c * 10.0 + 0.5) as u16);
        }
    }
    (peak > 0
        && flags == v.read::<2>(2684)?
        && count == v.word(1536)?
        && packages == v.word(1540)?)
    .then_some(peak)
}
pub unsafe fn core_temp() -> u16 {
    let name = tray::wide::<32>("CoreTempMappingObjectEx");
    #[cfg(qa)]
    let name = {
        let mut flag = [0u16; 2];
        if setup::GetEnvironmentVariableW(
            tray::wide::<16>("MWL_CORE_TEST").as_ptr(),
            flag.as_mut_ptr(),
            2,
        ) == 1
            && flag[0] == 49
        {
            tray::wide::<32>(r"Local\MemoryWatchLite-QA-Core")
        } else {
            name
        }
    };
    let h = OpenFileMappingW(4, 0, name.as_ptr());
    if h == 0 {
        return 0;
    }
    let ptr = MapViewOfFile(h, 4, 0, 0, 2686);
    let result = if ptr.is_null() {
        0
    } else {
        let t = cores(&View(ptr, 2686)).unwrap_or_default();
        UnmapViewOfFile(ptr);
        t
    };
    CloseHandle(h);
    result
}
#[cfg(stall_probe)]
#[inline(never)]
fn core_tests() -> bool {
    let mut b = [0u8; 2686];
    b[1536] = 2;
    b[1540] = 1;
    b[1544..1548].copy_from_slice(&55.5f32.to_le_bytes());
    b[1548..1552].copy_from_slice(&62.0f32.to_le_bytes());
    if cores(&View(b.as_ptr(), 2686)) != Some(620) {
        return false;
    }
    b[2684] = 1;
    b[1548..1552].copy_from_slice(&158.0f32.to_le_bytes());
    if cores(&View(b.as_ptr(), 2686)) != Some(700) {
        return false;
    }
    b[2685] = 1;
    cores(&View(b.as_ptr(), 2686)).is_none() && cores(&View(b.as_ptr(), 2000)).is_none()
}
#[cfg(stall_probe)]
#[inline(never)]
pub fn tests() -> bool {
    if class(b"Intel Arc A", b"Hot Spot") != Some(1)
        || class(b"AMD Radeon", b"Junction") != Some(1)
        || class(b"Package", b"Tctl/Tdie") != Some(0)
        || class(b"CPU0 GPU", b"Core") != Some(1)
    {
        return false;
    }
    if !core_tests() {
        return false;
    }
    let mut b = [0u8; 624];
    b[..4].copy_from_slice(b"SiWH");
    for (i, x) in [
        (4, 1u32),
        (12, 100),
        (20, 44),
        (24, 264),
        (28, 1),
        (32, 308),
        (36, 316),
        (40, 1),
        (308, 1),
    ] {
        b[i..i + 4].copy_from_slice(&x.to_le_bytes());
    }
    b[52..59].copy_from_slice(b"CPU [0]");
    b[576] = 67;
    b[592..600].copy_from_slice(&53.5f64.to_le_bytes());
    let v = View(b.as_ptr(), 624);
    let Some(layout) = Layout::parse(&v, 105) else {
        return false;
    };
    if layout.temps(&v, 105) != Some([535, 0, 0, 0])
        || Layout::parse(&v, 131).is_some()
        || layout.temps(&View(b.as_ptr(), 623), 105).is_some()
    {
        return false;
    }
    b[312] = 1;
    if layout.temps(&View(b.as_ptr(), 624), 105).is_some() {
        return false;
    }
    b[..4].copy_from_slice(b"DEAD");
    Layout::parse(&View(b.as_ptr(), 624), 105).is_none()
        && class(b"GPU [0]", b"Hot Spot") == Some(1)
        && class(b"S.M.A.R.T.: NVMe", b"Drive Temperature") == Some(2)
        && class(b"Board", b"Motherboard") == Some(3)
        && class(b"S.M.A.R.T.: Disk", b"Drive Temperature") == None
}
