//! Native, one-shot update worker. Only the signed version determines the asset URL.
use super::*;
use core::ptr::null;
use tray::wide;
type Result<T> = core::result::Result<T, u32>;
type Path = [u16; 320];
type Digest = [u8; 32];
const LIMIT: usize = 4 * 1024 * 1024;
const BASE: &str = "/EzerchE/MemoryWatch-Lite/releases/";
const PIN: &[u8] = include_bytes!("../release.pub");
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetCommandLineW() -> *const u16;
    fn lstrlenW(p: *const u16) -> i32;
    fn GetExitCodeProcess(h: H, exit: *mut u32) -> i32;
    fn CreateProcessW(
        app: *const u16,
        cmd: *mut u16,
        pa: H,
        ta: H,
        inherit: i32,
        flags: u32,
        env: H,
        cwd: *const u16,
        si: *mut u64,
        pi: *mut H,
    ) -> i32;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> H;
    fn GetFileAttributesW(path: *const u16) -> u32;
    fn SetFileInformationByHandle(h: H, kind: u32, info: *const u32, len: u32) -> i32;
    fn Sleep(ms: u32);
}
#[link(name = "winhttp", kind = "raw-dylib")]
extern "system" {
    fn WinHttpOpen(agent: *const u16, access: u32, proxy: H, bypass: H, flags: u32) -> H;
    fn WinHttpSetTimeouts(h: H, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
    fn WinHttpConnect(h: H, host: *const u16, port: u16, reserved: u32) -> H;
    fn WinHttpOpenRequest(
        h: H,
        verb: H,
        path: *const u16,
        version: H,
        refer: H,
        accept: H,
        flags: u32,
    ) -> H;
    fn WinHttpSendRequest(
        h: H,
        header: H,
        len: u32,
        data: H,
        size: u32,
        total: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(h: H, unused: H) -> i32;
    fn WinHttpQueryHeaders(
        h: H,
        level: u32,
        name: H,
        buf: *mut u32,
        size: *mut u32,
        index: H,
    ) -> i32;
    fn WinHttpReadData(h: H, buf: *mut u8, len: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: H) -> i32;
}
#[link(name = "bcrypt", kind = "raw-dylib")]
extern "system" {
    fn BCryptOpenAlgorithmProvider(h: *mut H, alg: *const u16, provider: H, flags: u32) -> i32;
    fn BCryptCloseAlgorithmProvider(h: H, flags: u32) -> i32;
    fn BCryptHash(h: H, key: H, kl: u32, data: *const u8, n: u32, out: *mut u8, m: u32) -> i32;
    fn BCryptImportKeyPair(
        h: H,
        import: H,
        kind: *const u16,
        key: *mut H,
        blob: *const u8,
        n: u32,
        flags: u32,
    ) -> i32;
    fn BCryptVerifySignature(
        key: H,
        padding: *const *const u16,
        hash: *const u8,
        n: u32,
        sig: *const u8,
        m: u32,
        flags: u32,
    ) -> i32;
    fn BCryptDestroyKey(h: H) -> i32;
}
#[link(name = "crypt32", kind = "raw-dylib")]
extern "system" {
    fn CryptStringToBinaryA(
        text: *const u8,
        n: u32,
        flags: u32,
        out: *mut u8,
        size: *mut u32,
        skip: H,
        kind: H,
    ) -> i32;
}
#[link(name = "version", kind = "raw-dylib")]
extern "system" {
    fn GetFileVersionInfoSizeW(path: *const u16, unused: *mut u32) -> u32;
    fn GetFileVersionInfoW(path: *const u16, unused: u32, size: u32, data: *mut u8) -> i32;
    fn VerQueryValueW(data: *const u8, sub: *const u16, ptr: *mut *const u32, n: *mut u32) -> i32;
}
struct Handle(H);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn handle(h: H) -> Result<Handle> {
    if h == 0 || h == -1 {
        Err(12)
    } else {
        Ok(Handle(h))
    }
}
struct Http(H);
impl Drop for Http {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn http(h: H) -> Result<Http> {
    if h == 0 {
        Err(21)
    } else {
        Ok(Http(h))
    }
}
struct Space(*mut u8);
impl Space {
    unsafe fn new(n: usize) -> Result<Self> {
        let p = pool_alloc(0, n, 0x3000, 4);
        if p.is_null() {
            Err(14)
        } else {
            Ok(Self(p))
        }
    }
}
impl Drop for Space {
    fn drop(&mut self) {
        unsafe {
            VirtualFree(self.0 as usize, 0, 0x8000);
        }
    }
}
fn fmt<const N: usize>(args: core::fmt::Arguments) -> [u16; N] {
    let mut buf = [0; 256];
    let mut text = Text {
        buf: &mut buf,
        len: 0,
    };
    let _ = text.write_fmt(args);
    wide(core::str::from_utf8(&text.buf[..text.len]).unwrap_or(""))
}
unsafe fn download(path: &[u16], out: &mut [u8]) -> Result<usize> {
    let s = http(WinHttpOpen(
        wide::<32>("MemoryWatch-Lite").as_ptr(),
        0,
        0,
        0,
        0,
    ))?;
    if WinHttpSetTimeouts(s.0, 6000, 8000, 8000, 15000) == 0 {
        return Err(21);
    }
    let c = http(WinHttpConnect(
        s.0,
        wide::<16>("github.com").as_ptr(),
        443,
        0,
    ))?;
    // Secure GET. WinHTTP's default redirect policy refuses HTTPS to HTTP.
    let r = http(WinHttpOpenRequest(
        c.0,
        0,
        path.as_ptr(),
        0,
        0,
        0,
        0x00800000 | 0x100,
    ))?;
    let (mut status, mut size) = (0, 4);
    if WinHttpSendRequest(r.0, 0, 0, 0, 0, 0, 0) == 0
        || WinHttpReceiveResponse(r.0, 0) == 0
        || WinHttpQueryHeaders(r.0, 0x20000013, 0, &mut status, &mut size, 0) == 0
        || status != 200
    {
        return Err(22);
    }
    let start = GetTickCount64();
    let mut pos = 0;
    loop {
        if pos == out.len() || GetTickCount64() - start > 45000 {
            return Err(23);
        }
        let mut n = 0;
        if WinHttpReadData(
            r.0,
            out[pos..].as_mut_ptr(),
            (out.len() - pos).min(16384) as u32,
            &mut n,
        ) == 0
        {
            return Err(22);
        }
        if n == 0 {
            return Ok(pos);
        }
        pos += n as usize;
    }
}
pub(crate) unsafe fn digest(b: &[u8]) -> Result<Digest> {
    let mut alg = 0;
    if BCryptOpenAlgorithmProvider(&mut alg, wide::<12>("SHA256").as_ptr(), 0, 0) != 0 {
        return Err(24);
    }
    let mut out = [0; 32];
    let ok = BCryptHash(alg, 0, 0, b.as_ptr(), b.len() as u32, out.as_mut_ptr(), 32) == 0;
    BCryptCloseAlgorithmProvider(alg, 0);
    if ok {
        Ok(out)
    } else {
        Err(24)
    }
}
unsafe fn decode(b: &[u8], out: &mut [u8]) -> bool {
    let mut len = 384;
    b.len() == 512
        && out.len() == 384
        && b.iter()
            .all(|v| v.is_ascii_alphanumeric() || b"+/".contains(v))
        && CryptStringToBinaryA(b.as_ptr(), 512, 1, out.as_mut_ptr(), &mut len, 0, 0) != 0
        && len == 384
}
#[inline(never)]
unsafe fn verify(body: &[u8], sig: &[u8], pin: &[u8]) -> Result<()> {
    let hash = digest(body)?;
    let mut blob = [0u8; 411];
    // BCRYPT_RSAPUBLIC_BLOB, 3072-bit modulus, exponent 65537.
    blob[..16].copy_from_slice(b"RSA1\0\x0c\0\0\x03\0\0\0\x80\x01\0\0");
    blob[24..27].copy_from_slice(&[1, 0, 1]);
    let mut signature = [0; 384];
    if !decode(pin, &mut blob[27..]) || !decode(sig, &mut signature) {
        return Err(25);
    }
    let (mut alg, mut key) = (0, 0);
    if BCryptOpenAlgorithmProvider(&mut alg, wide::<8>("RSA").as_ptr(), 0, 0) != 0 {
        return Err(25);
    }
    let padding = wide::<12>("SHA256");
    let ok = BCryptImportKeyPair(
        alg,
        0,
        wide::<24>("RSAPUBLICBLOB").as_ptr(),
        &mut key,
        blob.as_ptr(),
        411,
        0,
    ) == 0
        && BCryptVerifySignature(
            key,
            &padding.as_ptr(),
            hash.as_ptr(),
            32,
            signature.as_ptr(),
            384,
            2,
        ) == 0;
    if key != 0 {
        BCryptDestroyKey(key);
    }
    BCryptCloseAlgorithmProvider(alg, 0);
    if ok {
        Ok(())
    } else {
        Err(25)
    }
}
type Version = [u16; 3];
fn version(s: &str) -> Result<Version> {
    let mut parts = s.split('.');
    let mut v = [0; 3];
    for x in &mut v {
        let p = parts.next().ok_or(26u32)?;
        if p.is_empty()
            || p.len() > 4
            || p.len() > 1 && p.starts_with('0')
            || !p.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(26);
        }
        *x = p.parse().map_err(|_| 26u32)?;
    }
    if parts.next().is_some() {
        return Err(26);
    }
    Ok(v)
}
unsafe fn manifest(b: &[u8], pin: &[u8]) -> Result<(Version, Digest)> {
    if b.len() < 590 || b.len() > 2048 || !b.is_ascii() {
        return Err(26);
    }
    let s = core::str::from_utf8(b).map_err(|_| 26u32)?;
    let (body, sig) = s.rsplit_once('|').ok_or(26u32)?;
    let (v, hex) = body
        .strip_prefix("MWL2|windows-x64|")
        .and_then(|s| s.split_once('|'))
        .ok_or(26u32)?;
    let v = version(v)?;
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'A'..=b'F'))
    {
        return Err(26);
    }
    verify(body.as_bytes(), sig.as_bytes(), pin)?;
    let mut sum = [0; 32];
    for i in 0..32 {
        sum[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| 26u32)?;
    }
    Ok((v, sum))
}
unsafe fn image_version(path: &Path, v: Version) -> bool {
    let n = GetFileVersionInfoSizeW(path.as_ptr(), &mut 0);
    if n == 0 || n > 65536 {
        return false;
    }
    let Ok(buf) = Space::new(n as usize) else {
        return false;
    };
    let mut p = null();
    let mut size = 0;
    GetFileVersionInfoW(path.as_ptr(), 0, n, buf.0) != 0
        && VerQueryValueW(buf.0, wide::<3>("\\").as_ptr(), &mut p, &mut size) != 0
        && size >= 52
        && *p == 0xfeef04bd
        && *p.add(4) == ((v[0] as u32) << 16 | v[1] as u32)
        && *p.add(5) == (v[2] as u32) << 16
}

