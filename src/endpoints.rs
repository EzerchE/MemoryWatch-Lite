//! A local socket is a veto, not an attempt to infer what the connection does.
//! No network requests. Compare temporary endpoint tuples and release scratch pages immediately.
use super::*;
#[link(name = "iphlpapi", kind = "raw-dylib")]
extern "system" {
    fn GetExtendedTcpTable(
        buf: *mut u8,
        size: *mut u32,
        sort: i32,
        family: u32,
        class: u32,
        reserved: u32,
    ) -> u32;
    fn GetExtendedUdpTable(
        buf: *mut u8,
        size: *mut u32,
        sort: i32,
        family: u32,
        class: u32,
        reserved: u32,
    ) -> u32;
}
const LIMIT: usize = 128 * 1024;
// OWNER_PID rows have DWORD alignment and end with the owner PID.
fn clear(rows: &[u32], stride: usize, id: u32) -> bool {
    let Some((&count, data)) = rows.split_first() else {
        return false;
    };
    id != 0
        && count as usize <= data.len() / stride
        && data
            .chunks_exact(stride)
            .take(count as usize)
            .all(|r| r[stride - 1] != id)
}
unsafe fn check(buf: *mut u8, id: u32) -> bool {
    for (tcp, family, stride) in [(true, 2, 6), (true, 23, 14), (false, 2, 3), (false, 23, 7)] {
        let mut len = LIMIT as u32;
        let status = if tcp {
            GetExtendedTcpTable(buf, &mut len, 0, family, 5, 0)
        } else {
            GetExtendedUdpTable(buf, &mut len, 0, family, 1, 0)
        };
        if status != 0
            || len as usize > LIMIT
            || !clear(
                core::slice::from_raw_parts(buf.cast(), len as usize / 4),
                stride,
                id,
            )
        {
            return false;
        }
    }
    true
}
pub(super) unsafe fn offline(id: u32) -> bool {
    let buf = pool_alloc(0, LIMIT, 0x3000, 4);
    if buf.is_null() {
        return false;
    }
    let ok = check(buf, id);
    VirtualFree(buf as usize, 0, 0x8000) != 0 && ok
}
#[cfg(bg_probe)]
pub(super) unsafe fn tests(id: u32) -> bool {
    for stride in [6, 14, 3, 7] {
        let mut data = [0u32; 29];
        data[0] = 2;
        data[stride * 2] = 777;
        if clear(&data, stride, 777)
            || !clear(&data, stride, 888)
            || clear(&data[..2 * stride], stride, 888)
        {
            return false;
        }
    }
    if !offline(id) {
        return false;
    }
    if automatic_probe() {
        let mut v = [0; 12];
        let n = setup::GetEnvironmentVariableW(
            wide::<32>("MWL_SOCKET_FIXTURE").as_ptr(),
            v.as_mut_ptr(),
            12,
        );
        if n == 0 || n > 10 {
            return false;
        }
        let mut p = 0u32;
        for &c in &v[..n as usize] {
            if !(48..=57).contains(&c) {
                return false;
            }
            p = p.saturating_mul(10).saturating_add((c - 48) as u32);
        }
        let n = setup::GetEnvironmentVariableW(
            wide::<32>("MWL_PEER_FIXTURE").as_ptr(),
            v.as_mut_ptr(),
            12,
        );
        if n == 0 || n > 10 {
            return false;
        }
        let mut peer = 0u32;
        for &c in &v[..n as usize] {
            peer = peer.saturating_mul(10).saturating_add((c - 48) as u32);
        }
        if p == 0
            || offline(p)
            || Links::snapshot(&mut None).and_then(|l| l.via(p, peer, |_| false)) != Some(0)
        {
            return false;
        }
    }
    true
}

