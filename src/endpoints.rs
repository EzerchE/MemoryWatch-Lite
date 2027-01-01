//! A local socket is a veto, not an attempt to infer what the connection does.
//! No network requests. Read only owner PIDs and release scratch pages immediately.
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
        if p == 0 || offline(p) {
            return false;
        }
    }
    true
}