unsafe fn module() -> Result<Path> {
    let mut path = [0; 320];
    let n = GetModuleFileNameW(0, path.as_mut_ptr(), 320) as usize;
    if n < 4 || n >= 260 || path[1] != 58 || path[2] != 92 {
        return Err(27);
    }
    Ok(path)
}
fn suffix(path: &Path, end: &str) -> Result<Path> {
    let n = path.iter().position(|&v| v == 0).ok_or(27u32)?;
    if n + end.len() >= 320 {
        return Err(27);
    }
    let mut out = *path;
    for (i, c) in end.encode_utf16().enumerate() {
        out[n + i] = c;
    }
    Ok(out)
}
unsafe fn read_image(path: &Path) -> Result<(Handle, Digest)> {
    locked(path, 0)
}
unsafe fn locked(path: &Path, extra: u32) -> Result<(Handle, Digest)> {
    if GetFileAttributesW(path.as_ptr()) & 0x410 != 0 {
        return Err(27);
    }
    let file = handle(CreateFileW(
        path.as_ptr(),
        0x80000000 | extra,
        1,
        0,
        3,
        0x00200000,
        0,
    ))?;
    let mut len = 0;
    if GetFileSizeEx(file.0, &mut len) == 0 || !(1024..=LIMIT as i64).contains(&len) {
        return Err(28);
    }
    let mem = Space::new(len as usize)?;
    let mut n = 0;
    if ReadFile(file.0, mem.0, len as u32, &mut n, 0) == 0 || n != len as u32 {
        return Err(28);
    }
    Ok((
        file,
        digest(core::slice::from_raw_parts(mem.0, n as usize))?,
    ))
}
#[inline(never)]
unsafe fn spawn(path: &Path, args: &[u16]) -> Result<(Handle, u32)> {
    let mut cmd = [0u16; 512];
    let n = path.iter().position(|&x| x == 0).ok_or(27u32)?;
    let m = args.iter().position(|&x| x == 0).unwrap_or(args.len());
    if n + m + 4 >= cmd.len() {
        return Err(27);
    }
    cmd[0] = 34;
    cmd[1..1 + n].copy_from_slice(&path[..n]);
    cmd[n + 1] = 34;
    cmd[n + 2] = 32;
    cmd[n + 3..n + 3 + m].copy_from_slice(&args[..m]);
    let mut si = [0u64; 13];
    si[0] = 104;
    let mut pi = [0isize; 3];
    if CreateProcessW(
        path.as_ptr(),
        cmd.as_mut_ptr(),
        0,
        0,
        0,
        0x08000000,
        0,
        null(),
        si.as_mut_ptr(),
        pi.as_mut_ptr(),
    ) == 0
    {
        return Err(29);
    }
    CloseHandle(pi[1]);
    Ok((Handle(pi[0]), pi[2] as u32))
}
fn event(pid: u32) -> [u16; 64] {
    fmt(format_args!(r"Local\MWL.Ready.{}", pid))
}
pub unsafe fn ready() -> H {
    CreateEventW(0, 0, 0, event(GetCurrentProcessId()).as_ptr())
}
unsafe fn exited(h: H, ms: u32) -> bool {
    let mut code = 99;
    WaitForSingleObject(h, ms) == 0 && GetExitCodeProcess(h, &mut code) != 0 && code == 0
}
pub unsafe fn launch(silent: bool) -> bool {
    let Ok(path) = module() else {
        return false;
    };
    let arg = fmt::<64>(format_args!(
        "--{} {}",
        if silent { "auto" } else { "update" },
        GetCurrentProcessId()
    ));
    let Ok((child, _)) = spawn(&path, &arg) else {
        return false;
    };
    if cfg!(launcher_probe) {
        return exited(child.0, 10000);
    }
    true
}
unsafe fn start_verified(path: &Path, hash: Digest, args: &[u16]) -> Result<(Handle, u32)> {
    let (_lock, actual) = read_image(path)?;
    if actual != hash {
        return Err(31);
    }
    spawn(path, args)
}
#[inline(never)]
unsafe fn stage(path: &Path, image: &[u8], v: Version, sum: Digest) -> Result<()> {
    if !(1024..=LIMIT).contains(&image.len()) || digest(image)? != sum {
        return Err(32);
    }
    let f = handle(CreateFileW(path.as_ptr(), 0x40000000, 0, 0, 1, 0x80, 0))?;
    let mut n = 0;
    let ok = WriteFile(f.0, image.as_ptr(), image.len() as u32, &mut n, 0) != 0
        && n == image.len() as u32
        && FlushFileBuffers(f.0) != 0;
    drop(f);
    if ok && read_image(path).is_ok_and(|(_, h)| h == sum) && image_version(path, v) {
        return Ok(());
    }
    DeleteFileW(path.as_ptr());
    Err(33)
}
fn tag(pid: u32, ext: &str) -> [u16; 48] {
    fmt(format_args!(".mwl-{}.{}", pid, ext))
}
fn tagged(path: &Path, pid: u32, ext: &str) -> Result<Path> {
    let mut out = *path;
    let n = out.iter().position(|&x| x == 0).ok_or(27u32)?;
    if n + 48 > 320 {
        return Err(27);
    }
    out[n..n + 48].copy_from_slice(&tag(pid, ext));
    Ok(out)
}
unsafe fn request_stop(pid: u32, owner: H) -> Result<()> {
    let signal = handle(OpenEventW(2, 0, event(pid).as_ptr()))?;
    if WaitForSingleObject(owner, 0) != 258 || SetEvent(signal.0) == 0 || !exited(owner, 15000) {
        return Err(34);
    }
    Ok(())
}
#[inline(never)]
unsafe fn restart(path: &Path, hash: Digest, old: Digest, rollback: bool) -> Result<()> {
    if rollback {
        return Err(35);
    }
    let mut b = [0; 128];
    let mut t = Text {
        buf: &mut b,
        len: 0,
    };
    let _ = write!(t, "--prune {} ", GetCurrentProcessId());
    for v in old {
        let _ = write!(t, "{:02X}", v);
    }
    let _ = write!(t, " --resume");
    let args = wide::<128>(core::str::from_utf8(&t.buf[..t.len]).unwrap());
    let (child, pid) = start_verified(path, hash, &args)?;
    for _ in 0..100 {
        if WaitForSingleObject(child.0, 100) == 0 {
            return Err(35);
        }
        if let Ok(_signal) = handle(OpenEventW(0x100000, 0, event(pid).as_ptr())) {
            return match WaitForSingleObject(child.0, 750) {
                258 => Ok(()),
                0 => Err(35),
                _ => Err(36),
            };
        }
    }
    Err(36) // Uncertain startup. Never replace a running child.
}
#[inline(never)]
unsafe fn install(
    pid: u32,
    owner: H,
    path: &Path,
    image: &[u8],
    v: Version,
    sum: Digest,
    rollback: bool,
) -> Result<()> {
    let id = GetCurrentProcessId();
    let tmp = tagged(path, id, "new")?;
    let bak = tagged(path, id, "bak")?;
    let old = read_image(path)?.1;
    stage(&tmp, image, v, sum)?;
    let res = replace(pid, owner, path, &tmp, &bak, old, sum, rollback);
    if res.is_err() && read_image(&tmp).is_ok_and(|(_, d)| d == sum) {
        DeleteFileW(tmp.as_ptr());
    }
    res
}
#[inline(never)]
unsafe fn replace(
    pid: u32,
    owner: H,
    path: &Path,
    tmp: &Path,
    bak: &Path,
    old: Digest,
    sum: Digest,
    rollback: bool,
) -> Result<()> {
    request_stop(pid, owner)?;
    let resume = wide::<16>("--resume");
    if read_image(path)?.1 != old {
        return Err(37);
    }
    if MoveFileExW(path.as_ptr(), bak.as_ptr(), 8) == 0 {
        start_verified(path, old, &resume)?;
        return Err(37);
    }
    if MoveFileExW(tmp.as_ptr(), path.as_ptr(), 8) != 0 {
        match restart(path, sum, old, rollback) {
            Ok(()) => return Ok(()),
            Err(36) => return Err(36),
            _ => {}
        }
        if read_image(path)?.1 != sum || MoveFileExW(path.as_ptr(), tmp.as_ptr(), 8) == 0 {
            return Err(38);
        }
    }
    if read_image(bak)?.1 != old || MoveFileExW(bak.as_ptr(), path.as_ptr(), 8) == 0 {
        return Err(38);
    }
    start_verified(path, old, &resume)?;
    Err(35)
}

