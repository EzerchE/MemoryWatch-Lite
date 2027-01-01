//! Bounded interface evidence. No probes, DNS, payloads or stored destinations.
use super::*;
#[link(name = "iphlpapi", kind = "raw-dylib")]
extern "system" {
    fn GetIfEntry(row: *mut Row) -> u32;
    fn GetIfTable(buf: *mut u8, len: *mut u32, sort: i32) -> u32;
    fn GetBestInterfaceEx(addr: *const u32, index: *mut u32) -> u32;
}
// MIB_IFROW, including the inline name and description buffers.
#[repr(C)]
struct Row {
    name: [u16; 256],
    index: u32,
    kind: u32,
    mtu: u32,
    speed: u32,
    mac_len: u32,
    mac: [u8; 8],
    admin: u32,
    status: u32,
    change: u32,
    rx: u32,
    in_stats: [u32; 5],
    tx: u32,
    out_stats: [u32; 5],
    len: u32,
    description: [u8; 256],
}
const _: () = assert!(size_of::<Row>() == 860);
fn tunnel(kind: u32, name: &[u8]) -> bool {
    matches!(kind, 23 | 131)
        || [
            "tailscale",
            "wireguard",
            "wintun",
            "openvpn",
            "vpn",
            "zerotier",
            "tap-windows",
        ]
        .iter()
        .any(|tag| {
            name.windows(tag.len())
                .any(|part| part.eq_ignore_ascii_case(tag.as_bytes()))
        })
}
#[derive(Clone, Copy, Default)]
struct Link {
    index: u32,
    change: u32,
    rx: u32,
    tx: u32,
    vpn: bool,
    remote: bool,
}
impl Link {
    fn busy(self, old: Self) -> bool {
        if self.index == 0
            || self.index != old.index
            || self.change != old.change
            || self.vpn != old.vpn
        {
            return false;
        }
        let Some(rx) = self.rx.checked_sub(old.rx) else {
            return false;
        };
        let Some(tx) = self.tx.checked_sub(old.tx) else {
            return false;
        };
        rx >= 1024 && tx >= 1024 && rx.saturating_add(tx) >= 65536
    }
}
#[derive(Default)]
pub(crate) struct Snapshot {
    links: [Link; 12],
    owners: [(u32, u32, u16); 12],
    budget: u8,
    sessions: u32,
    routed: u32,
}
impl Snapshot {
    pub(crate) unsafe fn read(buf: *mut u8, cap: usize) -> Option<Self> {
        let mut len = cap as u32;
        if GetIfTable(buf, &mut len, 0) != 0 || len < 4 || len as usize > cap {
            return None;
        }
        let n = *buf.cast::<u32>() as usize;
        if n > (len as usize - 4) / size_of::<Row>() {
            return None;
        }
        let mut s = Self {
            budget: 12,
            ..Default::default()
        };
        let rows = core::slice::from_raw_parts(buf.add(4).cast::<Row>(), n);
        for (dst, r) in s.links[..6].iter_mut().zip(rows.iter().filter(|r| {
            r.index != 0
                && r.kind != 24
                && r.admin == 1
                && matches!(r.status, 4 | 5)
                && r.description
                    .get(..r.len as usize)
                    .is_some_and(|name| tunnel(r.kind, name))
        })) {
            let name = r.description.get(..r.len as usize)?;
            *dst = Link {
                index: r.index,
                change: r.change,
                rx: r.rx,
                tx: r.tx,
                vpn: tunnel(r.kind, name),
                remote: false,
            };
        }
        Some(s)
    }
    // Virtual filter interfaces may precede the actual route in GetIfTable.
    #[inline(never)]
    unsafe fn resolve(&mut self, index: u32) -> Option<&mut Link> {
        if let Some(i) = self.links.iter().position(|l| l.index == index) {
            return self.links.get_mut(i);
        }
        let slot = self.links.iter_mut().find(|l| l.index == 0)?;
        let mut r: Row = zeroed();
        r.index = index;
        if GetIfEntry(&mut r) != 0
            || r.index != index
            || r.admin != 1
            || r.kind == 24
            || !matches!(r.status, 4 | 5)
        {
            return None;
        }
        *slot = Link {
            index,
            change: r.change,
            rx: r.rx,
            tx: r.tx,
            vpn: tunnel(r.kind, r.description.get(..r.len as usize)?),
            remote: false,
        };
        Some(slot)
    }
    pub(crate) unsafe fn tcp(&mut self, table: &[u32], v6: bool) {
        let (stride, state, remote, port) = if v6 { (14, 12, 6, 11) } else { (6, 0, 3, 4) };
        let Some((&n, data)) = table.split_first() else {
            return;
        };
        if n as usize > data.len() / stride {
            return;
        }
        for r in data.chunks_exact(stride).take(n as usize) {
            if r[state] != 5 || r[stride - 1] == 0 {
                continue;
            }
            let mut addr = [0u32; 7];
            if v6 {
                if r[remote..remote + 3] == [0; 3] && matches!(r[remote + 3], 0 | 0x01000000) {
                    continue;
                }
                if r[remote..remote + 3] == [0, 0, 0xffff0000] && r[remote + 3] & 255 == 127 {
                    continue;
                }
                addr[0] = 23;
                addr[2..7].copy_from_slice(&r[remote..remote + 5]);
            } else {
                if r[remote] == 0 || r[remote] & 255 == 127 {
                    continue;
                }
                addr[0] = 2;
                addr[1] = r[remote];
            }
            self.sessions += 1;
            if self.budget == 0
                || !matches!(
                    u16::from_be(r[port] as u16),
                    22 | 445 | 2049 | 3389 | 5900 | 5985 | 5986
                )
            {
                continue;
            }
            self.budget -= 1;
            let mut index = 0;
            if GetBestInterfaceEx(addr.as_ptr(), &mut index) == 0 && index != 0 {
                if let Some(link) = self.resolve(index) {
                    link.remote = true;
                    self.owners[self.routed as usize] =
                        (r[stride - 1], index, u16::from_be(r[port] as u16));
                    self.routed += 1;
                }
            }
        }
    }
}
#[derive(Default)]
pub(crate) struct Watch {
    owners: [(u32, u32, u16); 12],
    active: [u32; 12],
    previous: [Link; 12],
    at: u64,
    pub vpn_seen: u32,
    pub sessions: u32,
    pub routed: u32,
    pub vpn_busy: u32,
    pub remote_busy: u32,
    pub until: u64,
}
impl Watch {
    pub fn owner(&self, id: u32) -> bool {
        id != 0 && self.active.contains(&id)
    }
    pub fn interrupt(&mut self) {
        self.at = 0;
        self.active = [0; 12]
    }
    pub fn observe(&mut self, now: u64, s: Snapshot) -> bool {
        let valid = self.at != 0 && (20000..=45000).contains(&now.saturating_sub(self.at));
        let (mut vpn, mut remote) = (false, false);
        self.sessions = self.sessions.saturating_add(s.sessions);
        self.routed = self.routed.saturating_add(s.routed);
        self.vpn_seen = self
            .vpn_seen
            .saturating_add(s.links.iter().any(|l| l.vpn) as u32);
        self.active = [0; 12];
        if valid {
            for l in s.links.iter().filter(|l| l.vpn || l.remote) {
                if let Some(old) = self.previous.iter().find(|p| p.index == l.index) {
                    if l.busy(*old) {
                        vpn |= l.vpn;
                        remote |= l.remote && old.remote;
                        for (i, owner) in s.owners.iter().enumerate() {
                            if owner.1 == l.index && self.owners.contains(owner) {
                                self.active[i] = owner.0
                            }
                        }
                    }
                }
            }
        }
        self.at = now;
        self.owners = s.owners;
        self.previous = s.links;
        self.vpn_busy = self.vpn_busy.saturating_add(vpn as u32);
        self.remote_busy = self.remote_busy.saturating_add(remote as u32);
        if vpn || remote {
            self.until = now + 45000
        }
        vpn || remote
    }
}
#[cfg(history_probe)]
unsafe fn route_test() -> bool {
    // A route lookup against TEST-NET-1 never opens a socket. Offline hosts
    // can still exercise the parser and the loopback exclusion.
    let ip = u32::from_ne_bytes([192, 0, 2, 1]);
    let port = 445u16.to_be() as u32;
    let mut index = 0;
    let available =
        GetBestInterfaceEx([2, ip, 0, 0, 0, 0, 0].as_ptr(), &mut index) == 0 && index != 0;
    let mut snap = Snapshot {
        budget: 12,
        ..Default::default()
    };
    snap.tcp(
        &[2, 5, 0, 1, ip, port, 42, 5, 0, 1, 0x0100007f, port, 43],
        false,
    );
    snap.sessions == 1
        && snap.budget == 11
        && (!available || (snap.routed == 1 && snap.owners[0] == (42, index, 445)))
}
#[cfg(history_probe)]
pub(crate) fn tests() -> bool {
    if !unsafe { route_test() } {
        return false;
    }
    if !tunnel(53, b"Tailscale Tunnel") || !tunnel(131, b"") || tunnel(71, b"Wireless") {
        return false;
    }
    let mut w = Watch::default();
    for (i, (index, rx, tx, vpn, remote, want)) in [
        (1, 0, 0, true, false, false),
        (1, 65536, 0, true, false, false),
        (1, 131072, 2048, true, false, true),
        (2, 196608, 4096, false, true, false),
        (2, 262144, 8192, false, true, true),
        (2, 1, 1, false, true, false),
        (2, 2, 2, false, true, false),
        (2, 100000, 5000, false, false, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut s = Snapshot::default();
        s.links[0] = Link {
            index,
            change: 1,
            rx,
            tx,
            vpn,
            remote,
        };
        if remote {
            s.owners[0] = (42, index, 445)
        }
        if w.observe(1 + i as u64 * 22000, s) != want || w.owner(42) != (i == 4) || w.owner(43) {
            return false;
        }
    }
    let mut s = Snapshot::default();
    s.links[0] = Link {
        index: 2,
        change: 1,
        rx: 200000,
        tx: 10000,
        vpn: false,
        remote: true,
    };
    !w.observe(300000, s) && w.vpn_busy == 1 && w.remote_busy == 1
}
