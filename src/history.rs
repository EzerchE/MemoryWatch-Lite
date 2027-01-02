//! Bounded user-local aggregates. Never execute startup commands.
use super::*;
use tray::wide;
const HKCU: H = -2147483647;
const PATH: &str = if cfg!(qa) {
    r"Software"
} else {
    r"Software\MemoryWatchLite"
};
const VALUE: &str = if cfg!(qa) {
    "MemoryWatchLite.Test.Habits.v17"
} else {
    "HabitsV1"
};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
// Stable slots. Restrict recommendations to optional media and game clients.
const CLIENTS: [(&str, &str); 6] = [
    ("Steam", "steam"),
    ("Spotify", "spotify"),
    ("EpicGamesLauncher", "epicgameslauncher"),
    ("GOG Galaxy", "galaxyclient"),
    ("Battle.net", "battle.net"),
    ("EA Desktop", "eadesktop"),
];
const LEGACY: usize = 864;
const SCORES_END: usize = 847 + background::COUNT;
const DAILY: usize = SCORES_END + 3 * (background::COUNT - 10);
const POWER: usize = DAILY + followup::BYTES;
const OLD: usize = POWER + 4;
const V34: usize = OLD + 16;
const BOOT: usize = V34 - 4;
const V37: usize = V34 + startup::BYTES;
const PROFILES: usize = V37 - 4;
const V40: usize = V37 + background::profiles::BYTES;
const INSTALLED: usize = V40 - 4;
const V41: usize = V40 + 256;
const V42: usize = V40 + background::profiles::EXTRA_BYTES;
const RETURNS: usize = V42 - 4;
const V45: usize = V42 + background::profiles::RETURN_BYTES;
const DISK: usize = V45 - 4;
const REUSE: usize = DISK + 12;
const V51: usize = REUSE + 24 * 8 + 4;
const COMPARE: usize = V51 - 4;
const V52: usize = V51 + 164;
const HEAT: usize = V52 - 4;
const V57:usize=V52+heat::LEGACY;
const V59:usize=V52+heat::BYTES;
const COOL:usize=V59-4;
const V62:usize=V59+16*background::COUNT;
const GROUPS:usize=V62-4;
const V66:usize=V62+448;
const V67:usize=V66+64;
const V68:usize=V67+64;
const LEN:usize=V62+evidence::families::BYTES;
fn intact(b: &[u8]) -> bool {
    let n = b.len();
    ((n == LEGACY && b[..4] == *b"MW17")
        || (n == V34 && b[..4] == *b"MW34")
        || (n == V37 && b[..4] == *b"MW37")
        || (n == V40 && b[..4] == *b"MW40")
        || (n == V41 && b[..4] == *b"MW41")
        || (n == V42 && b[..4] == *b"MW42")
        || (n == V51 && b[..4] == *b"MW51")
        || (n == V52 && b[..4] == *b"MW52")
        || (n == V57 && b[..4] == *b"MW57")
        || (n == V59 && b[..4] == *b"MW59")
        || (n == V62 && b[..4] == *b"MW62")
        || (n == V66 && b[..4] == *b"MW66")
        || (n == V67 && b[..4] == *b"MW67")
        || (n == V68 && b[..4] == *b"MW68")
        || (n == LEN && b[..4] == *b"MW69")
        || (n == V45 && (b[..4] == *b"MW43" || b[..4] == *b"MW45"))
        || (n == OLD && (b[..4] == *b"MW27" || b[..4] == *b"MW30")))
        && checksum(&b[..n - 4]).to_le_bytes() == b[n - 4..]
}
pub(super) fn day() -> u32 {
    (utc_ms() / 86_400_000) as u32
}
fn checksum_ok(b: &[u8], today: u32) -> bool {
    intact(b) && today.wrapping_sub(u32::from_le_bytes(b[4..8].try_into().unwrap())) < 30
}
unsafe fn read(b: &mut [u8; LEN]) -> Result<usize, ()> {
    if cfg!(qa) && !cfg!(history_probe) {
        return Ok(0);
    }
    let mut size = LEN as u32;
    match setup::RegGetValueW(
        HKCU,
        wide::<64>(PATH).as_ptr(),
        wide::<64>(VALUE).as_ptr(),
        8,
        0,
        b.as_mut_ptr().cast(),
        &mut size,
    ) {
        0 => Ok(size as usize),
        2 => Ok(0),
        _ => Err(()),
    }
}
unsafe fn write_record(b: &[u8]) -> bool {
    if cfg!(qa) && !cfg!(history_probe) {
        return true;
    }
    setup::RegSetKeyValueW(
        HKCU,
        wide::<64>(PATH).as_ptr(),
        wide::<64>(VALUE).as_ptr(),
        3,
        b.as_ptr().cast(),
        b.len() as u32,
    ) == 0
}
fn executable(cmd: &[u16]) -> Option<&[u16]> {
    let end = cmd.iter().position(|&v| v == 0)?;
    let cmd = &cmd[..end];
    let p = if cmd.first() == Some(&34) {
        let n = cmd[1..].iter().position(|&v| v == 34)? + 1;
        if n + 1 < cmd.len() && cmd[n + 1] != 32 {
            return None;
        }
        &cmd[1..n]
    } else {
        cmd.split(|&v| v == 32).next()?
    };
    (p.len() > 6 && p[1] == 58 && p[2] == 92 && ends(p, ".exe")).then_some(p)
}
#[inline(never)]
unsafe fn registration(i: usize, cmd: &mut [u16; 512]) -> Option<&[u16]> {
    let mut n = 1024;
    if setup::RegGetValueW(
        HKCU,
        wide::<64>(RUN).as_ptr(),
        wide::<40>(CLIENTS[i].0).as_ptr(),
        2,
        0,
        cmd.as_mut_ptr(),
        &mut n,
    ) != 0
        || n > 1024
    {
        return None;
    }
    let path = executable(&cmd[..n as usize / 2])?;
    (label(&stem(path)?) == CLIENTS[i].1).then_some(path)
}
#[inline(never)]
unsafe fn identify(pid: u32, path: &[u16], session: u32) -> Option<impact::Process> {
    let mut sid = 0;
    if ProcessIdToSessionId(pid, &mut sid) == 0 || sid != session {
        return None;
    }
    let h = OpenProcess(0x1000, 0, pid);
    if h == 0 {
        return None;
    }
    let mut full = [0; 512];
    let mut n = 512;
    let ok = QueryFullProcessImageNameW(h, 0, full.as_mut_ptr(), &mut n) != 0
        && path == &full[..n as usize];
    let sample = times(h);
    CloseHandle(h);
    if !ok {
        return None;
    }
    Some(impact::Process {
        id: pid,
        born: sample?.0,
    })
}
#[derive(Default)]
pub struct History {
    returns: followup::Ledger,
    today: u32,
    first: u64,
    switches: u32,
    pub clients: [impact::Process; 6],
    session: u32,
    // Bits represent distinct UTC days, newest in bit zero.
    heavy: [u16; 6],
    used: [u16; 6],
    indirect: [u16; 6],
    pub cost: [impact::Cost; 6],
    pub(super) dirty: bool,
    saved: u64,
    pub failed: bool,
    restored: bool,
}
impl History {
    pub fn record_return(&mut self, slot: usize) {
        self.roll(day());
        self.returns.record(slot);
        self.dirty = true;
    }
    pub fn describe_returns(&self, t: &mut Text) {
        self.returns.describe(day().wrapping_sub(self.today), t);
    }
    fn roll(&mut self, d: u32) {
        if d == self.today {
            return;
        }
        let gap = d.wrapping_sub(self.today);
        self.returns.advance(gap);
        for v in self
            .heavy
            .iter_mut()
            .chain(self.used.iter_mut())
            .chain(self.indirect.iter_mut())
        {
            *v = v.checked_shl(gap).unwrap_or(0) & 0x3fff;
        }
        self.today = d;
        self.first = 0;
        self.switches = 0;
        self.cost.fill(Default::default());
    }
    fn observe(&mut self, name: &str, now: u64) {
        if self.first == 0 {
            self.first = now;
        }
        self.switches = self.switches.saturating_add(1);
        self.dirty = true;
        if let Some(i) = CLIENTS.iter().position(|c| c.1 == name) {
            self.used[i] |= 1;
        }
    }
    fn qualified(&self, now: u64) -> bool {
        self.switches >= 20 && now.saturating_sub(self.first) >= 900000
    }
    pub fn used_now(&mut self, i: usize, indirect: bool) {
        self.roll(day());
        let bits = if indirect {
            &mut self.indirect
        } else {
            &mut self.used
        };
        if bits[i] & 1 == 0 {
            bits[i] |= 1;
            self.dirty = true
        }
    }
    pub fn rate(&mut self, i: usize, cost: impact::Cost, now: u64) {
        self.cost[i] = cost;
        if self.qualified(now) && cost.score >= 100 && self.heavy[i] & 1 == 0 {
            self.heavy[i] |= 1;
            self.dirty = true;
        }
    }
    fn best(&self) -> Option<usize> {
        let now = unsafe { GetTickCount64() };
        (0..6)
            .filter(|&i| {
                let c = self.cost[i];
                self.used[i] == 0
                    && self.indirect[i] == 0
                    && self.heavy[i] & 1 != 0
                    && self.heavy[i].count_ones() >= 7
                    && c.score >= 100
                    && now.saturating_sub(c.at) <= 45000
            })
            .max_by_key(|&i| (self.cost[i].score, self.heavy[i].count_ones()))
    }
    #[inline(never)]
    pub unsafe fn bind(&mut self, session: u32) {
        self.roll(day());
        self.session = session;
        let out = &mut self.clients;
        out.fill(Default::default());
        let mut cmd = [0; 512];
        let mut eligible = [false; 6];
        for i in 0..6 {
            eligible[i] = registration(i, &mut cmd).is_some();
        }
        if !eligible.contains(&true) {
            return;
        }
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap == -1 {
            return;
        }
        let mut e: Entry = zeroed();
        e.size = size_of::<Entry>() as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        let mut duplicate = [false; 6];
        while ok != 0 {
            let end = e.name.iter().position(|&v| v == 0).unwrap_or(e.name.len());
            if let Some(key) = stem(&e.name[..end]) {
                if let Some(i) = CLIENTS.iter().position(|c| c.1 == label(&key)) {
                    if eligible[i] {
                        if let Some(path) = registration(i, &mut cmd) {
                            if let Some(p) = identify(e.pid, path, session) {
                                if out[i].id != 0 {
                                    duplicate[i] = true
                                }
                                out[i] = p;
                            }
                        }
                    }
                }
            }
            ok = Process32NextW(snap, &mut e);
        }
        let complete = GetLastError() == 18;
        CloseHandle(snap);
        for i in 0..6 {
            if !complete || duplicate[i] {
                out[i] = Default::default()
            }
        }
    }
    #[inline(never)]
    unsafe fn still_running(&self, i: usize) -> bool {
        if cfg!(setup_probe) {
            return true;
        }
        let p = self.clients[i];
        p.id != 0
            && registration(i, &mut [0; 512]).and_then(|path| identify(p.id, path, self.session))
                == Some(p)
    }
    pub unsafe fn status(&self, t: &mut Text) -> bool {
        if self.failed {
            let _ = local_write!(
                t,
                "History unavailable | Session only",
                "Geçmişe erişilemiyor | Yalnızca bu oturum"
            );
            return false;
        }
        if let Some(i) = self.best().filter(|_| self.today == day()) {
            if self.still_running(i) {
                let _ = local_write!(
                    t,
                    "Review {} at sign-in | {} days, {} MiB resident, {}.{}% core",
                    "Başlangıçta {} uygulamasını incele | {} gün, {} MiB, tek çekirdek %{}.{}",
                    CLIENTS[i].0,
                    self.heavy[i].count_ones(),
                    self.cost[i].mib,
                    self.cost[i].cpu / 10,
                    self.cost[i].cpu % 10
                );
                return true;
            }
        }
        let _ = local_write!(
            t,
            "{} | No startup suggestion",
            "{} | Başlangıç önerisi yok",
            if self.restored {
                loc!("History loaded", "Geçmiş yüklendi")
            } else {
                loc!("Learning locally", "Bu cihazda öğreniliyor")
            }
        );
        false
    }
}