unsafe fn args() -> &'static [u16] {
    let p = GetCommandLineW();
    let cmd = core::slice::from_raw_parts(p, lstrlenW(p) as usize);
    let n = if cmd.first() == Some(&34) {
        cmd[1..].iter().position(|&v| v == 34).map(|v| v + 2)
    } else {
        cmd.iter().position(|&v| v == 32)
    };
    let Some(n) = n else {
        return &[];
    };
    let rest = &cmd[n..];
    &rest[rest.iter().take_while(|&&v| v == 32).count()..]
}
fn number(s: &[u16]) -> Option<u32> {
    if s.is_empty() || s.len() > 10 {
        return None;
    }
    let mut n = 0u32;
    for &c in s {
        if !(48..=57).contains(&c) {
            return None;
        }
        n = n.checked_mul(10)?.checked_add((c - 48) as u32)?;
    }
    (n != 0).then_some(n)
}
pub unsafe fn pruning() -> bool {
    starts(args(), "--prune ")
}
// Delete only a matching, versioned worker backup beside this image after handoff.
#[inline(never)]
pub unsafe fn prune() {
    let mut parts = args().split(|&v| v == 32);
    if !parts.next().is_some_and(|s| eq(s, "--prune")) {
        return;
    }
    let Some(pid) = parts.next().and_then(number) else {
        return;
    };
    let Some(hex) = parts.next().filter(|s| s.len() == 64) else {
        return;
    };
    if !parts.next().is_some_and(|s| eq(s, "--resume")) || parts.next().is_some() {
        return;
    }
    if let Ok(p) = handle(OpenProcess(0x100000, 0, pid)) {
        if WaitForSingleObject(p.0, 0) != 0 {
            return;
        }
    }
    let Ok(path) = module().and_then(|p| tagged(&p, pid, "bak")) else {
        return;
    };
    if let Ok((f, actual)) = locked(&path, 0x10000) {
        let digits = b"0123456789ABCDEF";
        if actual.iter().enumerate().all(|(i, b)| {
            hex[i * 2] == digits[(b >> 4) as usize] as u16
                && hex[i * 2 + 1] == digits[(b & 15) as usize] as u16
        }) {
            SetFileInformationByHandle(f.0, 4, &1, 4);
        }
    }
}
#[inline(never)]
#[cfg_attr(not(qa), allow(unused_mut))]
unsafe fn worker(pid: u32) -> Result<bool> {
    if cfg!(launcher_probe) {
        return Ok(false);
    }
    let path = module()?;
    let owner = handle(OpenProcess(0x101000, 0, pid))?;
    let mut target = [0; 320];
    let mut n = 320;
    if QueryFullProcessImageNameW(owner.0, 0, target.as_mut_ptr(), &mut n) == 0
        || target != path
        || !ends(&target[..n as usize], r"\MemoryWatchLite.exe")
    {
        return Err(40);
    }
    let lock = fmt::<64>(format_args!(r"Local\MWL.Update.{}", pid));
    let _lock = handle(CreateEventW(0, 1, 0, lock.as_ptr()))?;
    if GetLastError() == 183 {
        return Err(41);
    }
    let mut b = [0; 1024];
    let mut pin = PIN;
    let mut local = version(env!("MWL_VERSION"))?;
    let mut rollback = false;
    #[cfg(qa)]
    let mut qa_pin = [0; 512];
    #[cfg(qa)]
    let fixture = qa_fixture(&path);
    #[cfg(not(qa))]
    let fixture = false;
    let size = if fixture {
        #[cfg(qa)]
        {
            let p = qa_file(&path, ".pin", &mut qa_pin)?;
            pin = &qa_pin[..p];
            if !ends(args(), " same") {
                local = [0, 0, 1];
            }
            rollback = ends(args(), " rollback");
            qa_file(&path, ".mwl-test", &mut b)?
        }
        #[cfg(not(qa))]
        {
            return Err(40);
        }
    } else {
        download(
            &fmt::<144>(format_args!("{}latest/download/update-v2.txt", BASE)),
            &mut b,
        )?
    };
    let (v, sum) = manifest(&b[..size], pin)?;
    if v <= local {
        return Ok(false);
    }
    let buf = Space::new(LIMIT + 1)?;
    let bytes = core::slice::from_raw_parts_mut(buf.0, LIMIT + 1);
    let len = if fixture {
        #[cfg(qa)]
        {
            qa_file(&path, ".image", bytes)?
        }
        #[cfg(not(qa))]
        {
            return Err(40);
        }
    } else {
        download(
            &fmt::<160>(format_args!(
                "{}download/v{}.{}.{}/MemoryWatchLite.exe",
                BASE, v[0], v[1], v[2]
            )),
            bytes,
        )?
    };
    install(pid, owner.0, &path, &bytes[..len], v, sum, rollback)?;
    Ok(true)
}
#[cfg(qa)]
unsafe fn qa_fixture(path: &Path) -> bool {
    let n = path.iter().position(|&c| c == 0).unwrap_or(0);
    path[..n].windows(17).any(|v| eq(v, r"\dist\qa\upgrade-"))
}
#[cfg(qa)]
unsafe fn qa_file(path: &Path, suffix_name: &str, b: &mut [u8]) -> Result<usize> {
    let name = suffix(path, suffix_name)?;
    let f = handle(CreateFileW(name.as_ptr(), 0x80000000, 1, 0, 3, 0x80, 0))?;
    let mut n = 0;
    if ReadFile(f.0, b.as_mut_ptr(), b.len() as u32, &mut n, 0) == 0 {
        return Err(43);
    }
    Ok(n as usize)
}
unsafe fn probe(full: bool) -> Result<()> {
    let mut raw = [0; 1024];
    let size = download(
        &fmt::<144>(format_args!("{}latest/download/update-v2.txt", BASE)),
        &mut raw,
    )?;
    let (v, sum) = manifest(&raw[..size], PIN)?;
    if full {
        if v != version(env!("MWL_VERSION"))? {
            return Err(44);
        }
        let space = Space::new(LIMIT + 1)?;
        let bytes = core::slice::from_raw_parts_mut(space.0, LIMIT + 1);
        let n = download(
            &fmt::<160>(format_args!(
                "{}download/v{}.{}.{}/MemoryWatchLite.exe",
                BASE, v[0], v[1], v[2]
            )),
            bytes,
        )?;
        if n > LIMIT || digest(&bytes[..n])? != sum || read_image(&module()?)?.1 != sum {
            return Err(45);
        }
    }
    Ok(())
}
pub unsafe fn dispatch(services: &mut services::Monitor) -> Option<u32> {
    let command = args();
    if eq(command, "--service-report") {
        return Some(services.report_once(None));
    }
    if eq(command, "--verify-release") || eq(command, "--check-only") {
        return Some(probe(eq(command, "--verify-release")).err().unwrap_or(0));
    }
    let mut parts = command.split(|&v| v == 32);
    let verb = parts.next()?;
    #[cfg(qa)]
    if eq(verb, "--measure") {
        let (Some(pid), Some(sec)) = (parts.next().and_then(number), parts.next().and_then(number))
        else {
            return Some(80);
        };
        return Some(sampler::measure(pid, sec));
    }
    if eq(verb, "--service-report") {
        let Some(n) = parts.next().and_then(number) else {
            return Some(40);
        };
        if n > 256 || parts.next().is_some() {
            return Some(40);
        }
        return Some(services.report_once(Some(n)));
    }
    let silent = eq(verb, "--auto");
    if !silent && !eq(verb, "--update") {
        return None;
    }
    let Some(pid) = parts.next().and_then(number) else {
        return Some(40);
    };
    let result = worker(pid);
    if !silent && !cfg!(qa) {
        match result {
            Ok(false) => {
                setup::message(
                    0,
                    loc!(
                        "No newer signed release is available.",
                        "Daha yeni imzalı bir sürüm bulunamadı."
                    ),
                    false,
                );
            }
            Err(_) => {
                setup::message(0,loc!("Update failed or startup was not confirmed. Check the connection, file permissions and any backup beside the EXE.","Güncelleme başarısız oldu veya açılış doğrulanamadı. Bağlantıyı, dosya izinlerini ve EXE yanındaki yedeği kontrol edin."),false);
            }
            _ => {}
        }
    }
    Some(result.err().unwrap_or(0))
}
pub unsafe fn admin_report(w: H, measured: u32, hosts: u32) {
    if measured >= hosts {
        return;
    }
    if cfg!(qa) {
        return;
    }
    let Ok(path) = module() else {
        return;
    };
    if setup::ShellExecuteW(
        w,
        wide::<12>("runas").as_ptr() as usize,
        path.as_ptr(),
        fmt::<40>(format_args!("--service-report {}", measured)).as_ptr() as usize,
        0,
        1,
    ) <= 32
        && GetLastError() != 1223
    {
        setup::message(
            w,
            loc!(
                "Could not open the read-only administrator report.",
                "Salt okunur yönetici raporu açılamadı."
            ),
            false,
        );
    }
}
