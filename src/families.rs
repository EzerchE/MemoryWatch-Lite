//! Read-only app trees from the existing process snapshot. No child is a control target.
use super::*;
#[path = "group_learning.rs"]
mod learning;
pub(crate) const BYTES: usize = learning::BYTES;

#[derive(Default, Clone, Copy)]
pub(super) struct Link {
    image: u64,
    pub(super) commit: u32,
    parent: u32,
    web: bool,
    root: u16,
    cpu_ms: u32,
    read_kib: u32,
    measured: bool,
}
impl Link {
    #[inline(never)]
    pub(super) unsafe fn read(h: H, pid: u32, parent: u32, session: u32) -> Self {
        let mut sid = 0;
        let mut path = [0u16; 512];
        let mut n = 512;
        if ProcessIdToSessionId(pid, &mut sid) == 0
            || sid != session
            || session == 0
            || QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut n) == 0
            || n > 512
        {
            return Self::default();
        }
        Self::path(&path[..n as usize], parent)
    }
    fn path(path: &[u16], parent: u32) -> Self {
        let name = path.rsplit(|&x| x == 92).next().unwrap_or_default();
        if !ends(name, ".exe")
            || [
                "explorer.exe",
                "svchost.exe",
                "cmd.exe",
                "conhost.exe",
                "powershell.exe",
                "pwsh.exe",
                "rundll32.exe",
                "dllhost.exe",
                "python.exe",
                "node.exe",
                "java.exe",
                "javaw.exe",
                "dotnet.exe",
                "taskhostw.exe",
            ]
            .iter()
            .any(|x| eq(name, x))
        {
            return Self::default();
        }
        let image = path.iter().fold(0xcbf29ce484222325u64, |v, &c| {
            (v ^ c as u64).wrapping_mul(0x100000001b3)
        });
        Self {
            image,
            parent,
            web: eq(name, "msedgewebview2.exe"),
            ..Self::default()
        }
    }
    pub(super) fn interval(&mut self, cpu: u64, read: Option<u64>) {
        self.measured = true;
        self.cpu_ms = (cpu / 10000).min(u32::MAX as u64) as u32;
        self.read_kib = read
            .map(|v| (v / 1024).min((u32::MAX - 1) as u64) as u32)
            .unwrap_or(u32::MAX);
    }
}
fn root(rows: &[Point], i: usize) -> usize {
    let mut at = i;
    for _ in 0..16 {
        let a = &rows[at];
        if a.link.image == 0 || a.born == 0 {
            return i;
        }
        let Some(j) = rows.iter().position(|p| p.pid == a.link.parent) else {
            return at;
        };
        let b = &rows[j];
        if b.born == 0 || b.born > a.born || b.link.image == 0 {
            return at;
        }
        // Only the WebView2 runtime may cross an image boundary to a host.
        if a.link.image != b.link.image && !(a.link.web && !b.link.web) {
            return at;
        }
        at = j;
    }
    i
}
#[derive(Default, Copy, Clone)]
struct Total {
    root_pid: u32,
    commit: u32,
    signature: u64,
    n: u32,
    ram: u32,
    cpu: u32,
    read: u32,
    gpu: Option<u8>,
    partial: bool,
    foreground: u32,
}
impl Total {
    fn add(&mut self, p: &Point, fg: u32) {
        self.n += 1;
        self.commit = self.commit.saturating_add(p.link.commit);
        self.signature ^= key(p.pid, p.born)
            .wrapping_mul(0x9e3779b97f4a7c15)
            .rotate_left(p.pid % 63);
        if p.pid == fg {
            self.foreground = fg;
        }
        if p.mib != u32::MAX {
            self.ram = self.ram.saturating_add(p.mib);
        } else {
            self.partial = true;
        }
        if !p.link.measured {
            self.partial = true;
            return;
        }
        self.cpu = self.cpu.saturating_add(p.link.cpu_ms);
        if p.link.read_kib != u32::MAX {
            self.read = self.read.saturating_add(p.link.read_kib);
        } else {
            self.partial = true;
        }
    }
    fn scale(&mut self, dt: u64) {
        if (15000..=45000).contains(&dt) {
            self.cpu = (self.cpu as u64 * 100 / dt) as u32;
            self.read = (self.read as u64 * 1000 / dt) as u32;
        } else {
            self.partial = true;
            self.cpu = 0;
            self.read = 0;
        }
    }
    fn busy(self) -> bool {
        self.cpu >= 50 || self.ram >= 256 || self.read >= 1024 || self.gpu.unwrap_or(0) >= 10
    }
}
#[derive(Default)]
struct Response {
    pid: u32,
    window: H,
    last: u64,
    slow: u8,
    good: u8,
    until: u64,
}
impl Response {
    fn reply(&mut self, w: H, pid: u32, now: u64, ms: u64, stall: bool) {
        if self.window != w || self.pid != pid || now.wrapping_sub(self.last) > 10000 {
            *self = Self {
                pid,
                window: w,
                ..Self::default()
            };
        }
        self.last = now;
        self.slow = if ms >= 80 {
            self.slow.saturating_add(1)
        } else {
            0
        };
        self.good = if !stall && ms <= 30 {
            self.good.saturating_add(1)
        } else {
            0
        };
        if stall || self.slow >= 2 {
            self.until = now + 30000;
        } else if self.good >= 2 {
            self.until = 0;
        }
    }
}
pub(crate) struct Families {
    pub learning: learning::Engine,
    prev: u64,
    members: [u64; CAP],
    len: usize,
    at: u64,
    shown: Hit,
    total: Total,
    response: Response,
    #[cfg(qa)]
    pub stats: [u32; 5],
}
fn key(pid: u32, born: u64) -> u64 {
    born.rotate_left(17) ^ pid as u64
}
impl Families {
    pub fn focus_changed(&mut self, w: H) {
        if self.response.window != w || w == 0 {
            self.learning.clear_risk();
            self.prev = 0;
            self.response = Response::default();
        }
    }
    pub fn reset(&mut self) {
        self.len = 0;
        self.at = 0;
        self.shown = Hit::default();
        self.total = Total::default();
        self.response = Response::default();
        self.members.fill(0);
        self.learning = Default::default();
        self.prev = 0;
    }
    pub fn protects(&self, pid: u32, born: u64, now: u64) -> bool {
        now.wrapping_sub(self.at) <= 45000 && self.members[..self.len].contains(&key(pid, born))
    }
    pub fn reply(&mut self, w: H, pid: u32, now: u64, ms: u64, stall: bool) {
        if self.response.window != w
            || self.response.pid != pid
            || now.wrapping_sub(self.response.last) > 10000
            || now.wrapping_sub(self.at) > 45000
        {
            self.learning.clear_risk();
            self.prev = 0;
        }
        if now.wrapping_sub(self.at) <= 45000 {
            self.learning.reply(pid, now, ms, self.prev, stall);
        }
        self.prev = ms;
        self.response.reply(w, pid, now, ms, stall);
    }
    pub fn needs_scan(&self, now: u64) -> bool {
        now < self.response.until || self.learning.follow(now)
    }
    pub fn slow(&self, now: u64) -> bool {
        (now < self.response.until || self.learning.risk(now))
            && self.total.foreground != 0
            && self.total.foreground == self.response.pid
            && now.wrapping_sub(self.at) <= 45000
            && self.total.busy()
    }
    pub fn bias(&self, now: u64, cpu: bool) -> u64 {
        if self.total.foreground == 0
            || self.total.foreground != self.response.pid
            || now.wrapping_sub(self.response.last) > 10000
            || now.wrapping_sub(self.at) > 45000
        {
            return 0;
        }
        if cpu {
            self.total.cpu.min(100) as u64 / 4
        } else {
            (self.total.ram / 32).min(25) as u64
        }
    }
    #[inline(never)]
    unsafe fn label(&mut self, p: &Point) {
        let h = OpenProcess(0x1000, 0, p.pid);
        if h == 0 {
            return;
        }
        let mut path = [0u16; 512];
        let mut n = 512;
        if times(h).map(|v| v.0) == Some(p.born)
            && QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut n) != 0
            && n <= 512
        {
            let name = path[..n as usize]
                .rsplit(|&x| x == 92)
                .next()
                .unwrap_or_default();
            for (a, b) in self.shown.name.iter_mut().zip(name) {
                *a = *b;
            }
        }
        CloseHandle(h);
    }
    #[inline(never)]
    pub(super) unsafe fn scan(
        &mut self,
        rows: &mut [Point],
        balance: &background::balance::Balance,
        now: u64,
        dt: u64,
    ) {
        let mut fg = 0;
        focus::GetWindowThreadProcessId(focus::GetForegroundWindow(), &mut fg);
        self.at = now;
        self.len = 0;
        self.total = Total::default();
        self.shown = Hit::default();
        for i in 0..rows.len() {
            rows[i].link.root = root(rows, i) as u16;
        }
        let mut best = None;
        let day = history::day();
        self.learning.start();
        for (i, p) in rows.iter().enumerate() {
            if p.link.root as usize != i || p.link.image == 0 {
                continue;
            }
            let belongs = |q: &Point| q.link.root as usize == i;
            let mut s = Total::default();
            for q in rows.iter().filter(|q| belongs(q)) {
                s.add(q, fg);
            }
            if s.n < 2 {
                continue;
            }
            for q in rows.iter().filter(|q| belongs(q)) {
                self.members[self.len] = key(q.pid, q.born);
                self.len += 1;
            }
            s.root_pid = p.pid;
            s.scale(dt);
            s.gpu = balance.group_gpu(|pid| {
                rows.iter()
                    .any(|q| q.pid == pid && q.link.measured && belongs(q))
            });
            self.learning.observe(p.link.image, s, now, day);
            #[cfg(qa)]
            {
                self.stats[0] += 1;
                self.stats[1] = self.stats[1].max(s.n);
                self.stats[2] = self.stats[2].max(s.ram);
                self.stats[3] += (s.foreground != 0) as u32;
                self.stats[4] += s.gpu.is_some() as u32;
            }
            if best.is_none()
                || s.foreground != 0
                || (self.total.foreground == 0 && s.ram > self.total.ram)
            {
                best = Some(i);
                self.total = s;
            }
        }
        self.learning.finish();
        if let Some(i) = best {
            self.label(&rows[i]);
        }
    }
    pub fn describe(&self, t: &mut Text, now: u64) {
        self.learning
            .describe(t, now, now.wrapping_sub(self.at) <= 45000);
        let s = self.total;
        if s.n < 2 || now.wrapping_sub(self.at) > 45000 {
            return;
        }
        let _ = write!(t, "{} ", loc!("Group", "Grup"));
        for c in core::char::decode_utf16(self.shown.name.iter().copied().take_while(|&x| x != 0)) {
            let c = c.unwrap_or('?');
            let _ = write!(t, "{}", if c.is_control() { '?' } else { c });
        }
        let _ = write!(t, " ×{} | {} MiB | CPU {}% | GPU ", s.n, s.ram, s.cpu);
        if let Some(g) = s.gpu {
            let _ = write!(t, "{}%", g);
        } else {
            let _ = write!(t, "—");
        }
        let _ = write!(t, " | {} KiB/s", s.read);
        if s.partial {
            let _ = write!(t, "{}", loc!(" (partial)", " (kısmi)"));
        }
        let _ = writeln!(t);
        if self.slow(now) && !self.learning.risk(now) {
            let _ = writeln!(
                t,
                "{}",
                loc!(
                    "Slow foreground group. Optional scans paused.",
                    "Ön plan grubu yavaş. İsteğe bağlı taramalar beklemede."
                )
            );
        }
    }
}
#[cfg(bg_probe)]
#[inline(never)]
pub(crate) fn tests(f: &mut Families) -> bool {
    fn row(pid: u32, parent: u32, born: u64, image: u64, web: bool) -> Point {
        Point {
            pid,
            born,
            mib: 100,
            link: Link {
                parent,
                image,
                web,
                cpu_ms: 3000,
                read_kib: 7500,
                measured: true,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    let mut r = [
        row(10, 1, 10, 1, false),
        row(11, 10, 20, 1, false),
        row(12, 11, 30, 2, true),
        row(13, 12, 40, 2, true),
        row(14, 10, 50, 3, false),
        row(15, 0, 50, 1, false),
    ];
    if root(&r, 3) != 0 || root(&r, 4) != 4 || root(&r, 5) != 5 {
        return false;
    }
    let mut t = Total::default();
    for p in &r[..4] {
        t.add(p, 11);
    }
    t.scale(15000);
    if t.cpu != 80 || t.ram != 400 || t.read != 2000 || t.n != 4 || t.partial {
        return false;
    }
    r[0].born = 25;
    if root(&r, 1) != 1 {
        return false;
    }
    r[0].born = 20;
    r[0].link.parent = 11;
    if root(&r, 0) != 0 || root(&r, 1) != 1 {
        return false;
    }
    r[0].link.image = 0;
    if root(&r, 1) != 1 {
        return false;
    }
    if !learning::tests(&mut f.learning) {
        return false;
    }
    f.reset();
    f.total = t;
    f.at = 1000;
    f.members[0] = key(10, 10);
    f.len = 1;
    f.reply(7, 11, 1100, 85, false);
    if f.slow(1100)
        || !f.protects(10, 10, 1100)
        || f.protects(10, 11, 1100)
        || f.protects(10, 10, 46001)
    {
        return false;
    }
    f.reply(7, 11, 3100, 95, false);
    if !f.slow(3100) || f.bias(3100, true) != 20 || f.bias(3100, false) != 12 {
        return false;
    }
    f.reply(7, 11, 5100, 20, false);
    f.reply(7, 11, 7100, 20, false);
    if f.slow(7100) {
        return false;
    }
    f.reply(7, 11, 9100, 180, true);
    if !f.slow(9100) {
        return false;
    }
    f.focus_changed(8);
    if f.slow(9500) || !f.protects(10, 10, 9500) {
        return false;
    }
    f.reply(8, 14, 11000, 25, false);
    let ok = !f.slow(11000) && f.bias(11000, true) == 0;
    f.reset();
    ok
}
