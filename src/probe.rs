// Test binary only. No handles to any other process.
#[cfg(probe)]
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn VirtualAlloc(p: usize, n: usize, flags: u32, protection: u32) -> *mut u8;
    fn Sleep(ms: u32);
}
#[cfg(probe)]
unsafe fn probe() -> u32 {
    let mut ram = [0u64; 8];
    ram[0] = 64;
    if GlobalMemoryStatusEx(ram.as_mut_ptr()) == 0 || ram[2] < 512 * M {
        return 42;
    }
    let size = if cfg!(small) {
        4 * M as usize
    } else {
        16 * M as usize
    };
    let p = VirtualAlloc(0, size, 0x3000, 4);
    if p.is_null() {
        return 43;
    }
    // Unique across pages and arms to avoid identical-page combining.
    let tag = |offset: usize| {
        (offset / 4096) as u32
            + 16384 * (cfg!(small) as u32)
            + if cfg!(treatment) { 8192 } else { 1 }
    };
    for i in (0..size).step_by(4096) {
        p.add(i).cast::<u32>().write_volatile(tag(i));
    }
    Sleep(500);
    let h = -1;
    let before = resident(h).unwrap();
    let mut result = Tot::default();
    if cfg!(treatment) {
        let mut io = [0u64; 6];
        if GetProcessIoCounters(h, io.as_mut_ptr()) == 0 {
            return 44;
        }
        let (born, cpu) = times(h).unwrap();
        let mut s = Slot {
            pid: GetCurrentProcessId(),
            born,
            cpu,
            io: io[0] + io[1] + io[2],
            ..Slot::default()
        };
        reclaim(&mut s, GetTickCount64(), &mut result);
        if result.trims != 1 {
            return 45;
        }
    }
    let after = resident(h).unwrap();
    Sleep(60_000);
    let later = resident(h).unwrap();
    for i in (0..size).step_by(4096) {
        if p.add(i).cast::<u32>().read_volatile() != tag(i) {
            return 46;
        }
    }
    let warm = resident(h).unwrap();
    let mut a = [0u8; 128];
    let mut line = Text {
        buf: &mut a,
        len: 0,
    };
    let _ = writeln!(
        line,
        "{},{},{},{},{}",
        cfg!(treatment) as u8,
        before / 1024,
        after / 1024,
        later / 1024,
        warm / 1024
    );
    if save(&line.buf[..line.len]) {
        0
    } else {
        47
    }
}