// Only established, reciprocal loopback rows. Keep no addresses or ports.
#[derive(Default)]
pub(crate) struct Links {
    edges: [(u32, u32); 32],
    n: usize,
}
impl Links {
    pub(crate) fn neighbors(&self, id: u32) -> impl Iterator<Item = u32> + '_ {
        self.edges[..self.n].iter().filter_map(move |&(a, b)| {
            if a == id {
                Some(b)
            } else if b == id {
                Some(a)
            } else {
                None
            }
        })
    }
    fn collect(&mut self, table: &[u32], v6: bool) -> bool {
        let Some((&n, data)) = table.split_first() else {
            return false;
        };
        let (stride, offset, half, state) = if v6 { (14, 0, 6, 12) } else { (6, 1, 2, 0) };
        if n as usize > data.len() / stride {
            return false;
        }
        let rows = data.chunks_exact(stride).take(n as usize);
        let mut budget = 64;
        for r in rows.clone() {
            let a = r[stride - 1];
            if a == 0 || r[state] != 5 {
                continue;
            }
            let local = &r[offset..offset + half];
            let remote = &r[offset + half..offset + 2 * half];
            let loopback = |s: &[u32]| {
                if v6 {
                    s[..5] == [0, 0, 0, 0x01000000, 0]
                } else {
                    s[0] & 255 == 127
                }
            };
            if !loopback(local) || !loopback(remote) || local >= remote {
                continue;
            }
            if budget == 0 {
                return false;
            }
            budget -= 1;
            let mut reverse = rows.clone().filter(|s| {
                s[state] == 5
                    && &s[offset..offset + half] == remote
                    && &s[offset + half..offset + 2 * half] == local
            });
            let Some(s) = reverse.next() else { continue };
            let b = s[stride - 1];
            if b == 0 || a == b || reverse.next().is_some() || self.neighbors(a).any(|id| id == b) {
                continue;
            }
            if self.n == self.edges.len() {
                return false;
            }
            self.edges[self.n] = (a, b);
            self.n += 1;
        }
        true
    }
    pub(crate) unsafe fn snapshot(routes: &mut Option<routes::Snapshot>) -> Option<Self> {
        let buf = pool_alloc(0, LIMIT, 0x3000, 4);
        if buf.is_null() {
            return None;
        }
        let mut links = Self::default();
        let mut sample = routes::Snapshot::read(buf, LIMIT);
        let ok = [2, 23].into_iter().all(|family| {
            let mut len = LIMIT as u32;
            if GetExtendedTcpTable(buf, &mut len, 0, family, 5, 0) != 0 || len as usize > LIMIT {
                return false;
            }
            let rows = core::slice::from_raw_parts(buf.cast(), len as usize / 4);
            if let Some(s) = sample.as_mut() {
                s.tcp(rows, family == 23)
            }
            links.collect(rows, family == 23)
        });
        VirtualFree(buf as usize, 0, 0x8000);
        if ok {
            *routes = sample
        }
        ok.then_some(links)
    }
    pub(crate) fn via(
        &self,
        front: u32,
        app: u32,
        mut dedicated: impl FnMut(u32) -> bool,
    ) -> Option<u32> {
        if front == app {
            return None;
        }
        if self.neighbors(front).any(|id| id == app) {
            return Some(0);
        }
        self.neighbors(front)
            .find(|&host| self.neighbors(app).any(|id| id == host) && dedicated(host))
    }
}
#[cfg(history_probe)]
pub(crate) fn link_tests() -> bool {
    let ip = 0x0100007f;
    let rows = [
        4, 5, ip, 1, ip, 2, 11, 5, ip, 2, ip, 1, 22, 5, ip, 3, ip, 4, 22, 5, ip, 4, ip, 3, 33,
    ];
    let mut l = Links::default();
    if !l.collect(&rows, false)
        || l.via(11, 22, |_| false) != Some(0)
        || l.via(11, 33, |h| h == 22) != Some(22)
        || l.via(11, 33, |_| false).is_some()
        || l.collect(&rows[..24], false)
    {
        return false;
    }
    let mut v = [0; 29];
    v[0] = 2;
    for (i, p, q) in [(1, 1, 2), (15, 2, 1)] {
        v[i + 3] = 0x01000000;
        v[i + 9] = 0x01000000;
        v[i + 5] = p;
        v[i + 11] = q;
        v[i + 12] = 5;
        v[i + 13] = p;
    }
    if !l.collect(&v, true) || l.via(1, 2, |_| false) != Some(0) {
        return false;
    }
    v[13] = 2;
    let mut empty = Links::default();
    empty.collect(&v, true) && empty.n == 0
}
