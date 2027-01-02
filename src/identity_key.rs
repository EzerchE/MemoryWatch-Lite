//! Installation identity for eligible desktop programs. No file contents are read.
use super::*;

pub(super) type Token = [u8; 16];

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetFileInformationByHandle(file: H, info: *mut u32) -> i32;
}

// BY_HANDLE_FILE_INFORMATION consists of thirteen DWORDs. Ignore last access
// time, which can change when the program is opened.
#[inline(never)]
unsafe fn fingerprint(path: &[u16], info: [u32; 13], born: u64) -> Option<Token> {
    let created = info[1] as u64 | ((info[2] as u64) << 32);
    let written = info[5] as u64 | ((info[6] as u64) << 32);
    if info[0] & (0x10 | 0x400) != 0 || info[7] == 0 || (info[11] | info[12]) == 0
        || (info[8] | info[9]) == 0 || created == 0 || written == 0
        || created > born || written > born || path.is_empty() || path.len() > 512 {
        return None;
    }
    let mut input = [0u8; 1060];
    for (chunk, i) in input.chunks_exact_mut(4).zip([1,2,5,6,7,8,9,11,12]) {
        chunk.copy_from_slice(&info[i].to_le_bytes());
    }
    for (chunk, ch) in input[36..].chunks_exact_mut(2).zip(path) {
        chunk.copy_from_slice(&ch.to_le_bytes());
    }
    let hash = update::digest(&input[..36 + 2 * path.len()]).ok()?;
    let key: Token = hash[..16].try_into().ok()?;
    (key != [0; 16]).then_some(key)
}

unsafe fn read(path: &[u16], born: u64) -> Option<Token> {
    if path.last() != Some(&0) || path.len() < 2 { return None; }
    // FILE_READ_ATTRIBUTES, share read/write/delete, OPEN_EXISTING, OPEN_REPARSE_POINT.
    let file = CreateFileW(path.as_ptr(), 0x80, 7, 0, 3, 0x00200000, 0);
    if file == -1 { return None; }
    let mut info = [0; 13];
    let ok = GetFileInformationByHandle(file, info.as_mut_ptr()) != 0;
    CloseHandle(file);
    if !ok { return None; }
    fingerprint(&path[..path.len()-1], info, born)
}

#[inline(never)]
pub(super) unsafe fn token(h: H, born: u64, name: &[u8; 64]) -> Option<Token> {
    let mut path = [0; 512];
    let mut n = path.len() as u32;
    if QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut n) == 0
        || n as usize >= path.len() || !dynamic::location(&path[..n as usize], name)
        || times(h)?.0 != born { return None; }
    read(&path[..=n as usize], born)
}

#[cfg(history_probe)]
#[inline(never)]
pub(crate) unsafe fn fixture() -> Option<Token> {
    let mut path = [0u16; 512];
    let n = GetModuleFileNameW(0, path.as_mut_ptr(), 512) as usize;
    if n == 0 || n >= path.len() {return None;}
    let base = path[..n].iter().rposition(|&v| v == 92)? + 1;
    let name = tray::wide::<9>("Tray.exe");
    path.get_mut(base..base+9)?.copy_from_slice(&name);
    let file = read(&path[..base+9], u64::MAX)?;
    let info = [128,10,0,0,0,12,0,1,0,200,1,0,33];
    let a = tray::wide::<64>(r"C:\Program Files\Alpha\Reader.exe");
    let b = tray::wide::<64>(r"C:\Program Files\Bravo\Reader.exe");
    let first = fingerprint(&a, info, 100)?;
    if first == fingerprint(&b, info, 100)? || fingerprint(&a, info, 11).is_some() {return None;}
    for i in [1,5,7,9,12] {
        let mut other = info;
        other[i] += 1;
        if first == fingerprint(&a, other, 100)? {return None;}
    }
    let mut accessed = info;
    accessed[3] = 99;
    if fingerprint(&a, accessed, 100)? != first {return None;}
    Some(file)
}
