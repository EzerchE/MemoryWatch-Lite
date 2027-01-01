// Only expose committed slots. Released pages contain no live process state.
const CAP: usize = 256;
const PAGE: usize = 4096; // Windows x64
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    #[link_name = "VirtualAlloc"]
    fn pool_alloc(address: usize, bytes: usize, flags: u32, protect: u32) -> *mut u8;
    fn VirtualFree(address: usize, bytes: usize, flags: u32) -> i32;
}
struct Pool {
    base: usize,
    bytes: usize,
}
impl Pool {
    fn pages(n: usize) -> usize {
        (n * size_of::<Slot>()).div_ceil(PAGE) * PAGE
    }
    fn ensure(&mut self, n: usize) -> bool {
        if n > CAP {
            return false;
        }
        let need = Self::pages(n.max(1));
        if self.base == 0 {
            self.base = unsafe { pool_alloc(0, Self::pages(CAP), 0x2000, 4) } as usize;
            if self.base == 0 {
                return false;
            }
        }
        if need > self.bytes {
            if unsafe { pool_alloc(self.base + self.bytes, need - self.bytes, 0x1000, 4) }.is_null()
            {
                return false;
            }
            self.bytes = need;
        }
        true
    }
    fn find(&mut self, pid: u32) -> Option<usize> {
        if let Some(i) = self
            .iter()
            .position(|s| s.pid == pid)
            .or_else(|| self.iter().position(|s| s.pid == 0))
        {
            return Some(i);
        }
        let next = self.len();
        self.ensure(next + 1).then_some(next)
    }
    fn compact(&mut self) {
        // Slots have no self-references. Ranking is complete before moving them.
        let mut live = 0;
        for i in 0..self.len() {
            if self[i].pid != 0 {
                if i != live {
                    self.swap(live, i);
                }
                live += 1;
            }
        }
        let need = Self::pages(live.max(1));
        if need < self.bytes
            && unsafe { VirtualFree(self.base + need, self.bytes - need, 0x4000) } != 0
        {
            self.bytes = need;
        }
    }
}
impl core::ops::Deref for Pool {
    type Target = [Slot];
    fn deref(&self) -> &[Slot] {
        if self.bytes == 0 {
            return &[];
        }
        // Newly committed bytes are zeroed, a valid Slot representation.
        unsafe {
            core::slice::from_raw_parts(
                self.base as *const Slot,
                (self.bytes / size_of::<Slot>()).min(CAP),
            )
        }
    }
}
impl core::ops::DerefMut for Pool {
    fn deref_mut(&mut self) -> &mut [Slot] {
        if self.bytes == 0 {
            return &mut [];
        }
        unsafe {
            core::slice::from_raw_parts_mut(
                self.base as *mut Slot,
                (self.bytes / size_of::<Slot>()).min(CAP),
            )
        }
    }
}
fn pool_tests(p: &mut Pool) -> bool {
    for pid in 1..=CAP as u32 {
        let Some(i) = p.find(pid) else {
            return false;
        };
        p[i].pid = pid;
        p[i].born = 1000 + pid as u64;
    }
    if p.find(257).is_some() {
        return false;
    }
    for s in p.iter_mut().take(CAP - 2) {
        *s = Slot::default();
    }
    p.compact();
    if p.bytes != PAGE || p[0].pid != 255 || p[1].born != 1256 || !p.ensure(CAP) || p[255].pid != 0
    {
        return false;
    }
    p.fill(Slot::default());
    p.compact();
    p.bytes == PAGE
}
