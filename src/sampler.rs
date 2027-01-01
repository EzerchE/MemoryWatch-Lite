//! External test-only reader. Hold a single process handle to avoid PID reuse.
use super::*;
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetStdHandle(kind: u32) -> H;
}
pub unsafe fn measure(pid: u32, sec: u32) -> u32 {
    if !(10..=3600).contains(&sec) {
        return 81;
    }
    let h = OpenProcess(0x101000, 0, pid);
    if h == 0 {
        return 82;
    }
    let result = collect(h, sec as u64 * 1000);
    CloseHandle(h);
    result
}
unsafe fn collect(h: H, duration: u64) -> u32 {
    let out = GetStdHandle(-11i32 as u32);
    let start = GetTickCount64();
    let (mut next, mut sum, mut n, mut peak, mut commit) = (0, 0usize, 0usize, 0, 0);
    let mut base = [0; 3];
    loop {
        let wait = (start + next).saturating_sub(GetTickCount64());
        if WaitForSingleObject(h, wait as u32) != 258 {
            return 83;
        }
        let mut mem: Mem = zeroed();
        mem.cb = size_of::<Mem>() as u32;
        let mut io = [0u64; 6];
        let Some((_, cpu)) = times(h) else { return 84 };
        if K32GetProcessMemoryInfo(h, &mut mem, mem.cb) == 0
            || GetProcessIoCounters(h, io.as_mut_ptr()) == 0
        {
            return 85;
        }
        if n == 0 {
            base = [cpu, io[3], io[4]]
        }
        n += 1;
        let ws = mem.private_ws / 1024;
        sum += ws;
        peak = peak.max(ws);
        commit = commit.max(mem.commit / 1024);
        let mut buf = [0; 320];
        let mut t = Text {
            buf: &mut buf,
            len: 0,
        };
        let _ = writeln!(
            t,
            "elapsed_ms={} private_kib={} commit_kib={}",
            GetTickCount64() - start,
            ws,
            mem.commit / 1024
        );
        if next == duration {
            let _=writeln!(t,"samples={} mean_kib={} peak_kib={} peak_commit_kib={} cpu_us={} read_bytes={} write_bytes={}",n,sum/n,peak,commit,(cpu-base[0])/10,io[3]-base[1],io[4]-base[2]);
        }
        if !write(out, &t.buf[..t.len]) {
            return 86;
        }
        if next == duration {
            return 0;
        }
        next = (next + 10000).min(duration);
    }
}
