// Local summaries only. Never deserialize Rust memory, process identities or activity.
const RECORD: usize = 80;
const MAX_STATE: usize = 12 + RECORD * (PROFILES - 1);
const AGE: u64 = 30 * 86400000;
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetSystemTimeAsFileTime(t: *mut u64);
    fn FlushFileBuffers(h: H) -> i32;
    fn MoveFileExW(old: *const u16, new: *const u16, flags: u32) -> i32;
    fn DeleteFileW(path: *const u16) -> i32;
}
fn utc_ms() -> u64 {
    let mut t = 0;
    unsafe {
        GetSystemTimeAsFileTime(&mut t);
    }
    t / 10000
}
// Detect accidental corruption. The file must remain in a private directory.
fn checksum(bytes: &[u8]) -> u32 {
    bytes
        .iter()
        .fold(2166136261u32, |v, b| (v ^ *b as u32).wrapping_mul(16777619))
}
fn valid_name(name: &[u8; 64]) -> bool {
    let n = label(name).len();
    n > 0
        && n <= 63
        && name[0].is_ascii_alphanumeric()
        && name[..n]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_ ".contains(b))
        && name[n..].iter().all(|&b| b == 0)
}
impl Learner {
    fn encode(&self, buf: &mut [u8], wall: u64) -> usize {
        let mut pos = 12;
        buf[..8].copy_from_slice(b"MWL1APP1");
        for (id, m) in self.models.iter().enumerate().skip(1) {
            if m.trials == 0 || wall.saturating_sub(m.updated) > AGE {
                continue;
            }
            let row = &mut buf[pos..pos + RECORD];
            row.fill(0);
            row[0] = id.min(3) as u8;
            if id >= 3 {
                row[1..65].copy_from_slice(&self.names[id - 3]);
            }
            row[65..69].copy_from_slice(&m.trials.to_le_bytes());
            row[69..71].copy_from_slice(&(m.efficiency as u16).to_le_bytes());
            row[71] = m.weak;
            row[72..80].copy_from_slice(&m.updated.to_le_bytes());
            pos += RECORD;
        }
        let sum = checksum(&buf[12..pos]);
        buf[8..12].copy_from_slice(&sum.to_le_bytes());
        pos
    }
    // Called on a fresh learner. Caller clears all entries on any error.
    fn decode(&mut self, buf: &[u8], wall: u64, now: u64) -> bool {
        if buf.len() < 12
            || buf.len() > MAX_STATE
            || (buf.len() - 12) % RECORD != 0
            || &buf[..8] != b"MWL1APP1"
            || checksum(&buf[12..]).to_le_bytes() != buf[8..12]
        {
            return false;
        }
        for r in buf[12..].chunks_exact(RECORD) {
            let key: [u8; 64] = r[1..65].try_into().unwrap();
            let trials = u32::from_le_bytes(r[65..69].try_into().unwrap());
            let efficiency = u16::from_le_bytes(r[69..71].try_into().unwrap()) as u64;
            let weak = r[71];
            let updated = u64::from_le_bytes(r[72..80].try_into().unwrap());
            if trials == 0 || efficiency > 1000 || weak as u32 > trials || updated == 0 {
                return false;
            }
            if updated > wall || wall - updated > AGE {
                continue;
            }
            let id = match r[0] {
                1 | 2 if key == [0; 64] => r[0] as usize,
                3 if valid_name(&key) => match self.profile(3, Some(key)) {
                    Some(i) => i,
                    None => return false,
                },
                _ => return false,
            };
            if self.models[id].trials != 0 {
                return false;
            }
            let remaining = if weak >= 2 {
                COOLDOWN.saturating_sub(wall - updated)
            } else {
                0
            };
            self.models[id] = Model {
                trials,
                efficiency,
                weak,
                updated,
                until: now + remaining,
            };
        }
        true
    }
    fn reset_profiles(&mut self) {
        self.names.fill([0; 64]);
        self.models.fill(Model::default());
    }
    #[inline(never)]
    unsafe fn restore(&mut self, buf: &mut [u8]) -> bool {
        let mut path = [0u16; 512];
        if !state_path(&mut path, false) {
            return false;
        }
        let h = CreateFileW(path.as_ptr(), 0x80000000, 1, 0, 3, 128, 0);
        if h == -1 {
            return GetLastError() == 2;
        }
        let mut got = 0;
        let ok = ReadFile(h, buf.as_mut_ptr(), MAX_STATE as u32 + 1, &mut got, 0) != 0;
        CloseHandle(h);
        if ok && self.decode(&buf[..got as usize], utc_ms(), GetTickCount64()) {
            return true;
        }
        self.reset_profiles();
        false
    }
    #[inline(never)]
    unsafe fn persist(&self, buf: &mut [u8]) -> bool {
        let mut path = [0u16; 512];
        let mut temp = [0u16; 512];
        if !state_path(&mut path, false) || !state_path(&mut temp, true) {
            return false;
        }
        let len = self.encode(buf, utc_ms());
        let h = CreateFileW(temp.as_ptr(), 0x40000000, 0, 0, 1, 128, 0);
        if h == -1 {
            return false;
        }
        let ok = write(h, &buf[..len]) && FlushFileBuffers(h) != 0;
        CloseHandle(h);
        if ok && MoveFileExW(temp.as_ptr(), path.as_ptr(), 9) != 0 {
            return true;
        }
        DeleteFileW(temp.as_ptr());
        false
    }
}
unsafe fn state_path(buf: &mut [u16; 512], temp: bool) -> bool {
    let len = GetModuleFileNameW(0, buf.as_mut_ptr(), 512) as usize;
    if len == 0 || len >= 512 {
        return false;
    }
    let Some(ix) = buf[..len].iter().rposition(|&c| c == 92) else {
        return false;
    };
    let mut raw = [0; 64];
    let mut name = Text {
        buf: &mut raw,
        len: 0,
    };
    if temp {
        let _ = write!(
            name,
            "history-{}-{}.mwl.tmp",
            GetCurrentProcessId(),
            GetTickCount64()
        );
    } else {
        let _ = write!(name, "history-v1.mwl");
    }
    if ix + 2 + name.len > buf.len() {
        return false;
    }
    for i in 0..name.len {
        buf[ix + 1 + i] = name.buf[i] as u16;
    }
    buf[ix + 1 + name.len] = 0;
    true
}
fn state_tests(l: &mut Learner, buf: &mut [u8]) -> bool {
    let wall = AGE * 2;
    let mut key = [0u8; 64];
    key[..4].copy_from_slice(b"demo");
    l.names[0] = key;
    l.models[3] = Model {
        trials: 2,
        efficiency: 100,
        weak: 2,
        updated: wall,
        until: 12345,
    };
    let n = l.encode(buf, wall);
    l.reset_profiles();
    if !l.decode(&buf[..n], wall + 60000, 500)
        || l.models[3].until != 500 + COOLDOWN - 60000
        || l.names[0] != key
    {
        return false;
    }
    l.reset_profiles();
    if !l.decode(&buf[..n], wall + AGE + 1, 100) || l.models[3].trials != 0 {
        return false;
    }
    if l.decode(&buf[..n - 1], wall, 0) {
        return false;
    }
    buf[13] = b'=';
    if l.decode(&buf[..n], wall, 0) {
        return false;
    }
    let sum = checksum(&buf[12..n]);
    buf[8..12].copy_from_slice(&sum.to_le_bytes());
    !l.decode(&buf[..n], wall, 0)
}
unsafe fn state_probe(w: &mut Watch) -> u32 {
    let l = &mut w.learner;
    if cfg!(seed) {
        l.models[1].learn(1, 4 * M, 3 * M);
        l.names[0][..4].copy_from_slice(b"demo");
        l.models[3].learn(1, 16 * M, 0);
        l.models[3].learn(2, 16 * M, M);
        if !l.persist(&mut w.output) {
            return 61;
        }
    } else {
        if !l.restore(&mut w.output) {
            return 62;
        }
        let now = GetTickCount64();
        if l.models[1].score(now, 4 * M) != 3 * M
            || l.models[3].trials != 2
            || label(&l.names[0]) != "demo"
            || l.models[3].score(now, 16 * M) != 0
        {
            return 63;
        }
    }
    0
}
