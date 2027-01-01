// Test binary only. No handles to any other process.
#[cfg(probe)]
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn VirtualAlloc(p: usize, n: usize, flags: u32, protection: u32) -> *mut u8;
    fn Sleep(ms: u32);
}
#[cfg(probe)]
unsafe fn probe() -> u32 {
    if cfg!(poolbench) {
        return pool_bench();
    }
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
    let mut model = Model::default();
    let mut s = Slot::default();
    if cfg!(treatment) {
        let mut io = [0u64; 6];
        if GetProcessIoCounters(h, io.as_mut_ptr()) == 0 {
            return 44;
        }
        let (born, cpu) = times(h).unwrap();
        s = Slot {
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
        s.history.start(1, &s.outcome, &mut model);
    }
    let after = resident(h).unwrap();
    let mut samples = [0u64; 10];
    let mut prev = GetTickCount64();
    for (index, value) in samples.iter_mut().enumerate() {
        Sleep(30000);
        if index == 3 && !cfg!(small) {
            for i in (0..size).step_by(4096) {
                if p.add(i).cast::<u32>().read_volatile() != tag(i) {
                    return 46;
                }
            }
        }
        *value = resident(h).unwrap();
        let now = GetTickCount64();
        if cfg!(treatment) && s.history.profile != 0 {
            s.outcome.follow(now, *value, &mut result);
            s.history.check(
                now,
                now - prev > 65000,
                *value,
                &mut s.outcome,
                &mut model,
                &mut result,
            );
        }
        prev = now;
    }
    if cfg!(treatment) && (model.trials != 1 || result.long_checks != 1 || result.checks != 1) {
        return 48;
    }
    let later = samples[1];
    let reused = samples[3];
    let end = samples[9];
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
        "{},{},{},{},{},{},{},{},{},{}",
        cfg!(treatment) as u8,
        before / 1024,
        after / 1024,
        later / 1024,
        reused / 1024,
        end / 1024,
        warm / 1024,
        result.minimum / 1024,
        model.efficiency,
        model.score(prev, before) / 1024
    );
    if save(&line.buf[..line.len]) {
        0
    } else {
        47
    }
}

unsafe fn pool_bench() -> u32 {
    let mut p: Pool = zeroed();
    if !p.ensure(CAP) {
        return 51;
    }
    for (i, s) in p.iter_mut().enumerate() {
        s.pid = i as u32 + 1;
        s.born = i as u64 + 100;
    }
    let mut buf = [0; 512];
    let mut log = Text {
        buf: &mut buf,
        len: 0,
    };
    let mut previous = 0;
    for seconds in [0, 1, 60, 300, 301] {
        Sleep((seconds - previous) * 1000);
        previous = seconds;
        if seconds == 1 {
            for (i, s) in p.iter_mut().enumerate() {
                if i % 8 != 7 {
                    *s = Slot::default();
                }
            }
            if cfg!(treatment) {
                p.compact();
            }
        }
        if seconds == 301 && !p.ensure(CAP) {
            return 52;
        }
        let mut count = 0;
        for s in p.iter_mut().filter(|s| s.pid != 0) {
            count += 1;
            if s.pid != count * 8 && seconds > 0 || s.born != s.pid as u64 + 99 {
                return 53;
            }
            s.cpu += 1;
        }
        if seconds > 0 && count != 32 {
            return 54;
        }
        let mut m: Mem = zeroed();
        m.cb = size_of::<Mem>() as u32;
        if K32GetProcessMemoryInfo(-1, &mut m, m.cb) == 0 {
            return 55;
        }
        if writeln!(
            log,
            "{},{},{},{}",
            seconds,
            p.bytes / 1024,
            m.private_ws / 1024,
            m.commit / 1024
        )
        .is_err()
        {
            return 56;
        }
    }
    if save(&log.buf[..log.len]) {
        0
    } else {
        57
    }
}