impl focus::Observer {
    #[inline(never)]
    pub unsafe fn restore_history(&mut self) -> bool {
        self.restore_bytes(&mut [0;LEN])
    }
    #[inline(never)]
    unsafe fn restore_bytes(&mut self,b:&mut [u8;LEN])->bool {
        self.history = History::default();
        self.target.timing.load_disk(&[0;12],0);
        self.target.comparison=Default::default();
        self.target.cooling.feedback=Default::default();
        self.target.families.learning=Default::default();
        self.target.profiles = Default::default();
        let ram_mib = performance::transition().total;
        self.target.profiles.configure(ram_mib);
        self.energy = Default::default();
        let h = &mut self.history;
        let today = day();
        h.roll(today);
        let current = match read(b) {
            Ok(0) => return true,
            Ok(1) if b[0] == 0 => return false,
            Ok(n) if n <= LEN && intact(&b[..n]) => {
                if !checksum_ok(&b[..n], today) {
                    return true;
                }
                n >= OLD
            }
            _ => {
                h.failed = true;
                return true;
            }
        };
        h.today = u32::from_le_bytes(b[4..8].try_into().unwrap());
        let age = today - h.today;
        self.model.import(&b[8..776], age);
        if age < 14 {
            self.target.import(0, &b[776..806]);
            self.target
                .restore_scores(&b[847..if current { SCORES_END } else { 860 }]);
            if current {
                self.target.import(10, &b[SCORES_END..DAILY]);
                h.returns.0.copy_from_slice(&b[DAILY..POWER]);
            }
        }
        let ram = ram_mib / 1024;
        let same_device = ram != 0 && ram.to_le_bytes() == b[842..846];
        let ranked=b[..4]==*b"MW69";
        let misses=ranked || b[..4]==*b"MW68";
        let calibrated_groups=misses || b[..4]==*b"MW67";
        let groups=calibrated_groups || b[..4]==*b"MW66";
        let thermal=groups || b[..4]==*b"MW62";
        let compared=thermal || b[..4]==*b"MW59";
        let calibrated=compared || b[..4]==*b"MW57";
        let paired=calibrated || b[..4]==*b"MW52";
        let recent = paired || b[..4] == *b"MW51";
        let trusted = recent || b[..4] == *b"MW45";
        if recent && same_device {
            self.target.timing.load_disk(&b[DISK..REUSE],age);
            self.model.load_reuse(&b[REUSE..COMPARE],age);
            if paired {self.target.comparison.load(&b[COMPARE..HEAT]);}
            if thermal {self.target.cooling.feedback.load(&b[COOL..GROUPS]);}
            if groups {let end=if ranked{LEN}else if misses{V68}else if calibrated_groups{V67}else{V66};self.target.families.learning.load(&b[GROUPS..end-4],today);}
            if calibrated {let end=if compared {V59}else{V57};self.energy.heat.load(&b[HEAT..end-4],today);}
        }
        let returns = trusted || b[..4] == *b"MW43";
        let dynamic = returns || b[..4] == *b"MW41" || b[..4] == *b"MW42";
        let profiles = b[..4] == *b"MW40" || dynamic;
        let has_boot = b[..4] == *b"MW37" || profiles;
        let power = b[..4] == *b"MW34" || has_boot;
        if power && same_device {
            self.energy.decode(&b[POWER..BOOT], today);
            if has_boot {
                self.energy.startup.decode(&b[BOOT..PROFILES], today);
            }
            if profiles {
                self.target.profiles.decode(&b[PROFILES..INSTALLED]);
            }
            if dynamic {
                let end = if b[..4] == *b"MW41" {V41} else {V42};
                self.target.profiles.load_dynamic(&b[INSTALLED..end - 4]);
                if returns { self.target.profiles.load_returns(&b[RETURNS..DISK], trusted); }
                self.target.profiles.trim_capacity();
            }
        }
        for i in 0..6 {
            let n = 806 + i * 6;
            if (b[..4] == *b"MW30" || power) && same_device {
                h.heavy[i] = u16::from_le_bytes([b[n], b[n + 1]]) & 0x3fff;
                h.indirect[i] = u16::from_le_bytes([b[n + 4], b[n + 5]]) & 0x3fff;
            }
            h.used[i] = u16::from_le_bytes([b[n + 2], b[n + 3]]) & 0x3fff;
        }
        h.roll(today);
        h.restored = true;
        true
    }
    #[inline(never)]
    pub unsafe fn save_history(&mut self, now: u64) {
        let h = &mut self.history;
        if (!h.dirty && !self.target.profiles.dirty) || h.failed {
            return;
        }
        self.encode_history(now,&mut [0;LEN]);
    }
    #[inline(never)]
    unsafe fn encode_history(&mut self,now:u64,b:&mut [u8;LEN]){
        let h=&mut self.history;
        h.roll(day());
        b[..4].copy_from_slice(b"MW69");
        b[4..8].copy_from_slice(&h.today.to_le_bytes());
        self.model.export(&mut b[8..776]);
        self.target.export(0, &mut b[776..806]);
        for i in 0..6 {
            let n = 806 + i * 6;
            b[n..n + 2].copy_from_slice(&h.heavy[i].to_le_bytes());
            b[n + 2..n + 4].copy_from_slice(&h.used[i].to_le_bytes());
            b[n + 4..n + 6].copy_from_slice(&h.indirect[i].to_le_bytes());
        }
        b[842..846].copy_from_slice(&(performance::transition().total / 1024).to_le_bytes());
        b[847..SCORES_END].copy_from_slice(&self.target.scores());
        self.target.export(10, &mut b[SCORES_END..DAILY]);
        b[DAILY..POWER].copy_from_slice(&h.returns.0);
        self.energy.encode(&mut b[POWER..BOOT]);
        self.energy.startup.encode(&mut b[BOOT..PROFILES]);
        self.target.profiles.encode(&mut b[PROFILES..INSTALLED]);
        self.target.profiles.trim_capacity();
        self.target.profiles.save_dynamic(&mut b[INSTALLED..RETURNS]);
        self.target.profiles.save_returns(&mut b[RETURNS..DISK]);
        self.target.timing.save_disk(&mut b[DISK..REUSE]);
        self.model.save_reuse(&mut b[REUSE..COMPARE]);
        self.target.comparison.save(&mut b[COMPARE..HEAT]);
        self.energy.heat.save(&mut b[HEAT..COOL]);
        self.target.cooling.feedback.save(&mut b[COOL..GROUPS]);
        self.target.families.learning.save(&mut b[GROUPS..LEN-4]);
        self.target.profiles.dirty = false;
        let check = checksum(&b[..LEN - 4]);
        b[LEN - 4..].copy_from_slice(&check.to_le_bytes());
        h.failed = !write_record(b);
        h.saved = now;
        h.dirty = false;
    }
    pub unsafe fn save_energy(&mut self, now: u64) {
        let checkpoint = self.energy.checkpoint(day());
        self.history.dirty |= checkpoint.is_some() | core::mem::take(&mut self.energy.heat.dirty);
        let thermal=core::mem::take(&mut self.target.cooling.feedback.dirty);
        self.history.dirty |= thermal | core::mem::take(&mut self.target.families.learning.dirty);
        if thermal || self.target.profiles.dirty || checkpoint == Some(true)
            || (self.history.dirty && now.saturating_sub(self.history.saved) >= 300000) {
            self.save_history(now);
        }
    }
    pub unsafe fn learn(&mut self, key: &[u8; 64], now: u64) {
        let h = &mut self.history;
        h.roll(day());
        h.observe(label(key), now);
        if h.saved == 0 || now.saturating_sub(h.saved) >= 300_000 {
            self.save_history(now);
        }
    }
    pub unsafe fn pause(&mut self) -> bool {
        self.stop();
        self.history = History::default();
        write_record(&[0])
    }
    pub unsafe fn resume(&mut self, w: H) {
        if !write_record(&[]) {
            setup::message(
                w,
                loc!(
                    "Unable to reset saved learning.",
                    "Kayıtlı öğrenme verileri sıfırlanamadı."
                ),
                false,
            );
            return;
        }
        self.start(w);
    }
}
pub unsafe fn review(w: H) {
    if setup::message(w,loc!("Review the suggested app in Windows Startup Apps. Check whether it is enabled and whether you need its background work. The estimate uses sustained private resident memory and CPU samples. Indirect use can be missed. Open Settings?","Önerilen uygulamanın Windows başlangıç ayarlarını ve arka plan işlerine ihtiyacınız olup olmadığını kontrol edin. Tahmin, sürekli bellek ve işlemci tüketimine dayanır. Dolaylı kullanım gözden kaçabilir. Ayarlar açılsın mı?"),true){
        if setup::ShellExecuteW(w,0,wide::<48>("ms-settings:startupapps").as_ptr(),0,0,1)<=32{setup::message(w,loc!("Open Settings > Apps > Startup.","Ayarlar > Uygulamalar > Başlangıç bölümünü açın."),false);}
    }
}

