//! Read-only Windows signals. No paths, titles, audio samples or event logs.
use super::*;
#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn SHQueryUserNotificationState(state: *mut u32) -> i32;
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetClassNameW(w: H, buf: *mut u16, n: i32) -> i32;
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    pub(super) fn GetWindowsDirectoryW(p: *mut u16, n: u32) -> u32;
    pub(super) fn DeviceIoControl(
        h: H,
        code: u32,
        i: H,
        il: u32,
        o: *mut u64,
        ol: u32,
        n: *mut u32,
        event: H,
    ) -> i32;
}
#[derive(Default)]
pub struct Reader {
    pub lhm: u32,
    pub family: (u32, u32),
    next: u64,
    build_until: u64,
    pub read:Option<(u64,u32)>,
    bytes: u64,
    last: u64,
    blocked: bool,
}
impl Reader {
    pub fn close(&mut self) {
        *self = Self::default()
    }
    #[inline(never)]
    unsafe fn throughput(&mut self, now: u64) -> Option<u32> {
        self.read=None;
        if self.blocked {
            return None;
        }
        let mut dir = [0u16; 260];
        let len = GetWindowsDirectoryW(dir.as_mut_ptr(), 260);
        if !(3..260).contains(&len) || dir[1] != 58 {
            return None;
        }
        let mut volume = tray::wide::<8>(r"\\.\C:");
        volume[4] = dir[0];
        // Zero desired access. Balance only our own successful counter request.
        let h = CreateFileW(volume.as_ptr(), 0, 3, 0, 3, 0, 0);
        if h == -1 {
            self.blocked = true;
            return None;
        }
        let mut perf = [0u64; 11];
        let mut n = 0;
        let ok = DeviceIoControl(h, 0x70020, 0, 0, perf.as_mut_ptr(), 88, &mut n, 0) != 0;
        let mut unused = 0;
        if !ok || DeviceIoControl(h, 0x70060, 0, 0, core::ptr::null_mut(), 0, &mut unused, 0) == 0 {
            self.blocked = true
        }
        CloseHandle(h);
        if !ok || n < 88 || self.blocked {
            return None;
        }
        self.read=Some((perf[2],perf[5] as u32));
        let bytes = perf[0].checked_add(perf[1])?;
        let prev = self.bytes;
        self.bytes = bytes;
        let dt = now.saturating_sub(self.last);
        let valid = self.last != 0 && (4000..=9000).contains(&dt);
        self.last = now;
        if !valid {
            return None;
        }
        Some(
            ((bytes.checked_sub(prev)? / 1024).checked_mul(1000)? / dt).min(u32::MAX as u64) as u32,
        )
    }
    pub unsafe fn update(&mut self, c: &mut workload::Context, session: u32, now: u64) {
        let mut shell = 0;
        if SHQueryUserNotificationState(&mut shell) != 0 {
            shell = 0
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(focus::GetForegroundWindow(), class.as_mut_ptr(), 64).max(0) as usize;
        let zoom =
            eq(&class[..n], "ZPContentViewWndClass") || eq(&class[..n], "ZPFloatVideoWndClass");
        self.family = (0, 0);
        if now >= self.next {
            self.next = now + 12000;
            let mut front = 0;
            focus::GetWindowThreadProcessId(focus::GetForegroundWindow(), &mut front);
            self.lhm=0;
            if scan_with(session, front, &mut self.family,&mut self.lhm) {
                self.build_until = now + 15000;
            }
        }
        c.signals(
            now,
            shell,
            zoom,
            now < self.build_until,
            self.throughput(now),
        );
    }
}
#[inline(never)]
pub(super) unsafe fn scan(session: u32, front: u32, family: &mut (u32, u32)) -> bool {
    let mut skip_lhm = u32::MAX;
    scan_with(session,front,family,&mut skip_lhm)
}
#[inline(never)]
unsafe fn scan_with(session:u32, front:u32, family:&mut (u32,u32),lhm:&mut u32)->bool {
    let snap = CreateToolhelp32Snapshot(2, 0);
    if snap == -1 {
        return false;
    }
    let mut e: Entry = zeroed();
    e.size = size_of::<Entry>() as u32;
    let mut ok = Process32FirstW(snap, &mut e);
    let mut found = false;
    while ok != 0 {
        if e.pid == front && front != 0 {
            *family = (front, e.parent)
        }
        if found && family.0 != 0 && *lhm!=0 {
            break;
        }
        let n = e.name.iter().position(|&x| x == 0).unwrap_or(e.name.len());
        if let Some(k) = stem(&e.name[..n]) {
            if *lhm==0 && label(&k)=="librehardwaremonitor" && host_name(e.pid,u64::MAX,session)==Some(k) {
                *lhm=e.pid;
            }
            if !found && workload::compiler(label(&k)) && host_name(e.pid, u64::MAX, session) == Some(k) {
                found = true;
            }
        }
        ok = Process32NextW(snap, &mut e);
    }
    CloseHandle(snap);
    found
}
