// Per-snapshot only. No PID, path or command line is serialized.
#[derive(Clone, Copy, Default)]
struct WebNode {
    pid: u32,
    parent: u32,
    born: u64,
    ws: u64,
    commit: u64,
    miss: u32,
}
struct Bucket {
    name: [u8; 64],
    count: u32,
    miss: u32,
    ws: u64,
    commit: u64,
}
impl Bucket {
    fn add(&mut self, n: WebNode) {
        self.count += 1;
        self.miss += n.miss;
        self.ws += n.ws;
        self.commit += n.commit;
    }
}
struct Hosts {
    nodes: [WebNode; 256],
    len: usize,
    buckets: [Bucket; 33],
}
fn launcher(nodes: &[WebNode], mut n: WebNode) -> Option<(u32, u64)> {
    for _ in 0..16 {
        if n.born == 0 || n.parent == 0 {
            return None;
        }
        match nodes.iter().find(|p| p.pid == n.parent) {
            Some(p) if p.born <= n.born => n = *p,
            Some(_) => return None,
            None => return Some((n.parent, n.born)),
        }
    }
    None
}
fn stem(path: &[u16]) -> Option<[u8; 64]> {
    let file = path.rsplit(|&x| x == 92).next()?;
    if !(5..=67).contains(&file.len()) || !ends(file, ".exe") {
        return None;
    }
    let mut name = [0; 64];
    for (i, &unit) in file[..file.len() - 4].iter().enumerate() {
        let b = u8::try_from(unit).ok()?;
        if !b.is_ascii_alphanumeric() && (i == 0 || !b".-_ ".contains(&b)) {
            return None;
        }
        name[i] = b.to_ascii_lowercase();
    }
    (label(&name) != "msedgewebview2").then_some(name)
}
#[inline(never)]
unsafe fn host_name(pid: u32, child: u64, session: u32) -> Option<[u8; 64]> {
    let mut sid = 0;
    let h = OpenProcess(0x1000, 0, pid);
    if h == 0 {
        return None;
    }
    let mut path = [0; 512];
    let mut size = 512;
    let ok = ProcessIdToSessionId(pid, &mut sid) != 0
        && sid == session
        && times(h).is_some_and(|(born, _)| born <= child)
        && QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut size) != 0;
    CloseHandle(h);
    if ok {
        stem(&path[..size as usize])
    } else {
        None
    }
}
impl Hosts {
    fn reset(&mut self) {
        self.len = 0;
        for b in &mut self.buckets {
            *b = Bucket {
                name: [0; 64],
                count: 0,
                miss: 0,
                ws: 0,
                commit: 0,
            };
        }
    }
    fn push(&mut self, n: WebNode) {
        if self.len == self.nodes.len() {
            self.buckets[0].add(n);
        } else {
            self.nodes[self.len] = n;
            self.len += 1;
        }
    }
    #[inline(never)]
    unsafe fn report(&mut self, session: u32, tm: [u16; 8], buf: &mut [u8]) -> bool {
        let nodes = &self.nodes[..self.len];
        for &n in nodes {
            let name = launcher(nodes, n).and_then(|(pid, born)| host_name(pid, born, session));
            let mut idx = 0;
            if let Some(key) = name {
                if let Some(i) = self.buckets[1..]
                    .iter()
                    .position(|b| b.count == 0 || b.name == key)
                {
                    idx = i + 1;
                    self.buckets[idx].name = key;
                }
            }
            self.buckets[idx].add(n);
        }
        let mut log = Text { buf, len: 0 };
        for (i, b) in self.buckets.iter().enumerate() {
            if b.count == 0 && (i != 0 || !nodes.is_empty()) {
                continue;
            }
            let host = if i == 0 {
                "[unresolved]"
            } else {
                label(&b.name)
            };
            if writeln!(
                log,
                "{}-{:02}-{:02}T{:02}:{:02}:{:02},{},{},{},{},{}",
                tm[0],
                tm[1],
                tm[3],
                tm[4],
                tm[5],
                tm[6],
                host,
                b.count,
                b.miss,
                b.ws / 1024,
                b.commit / 1024
            )
            .is_err()
            {
                return false;
            }
        }
        save_stream(&log.buf[..log.len], true)
    }
}
#[derive(Default)]
struct Pick {
    slot: usize,
    group: usize,
    bytes: u64,
}
impl Pick {
    fn consider(&mut self, slot: usize, group: usize, bytes: u64) {
        if bytes > self.bytes {
            *self = Pick { slot, group, bytes };
        }
    }
}
fn host_tests() -> bool {
    let a = WebNode {
        pid: 2,
        parent: 1,
        born: 5,
        ..Default::default()
    };
    let b = WebNode {
        pid: 3,
        parent: 2,
        born: 6,
        ..Default::default()
    };
    let mut p = Pick::default();
    p.consider(1, 0, 4 * M);
    p.consider(2, 3, 16 * M);
    p.consider(3, 1, 8 * M);
    let wide = |s: &[u8; 8]| s.map(u16::from);
    launcher(&[a, b], a) == Some((1, 5))
        && launcher(&[b, a], b) == Some((1, 5))
        && launcher(&[a], WebNode { born: 4, ..b }).is_none()
        && launcher(&[WebNode { parent: 2, ..a }], b).is_none()
        && launcher(&[], WebNode { parent: 0, ..a }).is_none()
        && stem(&wide(b"=app.exe")).is_none()
        && stem(&wide(b"a,pp.exe")).is_none()
        && stem(&wide(b"TeSt.exe")).is_some_and(|s| label(&s) == "test")
        && (p.slot, p.group, p.bytes) == (2, 3, 16 * M)
}