#[cfg(all(qa, history_probe))]
pub unsafe fn probe(o: &mut focus::Observer) -> u32 {
    let mut a = [0; 64];
    a[0] = b'a';
    let mut b = a;
    b[0] = b'b';
    if !background::profiles::dynamic_tests() {return 135;}
    if !background::profiles::tests() || !evidence::tests() || !services::test_hosts() || !impact::tests() {
        return 119;
    }
    // Single-threaded QA probe. Keep the growing migration buffer off the stack.
    static mut BUFFER:[u8;LEN]=[0;LEN];
    let mut raw=&mut *core::ptr::addr_of_mut!(BUFFER);
    if cfg!(history_seed) {
        if read(&mut raw) != Ok(0) {
            return 101;
        }
        o.target.timing.load_disk(&[244,1,0,0,30,0,0,0,8,0,0,0],0);
        for i in 1..=14 {
            o.model.event(
                if i % 2 == 0 { b } else { a },
                i * 2000,
                i * 2000,
                Default::default(),
            );
            o.model.bind_return(1,2);
            o.model.probe_return(1,2,i*2000+100,80,false,Some(true));
        }
        let h = &mut o.history;
        for d in day() - 6..=day() {
            h.roll(d);
            for i in 1..=20 {
                h.observe("x", i * 60_000);
            }
            if !h.qualified(1_200_000) {
                return 102;
            }
            let cost = impact::Cost {
                mib: 200,
                cpu: 0,
                score: 150,
                at: GetTickCount64(),
            };
            h.rate(0, cost, 1200000);
            h.rate(1, impact::Cost { score: 5, ..cost }, 1200000);
            h.rate(2, impact::Cost { score: 250, ..cost }, 1200000);
            h.indirect[2] |= 1;
            if d < day() && h.best() != None {
                return 103;
            }
        }
        if h.best() != Some(0) || h.heavy[1] != 0 {
            return 104;
        }
        o.target.restore_scores(&[0xa3; background::COUNT]);
        o.history.record_return(1);
        o.history.record_return(4);
        o.target.import(10, &[2; 24]);
        o.energy.fixture(day());
        for (i,t) in [740,770,800,810].into_iter().enumerate(){
            let reason=Some((i==3) as u32);
            o.energy.heat.sample(15000*(i+1) as u64,7,t,Some(50),reason,reason,Some(false),day(),None);
        }
        let Some(token) = background::identity_key::fixture() else {return 131;};
        o.target.profiles.outcome(background::COUNT, token, true, benefit::ResultKind::Worse);
        o.target.profiles.follow(background::COUNT, token, true, benefit::ResultKind::Worse, 2);
        o.target.profiles.record(0, true, benefit::ResultKind::Worse);
        o.target.profiles.record(2, false, benefit::ResultKind::Flat);
        for _ in 0..3 {
            o.energy.startup.begin(0);
            for i in 0..3 {
                o.energy.startup.sample(i * 15000, Some(true), Some(25), false, day());
            }
        }
        if !o.target.families.learning.fixture(true) || !o.target.cooling.feedback.fixture(true) || !o.target.comparison.fixture(true) {return 149;}
        o.save_history(1);
        return if !o.history.failed { 0 } else { 105 };
    }
    let result = verify(o, a, b, &mut raw);
    if setup::RegDeleteKeyValueW(HKCU, wide::<64>(PATH).as_ptr(), wide::<64>(VALUE).as_ptr()) != 0 {
        return 115;
    }
    result
}
#[cfg(all(qa, history_probe))]
unsafe fn verify(o: &mut focus::Observer, a: [u8; 64], b: [u8; 64], raw: &mut [u8; LEN]) -> u32 {
    let Some(token) = background::identity_key::fixture() else {return 132;};
    if !o.restore_history()
        || !o.target.families.learning.fixture(false)
        || !o.target.cooling.feedback.fixture(false)
        || !o.target.comparison.fixture(false)
        || o.target.profiles.dynamic_bonus(token,true).is_some()
        || o.target.profiles.dynamic_bonus(token,false) != Some(0)
        || o.target.profiles.bonus(0, true).is_some()
        || o.target.profiles.bonus(0, false) != Some(0)
        || o.target.profiles.bonus(2, false).is_some()
        || !o.energy.verified(day())
        || !o.history.restored
        || o.history.best().is_some()
        || o.history.heavy[0] != 127
        || o.history.indirect[2] != 127
        || o.target.scores() != [0xa3; background::COUNT]
        || o.history.returns.0[1] != 1
        || o.history.returns.0[4] != 1
    {
        return 106;
    }
    o.energy.heat.sample(15000,7,730,None,Some(0),Some(0),Some(false),day(),None);
    if o.energy.heat.metrics()!=(850,1,1,0,0) || o.energy.heat.risk {return 155;}
    let mut disk=[0;12];
    o.target.timing.save_disk(&mut disk);
    let mut apps=[0;192];
    o.model.save_reuse(&mut apps);
    if disk!=[244,1,0,0,30,0,0,0,8,0,0,0] || apps[..8]!=[2,0,80,0,4,4,0,3] ||
        o.model.defer_memory(&a,1000,false) {return 142;}
    let mut tail = [0; 24];
    o.target.export(10, &mut tail);
    if tail != [2; 24] {
        return 117;
    }
    o.model.event(a, 1000, 1000, Default::default());
    if o.model.predict().is_some() {
        return 107;
    }
    o.model.event(b, 2000, 2000, Default::default());
    if !o.model.defer_memory(&a,152000,false) || o.model.defer_memory(&a,220000,false) {return 143;}
    if o.model.predict().is_none() {
        return 108;
    }
    let cost = impact::Cost {
        score: 110,
        at: GetTickCount64(),
        ..Default::default()
    };
    o.history.cost[0] = cost;
    o.history.cost[2] = impact::Cost { score: 220, ..cost };
    if o.history.best() != Some(0) {
        return 120;
    }
    o.history.indirect[2] = 0;
    if o.history.best() != Some(2) {
        return 121;
    }
    o.history.used_now(2, true);
    o.history.observe("steam", 1);
    if o.history.best().is_some() {
        return 109;
    }
    if read(raw) != Ok(LEN) || checksum_ok(raw, day() + 30) || checksum_ok(raw, day() - 1) {
        return 110;
    }
    o.energy.startup.begin(0);
    o.energy.startup.sample(0, Some(true), None, false, day());
    if o.energy.startup.typical != 30 { return 126; }
    let mut saved = [0; background::profiles::RETURN_BYTES];
    o.target.profiles.save_returns(&mut saved);
    if saved.iter().all(|&v| v == 0) || saved != raw[RETURNS..DISK] {return 137;}
    raw[REUSE]^=1;
    if intact(raw) {return 144;}
    let full=raw;
    full[REUSE]^=1;
    full[..4].copy_from_slice(b"MW68");
    let prev=checksum(&full[..V68-4]);
    full[V68-4..V68].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V68]) || !o.restore_history() || !o.target.families.learning.legacy68() {return 168;}
    full[..4].copy_from_slice(b"MW67");
    let prev=checksum(&full[..V67-4]);
    full[V67-4..V67].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V67]) || !o.restore_history() || !o.target.families.learning.legacy_scores() {return 167;}
    full[..4].copy_from_slice(b"MW66");
    let prev=checksum(&full[..V66-4]);
    full[V66-4..V66].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V66]) || !o.restore_history() || !o.target.families.learning.migrated() {return 166;}
    full[..4].copy_from_slice(b"MW62");
    let prev=checksum(&full[..GROUPS]);
    full[GROUPS..V62].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V62]) || !o.restore_history() || !o.target.cooling.feedback.fixture(false) || o.target.families.learning.fixture(false) {return 165;}
    full[..4].copy_from_slice(b"MW59");
    let prev=checksum(&full[..COOL]);
    full[COOL..V59].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V59]) || !o.restore_history() || !o.target.cooling.feedback.allowed(3,2)
        || !o.target.comparison.fixture(false){return 158;}
    o.energy.heat.sample(15000,7,730,None,Some(0),Some(0),Some(false),day(),None);
    if o.energy.heat.metrics()!=(850,1,1,0,0){return 159;}
    full[..4].copy_from_slice(b"MW57");
    for i in 0..4 {full.copy_within(HEAT+20*i..HEAT+20*i+18,HEAT+18*i);}
    let prev=checksum(&full[..V57-4]);
    full[V57-4..V57].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V57]) || !o.restore_history(){return 156;}
    o.energy.heat.sample(15000,7,730,None,Some(0),Some(0),Some(false),day(),None);
    if o.energy.heat.metrics()!=(850,1,1,0,0)||o.energy.heat.evidence().3{return 157;}
    full[..4].copy_from_slice(b"MW52");
    let prev=checksum(&full[..HEAT]);
    full[HEAT..V52].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V52]) || !o.restore_history() || !o.target.comparison.fixture(false) {return 154;}
    full[..4].copy_from_slice(b"MW51");
    let prev=checksum(&full[..COMPARE]);
    full[COMPARE..V51].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&full[..V51]) || !o.restore_history() {return 147;}
    o.target.timing.save_disk(&mut disk);
    if o.target.comparison.fixture(false) || disk[0]!=244 {return 148;}
    let raw=&mut full[..V45];
    raw[..4].copy_from_slice(b"MW45");
    let prev=checksum(&raw[..DISK]);
    raw[DISK..].copy_from_slice(&prev.to_le_bytes());
    if !write_record(raw) || !o.restore_history() {return 145;}
    o.target.timing.save_disk(&mut disk);
    o.model.save_reuse(&mut apps);
    if disk!=[0;12] || apps!=[0;192] {return 146;}
    raw[..4].copy_from_slice(b"MW43");
    let prev = checksum(&raw[..DISK]);
    raw[DISK..].copy_from_slice(&prev.to_le_bytes());
    if !write_record(raw) || !o.restore_history()
        || o.target.profiles.dynamic_bonus(token,true).is_some() {return 141;}
    raw[RETURNS] ^= 1;
    if intact(raw) {return 138;}
    raw[..4].copy_from_slice(b"MW42");
    let prev = checksum(&raw[..RETURNS]);
    raw[RETURNS..V42].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&raw[..V42]) || !o.restore_history()
        || o.target.profiles.dynamic_bonus(token,true).is_some() {return 139;}
    o.target.profiles.save_returns(&mut saved);
    if saved.iter().any(|&v| v != 0) {return 140;}
    raw[..4].copy_from_slice(b"MW41");
    let prev = checksum(&raw[..V41-4]);
    raw[V41-4..V41].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&raw[..V41]) || !o.restore_history()
        || o.target.profiles.dynamic_bonus(token,true).is_some() {return 136;}
    raw[INSTALLED] ^= 1;
    if intact(&raw[..V41]) {return 133;}
    raw[..4].copy_from_slice(b"MW40");
    let prev = checksum(&raw[..INSTALLED]);
    raw[INSTALLED..V40].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&raw[..V40]) || !o.restore_history()
        || o.target.profiles.dynamic_bonus(token,true) != Some(0)
        || o.target.profiles.bonus(0,true).is_some() {return 134;}
    raw[PROFILES] ^= 1;
    if intact(&raw[..V40]) {return 128;}
    raw[..4].copy_from_slice(b"MW37");
    let prev = checksum(&raw[..PROFILES]);
    raw[PROFILES..V37].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&raw[..V37]) || !o.restore_history() || o.target.profiles.bonus(0,true) != Some(0) {
        return 129;
    }
    o.energy.startup.begin(0);
    o.energy.startup.sample(0, Some(true), None, false, day());
    if o.energy.startup.typical != 30 { return 130; }
    raw[..4].copy_from_slice(b"MW34");
    let prev = checksum(&raw[..BOOT]);
    raw[BOOT..V34].copy_from_slice(&prev.to_le_bytes());
    if !write_record(&raw[..V34]) || !o.restore_history() || !o.energy.verified(day()) {
        return 127;
    }
    raw[POWER + 4] ^= 1;
    if intact(&raw[..V34]) {
        return 124;
    }
    raw[..4].copy_from_slice(b"MW30");
    let old = checksum(&raw[..POWER]);
    raw[POWER..OLD].copy_from_slice(&old.to_le_bytes());
    if !write_record(&raw[..OLD])
        || !o.restore_history()
        || o.energy.loaded != [false, false]
        || o.history.heavy[0] != 127
    {
        return 125;
    }
    raw[..4].copy_from_slice(b"MW27");
    let old = checksum(&raw[..POWER]);
    raw[POWER..OLD].copy_from_slice(&old.to_le_bytes());
    if !write_record(&raw[..OLD])
        || !o.restore_history()
        || o.history.heavy[0] != 0
        || o.history.indirect[2] != 0
        || o.history.returns.0[1] != 1
    {
        return 122;
    }
    raw[..4].copy_from_slice(b"MW17");
    let legacy = checksum(&raw[..860]);
    raw[860..864].copy_from_slice(&legacy.to_le_bytes());
    o.target.clear();
    if !write_record(&raw[..LEGACY])
        || !o.restore_history()
        || !o.history.restored
        || o.target.scores()[..13] != [0xa3; 13]
        || o.target.scores()[13..] != [0; 5]
        || o.history.returns.0[1] != 0
    {
        return 118;
    }
    raw[66] ^= 1;
    if checksum_ok(raw, day())
        || !write_record(&raw[..LEGACY])
        || !o.restore_history()
        || !o.history.failed
    {
        return 111;
    }
    if !o.pause() || o.restore_history() || read(full) != Ok(1) {
        return 112;
    }
    if executable(&wide::<64>(r#""C:\Programs Here\steam.exe" -silent"#)).is_none()
        || executable(&wide::<64>("cmd.exe /c app")).is_some()
    {
        return 113;
    }
    0
}

// A user action moves a single known REG_SZ entry. Never run the command.
// QA points both ends at distinct private test values outside the Run key.
const BACKUP: &str = if cfg!(qa) {
    r"Software"
} else {
    r"Software\MemoryWatchLite\StartupUndo"
};
fn location(i: usize, backup: bool) -> ([u16; 64], [u16; 64]) {
    if cfg!(qa) {
        return (
            wide("Software"),
            wide(if backup {
                "MemoryWatchLite.Test.Undo18"
            } else {
                "MemoryWatchLite.Test.Run18"
            }),
        );
    }
    (wide(if backup { BACKUP } else { RUN }), wide(CLIENTS[i].0))
}
type Command = [u16; 512];
#[inline(never)]
unsafe fn fetch(i: usize, backup: bool, b: &mut Command) -> Option<usize> {
    let (key, name) = location(i, backup);
    let mut n = 1024;
    match setup::RegGetValueW(
        HKCU,
        key.as_ptr(),
        name.as_ptr(),
        2,
        0,
        b.as_mut_ptr(),
        &mut n,
    ) {
        2 => Some(0),
        0 if n >= 4 && n <= 1024 && n % 2 == 0 => {
            let len = n as usize / 2;
            let cmd = &b[..len];
            if cmd[len - 1] != 0 || cmd[..len - 1].iter().any(|&c| c < 32) {
                return None;
            }
            let path = executable(cmd)?;
            if label(&stem(path)?) != CLIENTS[i].1 {
                return None;
            }
            Some(len)
        }
        _ => None,
    }
}
unsafe fn put(i: usize, backup: bool, cmd: &[u16]) -> bool {
    let (key, name) = location(i, backup);
    setup::RegSetKeyValueW(
        HKCU,
        key.as_ptr(),
        name.as_ptr(),
        1,
        cmd.as_ptr(),
        (cmd.len() * 2) as u32,
    ) == 0
}
unsafe fn erase(i: usize, backup: bool) -> bool {
    let (key, name) = location(i, backup);
    setup::RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr()) == 0
}
#[inline(never)]
unsafe fn transfer(i: usize, undo: bool, expected: &[u16]) -> bool {
    let mut buf = [0; 512];
    let matches = |b: &mut Command, side| {
        fetch(i, side, b) == Some(expected.len()) && b[..expected.len()] == *expected
    };
    if expected.is_empty() || !matches(&mut buf, undo) {
        return false;
    }
    match fetch(i, !undo, &mut buf) {
        Some(0) => {
            if !put(i, !undo, expected) {
                return false;
            }
        }
        Some(n) if buf[..n] == *expected => {} // interrupted move or identical re-registration
        _ => return false,
    }
    matches(&mut buf, !undo) && matches(&mut buf, undo) && erase(i, undo)
}
impl History {
    unsafe fn candidate(&self) -> Option<usize> {
        if self.failed || self.today != day() {
            return None;
        }
        let i = self.best()?;
        if !self.still_running(i) {
            return None;
        }
        let mut b = [0; 512];
        (fetch(i, false, &mut b)? != 0 && fetch(i, true, &mut b) == Some(0)).then_some(i)
    }
    pub unsafe fn trim_menu(&self, parent: H, sub: H) {
        let mut b = [0; 512];
        let best = self.candidate();
        if best.is_none() {
            tray::AppendMenuW(
                sub,
                1,
                0,
                wide::<48>(loc!(
                    "No eligible startup app",
                    "Uygun başlangıç uygulaması yok"
                ))
                .as_ptr(),
            );
        }
        for i in 0..CLIENTS.len() {
            let undo = fetch(i, true, &mut b).is_some_and(|n| n != 0);
            if !undo && best != Some(i) {
                continue;
            }
            let mut buf = [0; 96];
            let mut t = Text {
                buf: &mut buf,
                len: 0,
            };
            let _ = write!(
                t,
                "{} {}...",
                if undo {
                    loc!("Restore", "Geri yükle")
                } else {
                    loc!("Disable", "Devre dışı bırak")
                },
                CLIENTS[i].0
            );
            tray::AppendMenuW(
                sub,
                0,
                500 + i + if undo { 10 } else { 0 },
                wide::<96>(
                    core::str::from_utf8(&t.buf[..t.len]).unwrap_or(loc!("Review", "İncele")),
                )
                .as_ptr(),
            );
        }
        tray::AppendMenuW(
            parent,
            16,
            sub as usize,
            wide::<48>(loc!("Trim startup", "Başlangıcı sadeleştir")).as_ptr(),
        );
    }
    #[inline(never)]
    pub unsafe fn trim(&self, w: H, item: i32) {
        if cfg!(qa) {
            return;
        }
        let undo = item >= 510;
        let i = (item % 10) as usize;
        if i >= CLIENTS.len() || (!undo && self.candidate() != Some(i)) {
            return;
        }
        let mut cmd = [0; 512];
        let Some(n) = fetch(i, undo, &mut cmd).filter(|&n| n > 0) else {
            return;
        };
        let mut buf = [0; 448];
        let mut t = Text {
            buf: &mut buf,
            len: 0,
        };
        if undo {
            let _=local_write!(t,"Restore the saved {} sign-in command for this account? Check the path and arguments below. Windows startup settings still apply.","Bu hesap için kayıtlı {} başlangıç komutu geri yüklensin mi? Aşağıdaki yolu ve bağımsız değişkenleri kontrol edin. Windows başlangıç ayarları geçerli kalır.",CLIENTS[i].0);
        } else {
            let _=local_write!(t,"Remove {} from this account's sign-in entries? No direct or inferred use recorded in the review window. Sustained cost on {} days. Background features may stop at next sign-in. The running app stays open. The command below is saved locally for Restore.","{} bu hesabın başlangıcından kaldırılsın mı? İncelenen dönemde doğrudan veya dolaylı kullanım görülmedi. {} gün sürekli yük gözlendi. Sonraki oturumda arka plan işlevleri durabilir. Açık uygulama çalışmaya devam eder. Aşağıdaki komut geri yükleme için yerel olarak saklanır.",CLIENTS[i].0,self.heavy[i].count_ones());
        }
        if !confirm(
            w,
            core::str::from_utf8(&t.buf[..t.len])
                .unwrap_or(loc!("Change startup?", "Başlangıç değiştirilsin mi?")),
            &cmd[..n],
        ) {
            return;
        }
        if !transfer(i, undo, &cmd[..n]) {
            setup::message(w,loc!("Could not finish the change. Check Windows Startup Apps. A changed entry will not be overwritten.","Değişiklik tamamlanamadı. Windows başlangıç uygulamalarını kontrol edin. Değişmiş bir kaydın üzerine yazılmaz."),false);
        }
    }
}
#[inline(never)]
unsafe fn confirm(w: H, msg: &str, cmd: &[u16]) -> bool {
    let mut body = wide::<970>(msg);
    let n = msg.encode_utf16().count();
    body[n..n + 2].copy_from_slice(&[10, 10]);
    body[n + 2..n + 2 + cmd.len()].copy_from_slice(cmd);
    setup::MessageBoxW(
        w,
        body.as_ptr(),
        wide::<64>(loc!(
            "MemoryWatch Lite - Trim startup",
            "MemoryWatch Lite - Başlangıcı sadeleştir"
        ))
        .as_ptr(),
        0x124,
    ) == 6
}
#[cfg(all(qa, setup_probe))]
pub unsafe fn test_trim() -> bool {
    let mut buf = [0; 512];
    if fetch(0, false, &mut buf) != Some(0) || fetch(0, true, &mut buf) != Some(0) {
        return false;
    }
    let original = wide::<96>(r#""C:\Test Client\steam.exe" -silent"#);
    let changed = wide::<96>(r#""C:\Test Client\steam.exe" -new"#);
    let a = &original[..original.iter().position(|&x| x == 0).unwrap() + 1];
    let b = &changed[..changed.iter().position(|&x| x == 0).unwrap() + 1];
    let mut h = History::default();
    h.roll(day());
    h.heavy[0] = 127;
    h.cost[0] = impact::Cost {
        score: 110,
        at: GetTickCount64(),
        ..Default::default()
    };
    let ok = put(0, false, a)
        && h.candidate() == Some(0)
        && !transfer(0, false, b)
        && transfer(0, false, a)
        && h.candidate().is_none()
        && fetch(0, false, &mut buf) == Some(0)
        && put(0, false, b)
        && !transfer(0, true, a)
        && fetch(0, false, &mut buf) == Some(b.len())
        && buf[..b.len()] == *b
        && erase(0, false)
        && transfer(0, true, a)
        && fetch(0, true, &mut buf) == Some(0)
        && fetch(0, false, &mut buf) == Some(a.len())
        && buf[..a.len()] == *a;
    erase(0, false);
    erase(0, true);
    ok
}
