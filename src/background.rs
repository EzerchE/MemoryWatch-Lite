#[path = "identity_key.rs"]
pub(crate) mod identity_key;
#[path = "profiles.rs"]
pub(crate) mod profiles;
#[path = "recurrence.rs"]
mod recurrence;
#[path="cooling.rs"]
mod cooling;
#[path="balance.rs"]
pub(crate) mod balance;
#[path="attribution.rs"]
pub(crate) mod attribution;
#[path="pacing.rs"]
mod pacing;
#[path="comparison.rs"]
mod comparison;
#[path = "discovery.rs"]
mod discovery;
#[path = "dynamic.rs"]
mod dynamic;
#[path = "endpoints.rs"]
pub(crate) mod endpoints;
pub(super) const SLOTS: usize = COUNT + dynamic::EXTRA;
use super::*;
use tray::wide;
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetForegroundWindow() -> H;
    fn GetWindowThreadProcessId(w: H, id: *mut u32) -> u32;
    fn IsIconic(w: H) -> i32;
    fn IsWindowVisible(w: H) -> i32;
    fn EnumWindows(cb: unsafe extern "system" fn(H, H) -> i32, data: H) -> i32;
}
unsafe fn pid(w: H) -> u32 {
    let mut id = 0;
    GetWindowThreadProcessId(w, &mut id);
    id
}
unsafe extern "system" fn hidden(w: H, p: H) -> i32 {
    (IsWindowVisible(w) == 0 || pid(w) != p as u32 || IsIconic(w) != 0) as i32
}
// Stable persisted bit positions. Append only. Other candidates use transient slots.
pub const COUNT: usize = 18;
const APPS: [(&str, &str); COUNT] = [
    ("notepad", "Notepad"),
    ("mspaint", "Paint (mspaint)"),
    ("paint", "Paint"),
    ("calculatorapp", "Calculator"),
    ("win32calc", "Classic Calculator"),
    ("photos", "Photos"),
    ("sumatrapdf", "SumatraPDF"),
    ("i_view64", "IrfanView 64"),
    ("i_view32", "IrfanView 32"),
    ("charmap", "Character Map"),
    ("imageglass", "ImageGlass"),
    ("xnviewmp", "XnView MP"),
    ("jpegview", "JPEGView"),
    ("xpsrchvw", "XPS Viewer"),
    ("xnview", "XnView Classic"),
    ("fsviewer", "FastStone Image Viewer"),
    ("honeyview", "Honeyview"),
    ("windjview", "WinDjView"),
];
const NO_TRIALS: u32 = 1 << 29;
const OFF: u32 = 1 << 31;
const ALL: u32 = (1 << APPS.len()) - 1;
const FIRST: i32 = 400;
fn index(name: &str) -> Option<usize> {
    APPS.iter().position(|a| a.0 == name)
}
const VIEWERS: [&str; 5] = [
    r"C:\Windows\System32\xpsrchvw.exe",
    r"C:\Program Files (x86)\XnView\xnview.exe",
    r"C:\Program Files (x86)\FastStone Image Viewer\FSViewer.exe",
    r"C:\Program Files\Honeyview\Honeyview.exe",
    r"C:\Program Files (x86)\WinDjView\WinDjView.exe",
];
fn valid_location(i: usize, path: &[u16]) -> bool {
    if !stem(path).is_some_and(|k| label(&k) == APPS[i].0) {
        return false;
    }
    let pkg = match i {
        0 => r"C:\Program Files\WindowsApps\Microsoft.WindowsNotepad_",
        1 | 2 => r"C:\Program Files\WindowsApps\Microsoft.Paint_",
        3 => r"C:\Program Files\WindowsApps\Microsoft.WindowsCalculator_",
        5 => r"C:\Program Files\WindowsApps\Microsoft.Windows.Photos_",
        _ => "",
    };
    if !pkg.is_empty() && starts(path, pkg) {
        return true;
    }
    match i {
        0 => eq(path, r"C:\Windows\System32\notepad.exe") || eq(path, r"C:\Windows\notepad.exe"),
        1 => eq(path, r"C:\Windows\System32\mspaint.exe"),
        4 => eq(path, r"C:\Windows\System32\win32calc.exe"),
        6 => {
            eq(path, r"C:\Program Files\SumatraPDF\SumatraPDF.exe")
                || eq(path, r"C:\Program Files (x86)\SumatraPDF\SumatraPDF.exe")
        }
        7 => eq(path, r"C:\Program Files\IrfanView\i_view64.exe"),
        8 => eq(path, r"C:\Program Files (x86)\IrfanView\i_view32.exe"),
        9 => eq(path, r"C:\Windows\System32\charmap.exe"),
        10 => eq(path, r"C:\Program Files\ImageGlass\ImageGlass.exe"),
        11 => eq(path, r"C:\Program Files\XnViewMP\xnviewmp.exe"),
        12 => eq(path, r"C:\Program Files\JPEGView\JPEGView.exe"),
        13..=17 => {
            eq(path, VIEWERS[i - 13])
                || match i {
                    14 => eq(path, r"C:\Program Files\XnView\xnview.exe"),
                    15 => eq(
                        path,
                        r"C:\Program Files\FastStone Image Viewer\FSViewer.exe",
                    ),
                    16 => eq(path, r"C:\Program Files (x86)\Honeyview\Honeyview.exe"),
                    17 => eq(path, r"C:\Program Files\WinDjView\WinDjView.exe"),
                    _ => false,
                }
        }
        _ => false,
    }
}
#[inline(never)]
unsafe fn identity(h: H, i: usize) -> Option<u64> {
    let mut path = [0; 512];
    let mut len = 512;
    if QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut len) == 0
        || !valid_location(i, &path[..len as usize])
    {
        return None;
    }
    Some(times(h)?.0)
}
#[derive(Clone, Copy, Default)]
struct Seen {
    window: H,
    id: u32,
    born: u64,
    at: u64,
}
impl Seen {
    unsafe fn minimized(self) -> bool {
        let fg = GetForegroundWindow();
        fg != 0
            && pid(fg) != 0
            && pid(fg) != self.id
            && pid(self.window) == self.id
            && IsIconic(self.window) != 0
            && IsWindowVisible(self.window) != 0
            && EnumWindows(hidden, self.id as H) != 0
    }
    fn fresh(self, now: u64) -> bool {
        self.id != 0 && (15000..=1800000).contains(&now.saturating_sub(self.at))
    }
}
// Fixed-size online feedback. A missing return is never evidence of success.
#[derive(Default, Clone, Copy)]
struct Return {
    away: u64,
    hinted: u64,
    quick: u8,
    samples: u8,
    penalty: u8,
    risk: [u8; 2],
    flat: [bool; 2],
    trial: Trial,
}
// A trial belongs to one verified window. No observations survive a context break.
#[derive(Default, Clone, Copy)]
struct Trial {
    token: [u8; 16],
    start: u64,
    returned: u64,
    mode: usize,
    reference: followup::Baseline,
    owner: Seen,
    effect: benefit::ResultKind,
    replied: bool,
}
impl Return {
    fn back(&mut self, now: u64) {
        let t = &mut self.trial;
        if t.start != 0 && t.returned == 0 && now > t.start && now - t.start <= 1_800_000 {
            t.returned = now;
        }
    }
    fn observe(&mut self, now: u64, stall: bool) -> bool {
        let t = self.trial;
        if t.returned == 0 || now < t.returned {
            return false;
        }
        if now - t.returned > 8000 {
            self.trial = Trial::default();
            return false;
        }
        if !stall && (!t.replied || now - t.returned < 2000) {
            self.trial.replied = true;
            return false;
        }
        self.trial = Trial::default();
        let delay = t.returned - t.start;
        let risk = &mut self.risk[t.mode];
        // Asymmetric online loss: a stall outweighs several clean recoveries.
        *risk = if stall {
            (*risk + 6).min(15)
        } else if delay <= 60000 {
            (*risk + 2).min(15)
        } else {
            use benefit::ResultKind::*;
            let prior = &mut self.flat[t.mode];
            match t.effect {
                Worse => {
                    *prior = false;
                    (*risk + 3).min(15)
                }
                Flat => {
                    *prior = !*prior;
                    if *prior {
                        return false;
                    }
                    (*risk + 1).min(15)
                }
                Better => {
                    *prior = false;
                    if delay < 180000 {
                        return false;
                    }
                    risk.saturating_sub(1)
                }
                Unknown => return false,
            }
        };
        true
    }
    #[cfg(bg_probe)]
    fn allows(&self, cpu: bool, tempo: u8, now: u64) -> bool {
        now.saturating_sub(self.away) >= self.guard(tempo) + 30000 * self.risk[cpu as usize] as u64
    }
    // Existing switch timing is learned separately.
}
impl Return {
    fn revisit(&mut self, now: u64) {
        let elapsed = now.saturating_sub(self.away);
        if self.away != 0 && elapsed > 0 && elapsed <= 1_800_000 {
            self.quick = (3 * self.quick + if elapsed <= 60_000 { 32 } else { 0 }) / 4;
            self.samples = self.samples.saturating_add(1);
            if self.hinted != 0 && now >= self.hinted {
                let delay = now - self.hinted;
                if delay <= 60_000 {
                    self.penalty = (self.penalty + 1).min(3);
                } else if delay >= 180_000 {
                    self.penalty = self.penalty.saturating_sub(1);
                }
            }
        }
        self.away = 0;
        self.hinted = 0;
    }
    fn guard(&self, tempo: u8) -> u64 {
        let base = if self.samples < 2 {
            120
        } else {
            30 + self.quick as u64 * 5
        };
        (base + tempo as u64 * 3 + 90 * ((1u64 << self.penalty) - 1)) * 1000
    }
}
#[derive(Default)]
struct Policy {
    apps: [Return; SLOTS],
    active: usize, // one based, validated foreground candidate
    switched: u64,
    tempo: u8,
}
impl Policy {
    fn clear(&mut self) {
        self.reset_context();
        self.apps.fill(Return::default());
    }
    fn reset_context(&mut self) {
        self.active = 0;
        self.switched = 0;
        self.tempo = 0;
        for a in &mut self.apps {
            a.away = 0;
            a.hinted = 0;
            a.trial = Trial::default();
        }
    }
    fn transition(&mut self, event: habits::Change, now: u64) {
        match event {
            habits::Change::Start => self.reset_context(),
            habits::Change::Same => return,
            habits::Change::Switch => {
                if self.active != 0 {
                    let a = &mut self.apps[self.active - 1];
                    a.away = now;
                    a.trial = Trial::default();
                    self.active = 0;
                }
                if self.switched != 0 {
                    self.tempo = (3 * self.tempo
                        + if now.saturating_sub(self.switched) < 10_000 {
                            32
                        } else {
                            0
                        })
                        / 4;
                }
            }
        }
        self.switched = now;
    }
    fn cold(&self, i: usize) -> bool {
        let a = &self.apps[i];
        a.samples >= 2 && a.penalty == 0 && a.quick < 8 && self.tempo < 16
    }
    fn ready(&self, i: usize, now: u64) -> bool {
        let a = &self.apps[i];
        a.away != 0 && now.saturating_sub(a.away) >= a.guard(self.tempo)
    }
}
#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub struct Latest {
    pub name: [u8; 32],
    pub started: u64,
    pub cpu: bool,
    pub running: bool,
    pub follow: Option<benefit::ResultKind>,
    pub result: benefit::ResultKind,
    pub delta: Option<i64>,
    pub readings: [u32; 2],
}

pub struct Target {
    pub balance:balance::Balance,
    pub families:evidence::families::Families,
    loads:[attribution::Evidence;SLOTS],
    pub cooling: cooling::Cooling,
    pub latest: Latest,
    coach: recurrence::Coach,
    pub profiles: profiles::Profiles,
    opening: profiles::Opening,
    pub network_until: u64,
    pub workload_until: u64,
    survey: discovery::Survey,
    guarded: [(impact::Process, u64); SLOTS],
    policy: Policy,
    seen: [Seen; SLOTS],
    extra: [dynamic::Candidate; dynamic::EXTRA],
    prefs: u32,
    safe_until: u64,
    store_busy_until: u64,
    pub timing: pacing::Timing,
    pub comparison: comparison::Comparisons,
    next_trial: u64,
    safe_power: u8,
    used: u8,
    lease: Lease,
    slot: usize,
    cursor: usize,
    pub results: [u32; 4],
    pub outcomes: u32,
    observed: u32,
    checks: u32,
}
impl Target {
    pub fn provider(&self, i: usize, now: u64) -> impact::Process {
        if !self.accepts(i) {
            return Default::default();
        }
        if i >= COUNT {
            let x = &self.extra[i - COUNT];
            if now.saturating_sub(x.at) <= 90000 {
                return impact::Process {
                    id: x.id,
                    born: x.born,
                };
            }
        }
        let s = self.seen[i];
        if s.id != 0 && now.saturating_sub(s.at) <= 1800000 {
            impact::Process {
                id: s.id,
                born: s.born,
            }
        } else {
            self.survey.provider(i)
        }
    }
    pub unsafe fn protect_provider(&mut self, i: usize, p: impact::Process, until: u64) {
        self.guarded[i] = (p, until);
        if self.lease.handle != 0 && self.slot == i {
            self.restore()
        }
    }
    pub fn pair(&mut self) -> &mut benefit::Pair {
        &mut self.lease.pair
    }
    pub fn scores(&self) -> [u8; COUNT] {
        core::array::from_fn(|i| {
            let r = self.policy.apps[i].risk;
            r[0] | r[1] << 4
        })
    }
    pub fn restore_scores(&mut self, data: &[u8]) {
        for (a, &v) in self.policy.apps.iter_mut().zip(data) {
            a.risk = [v & 15, v >> 4];
        }
    }
    pub unsafe fn feedback(
        &mut self,
        w: H,
        id: u32,
        stall: bool,
        now: u64,
        history: &mut history::History,
    ) -> bool {
        let Some(i) = self.policy.active.checked_sub(1) else {
            return false;
        };
        let s = self.seen[i];
        let a = &mut self.policy.apps[i];
        if a.trial.returned == 0 || (s.window, s.id) != (w, id) || self.lease.failed {
            return false;
        }
        let h = OpenProcess(0x1000, 0, id);
        if h == 0 {
            return false;
        }
        let valid = if i < COUNT {
            identity(h, i) == Some(s.born)
        } else {
            self.extra[i - COUNT].matches(id, s.born) && times(h).map(|v| v.0) == Some(s.born)
        };
        let t = a.trial;
        let age = now.saturating_sub(t.returned);
        let active = valid && GetForegroundWindow() == w;
        let matched = active
            && t.returned.saturating_sub(t.start) >= 180000
            && age <= 8000
            && (stall || (t.replied && age >= 2000));
        if matched {
            let (slot, effect) =
                t.reference
                    .assess(followup::Baseline::sample(h), t.mode == 1, t.effect, stall);
            a.trial.effect = effect;
            history.record_return(slot);
            self.profiles.follow(i, t.token, t.mode == 1, effect, t.reference.power);
            if self.latest.started == t.start {
                self.latest.follow = Some(effect);
            }
        }
        CloseHandle(h);
        if !active {
            return false;
        }
        // A later verified stall or rebound overrides a favorable short window.
        if active && age <= 8000 && (stall || (matched && a.trial.effect == benefit::ResultKind::Worse))
            && t.effect != benefit::ResultKind::Worse {
            if self.latest.started == t.start {
                self.latest.result = benefit::ResultKind::Worse;
                self.latest.delta = None;
                self.latest.readings = [0; 2];
            }
            self.profiles.outcome(i, t.token, t.mode == 1, benefit::ResultKind::Worse);
        }
        let scored = a.observe(now, stall);
        if scored {
            self.outcomes = self.outcomes.saturating_add(1);
        }
        matched || scored
    }
    pub fn export(&self, offset: usize, data: &mut [u8]) {
        for (a, row) in self.policy.apps[offset..]
            .iter()
            .zip(data.chunks_exact_mut(3))
        {
            row.copy_from_slice(&[a.quick, a.samples, a.penalty]);
        }
    }
    pub fn import(&mut self, offset: usize, data: &[u8]) {
        for (a, row) in self.policy.apps[offset..]
            .iter_mut()
            .zip(data.chunks_exact(3))
        {
            a.quick = row[0].min(32);
            a.samples = row[1];
            a.penalty = row[2].min(3);
        }
    }
    pub fn load(&mut self) {
        self.coach = Default::default();
        self.prefs = unsafe { setup::prefs(None) }
            .filter(|p| p & !(ALL | OFF | NO_TRIALS | dynamic::GROUP) == 0)
            .unwrap_or(OFF | ALL);
    }
    pub fn enabled(&self) -> bool {
        self.prefs & OFF == 0 && !self.lease.failed
    }
    fn accepts(&self, i: usize) -> bool {
        self.enabled()
            && if i < COUNT {
                self.prefs & (1 << i) == 0
            } else {
                self.prefs & dynamic::GROUP == 0 && !self.extra[i - COUNT].excluded
            }
    }
    pub fn restored(&self) -> bool {
        self.lease.until == 0 && !self.lease.cpu.held()
    }
    pub fn eco_count(&self) -> u32 {
        self.lease.cpu.count
    }
    pub fn deadline(&self) -> Option<u64> {
        (self.lease.next != 0).then_some(self.lease.next)
    }
    pub fn trials(&self) -> u8 {
        if self.prefs & NO_TRIALS == 0 && self.enabled() { 2u8.saturating_sub(self.used) } else { 0 }
    }
    fn can_learn(&self, now: u64, power: u8) -> bool {
        !self.balance.constrained(now) && !self.timing.pause(now) && self.trials() != 0 && now >= self.next_trial && now < self.safe_until
            && power != 0 && self.safe_power == power
    }
    fn charge_trial(&mut self, now: u64) {
        self.used = self.used.saturating_add(1);
        self.next_trial = now.saturating_add(1_800_000);
    }
    pub fn counts(&self) -> (u32, u32, u32) {
        (self.observed, self.checks, self.lease.count)
    }
    pub unsafe fn menu(&self, m: H, sub: H, active: bool) {
        tray::AppendMenuW(
            m,
            if !active || self.lease.failed {
                1
            } else if self.enabled() {
                8
            } else {
                0
            },
            7,
            wide::<64>(loc!("Automatic optimization", "Otomatik optimizasyon")).as_ptr(),
        );
        for (i, (_, title)) in APPS.iter().enumerate() {
            tray::AppendMenuW(
                sub,
                if self.prefs & (1 << i) != 0 { 8 } else { 0 },
                FIRST as usize + i,
                wide::<64>(if ui::tr() {
                    match *title {
                        "Notepad" => "Not Defteri",
                        "Calculator" => "Hesap Makinesi",
                        "Classic Calculator" => "Klasik Hesap Makinesi",
                        "Photos" => "Fotoğraflar",
                        "Character Map" => "Karakter Eşlem",
                        "XPS Viewer" => "XPS Görüntüleyicisi",
                        other => other,
                    }
                } else {
                    title
                })
                .as_ptr(),
            );
        }
        self.extra_menu(sub);
        tray::AppendMenuW(
            m,
            16,
            sub as usize,
            wide::<48>(loc!("Excluded apps", "Hariç tutulan uygulamalar")).as_ptr(),
        );
        tray::AppendMenuW(m,
            if !active || !self.enabled() { 1 }
            else if self.prefs & NO_TRIALS == 0 { 8 } else { 0 },
            419, wide::<64>(loc!("Automatic learning trials", "Otomatik öğrenme denemeleri")).as_ptr());
    }
    #[cfg(all(qa, setup_probe))]
    pub unsafe fn test_settings() -> bool {
        static mut FIRST_INSTANCE: core::mem::MaybeUninit<Target> =
            core::mem::MaybeUninit::zeroed();
        let t = &mut *core::ptr::addr_of_mut!(FIRST_INSTANCE).cast::<Target>();
        t.load();
        if !t.enabled() || !t.accepts(0) {
            return false;
        }
        if t.trials() != 2 || t.can_learn(1000,2) {return false;}
        t.safe_until = 5000;
        t.safe_power = 2;
        if !t.can_learn(1000,2) || t.can_learn(1000,1) || t.can_learn(5000,2) {return false;}
        t.charge_trial(1000);
        t.change(0,419);
        if t.trials() != 0 {return false;}
        t.load();
        if t.trials() != 0 {return false;}
        t.change(0,419);
        t.safe_until = 2_000_000;
        if t.trials() != 1 || t.can_learn(1800999,2) || !t.can_learn(1801000,2) {return false;}
        t.charge_trial(1801000);
        if t.trials() != 0 {return false;}
        t.change(0, FIRST);
        t.change(0, FIRST + 9);
        t.change(0, FIRST + 12);
        t.change(0, FIRST + 17);
        t.change(0, 418);
        // SetupProbe is single-threaded. Keep the second simulated instance off the stack.
        static mut SECOND: core::mem::MaybeUninit<Target> = core::mem::MaybeUninit::zeroed();
        let restored = &mut *core::ptr::addr_of_mut!(SECOND).cast::<Target>();
        restored.load();
        if restored.accepts(COUNT)
            || restored.accepts(0)
            || restored.accepts(9)
            || restored.accepts(12)
            || restored.accepts(17)
            || !restored.accepts(1)
        {
            return false;
        }
        restored.change(0, 7);
        t.load();
        if t.enabled() || t.accepts(1) {
            return false;
        }
        t.change(0, 7);
        restored.load();
        restored.enabled() && !restored.accepts(0) && !restored.accepts(9) && !restored.accepts(12)
    }
    pub unsafe fn change(&mut self, w: H, item: i32) {
        if (430..438).contains(&item) {
            let j = (item - 430) as usize;
            if self.extra[j].id != 0 {
                self.restore();
                self.extra[j].excluded ^= true;
                self.survey.forget(COUNT + j);
                self.seen[COUNT + j] = Seen::default();
                self.policy.apps[COUNT + j] = Return::default();
            }
            return;
        }
        let bit = if item == 419 { NO_TRIALS } else if item == 418 {
            dynamic::GROUP
        } else if item == 7 {
            OFF
        } else if (FIRST..FIRST + APPS.len() as i32).contains(&item) {
            1 << (item - FIRST)
        } else {
            return;
        };
        self.restore();
        self.interrupt();
        self.seen.fill(Seen::default());
        self.prefs ^= bit;
        if setup::prefs(Some(self.prefs)) != Some(self.prefs) {
            self.prefs |= OFF;
            setup::message(
                w,
                loc!("Could not save exclusions. Background optimization is off for this session.","Hariç tutulan uygulamalar kaydedilemedi. Bu oturumda arka plan optimizasyonu kapalı."),
                false,
            );
        }
    }
    pub fn tempo(&self) -> u8 {
        self.policy.tempo
    }
    pub fn transition(&mut self, event: habits::Change, now: u64) {
        if self.enabled() {
            if matches!(event, habits::Change::Start) {
                self.reset_discovery();
            }
            if matches!(event,habits::Change::Start) {self.comparison.cancel();}
            self.policy.transition(event, now);
        }
    }
    pub fn interrupt(&mut self) {
        self.balance.reset();
        self.families.focus_changed(0);
        self.loads.fill(Default::default());
        self.cooling.feedback.interrupt();
        self.comparison.cancel();
        self.reset_discovery();
        self.policy.reset_context();
    }
    pub unsafe fn consider(&mut self, window: H, id: u32, name: [u8; 64]) {
        let Some(i) = self.lookup(&name, id) else {
            return;
        };
        if !self.accepts(i) || window != GetForegroundWindow() || pid(window) != id {
            return;
        }
        self.survey.forget(i);
        let old = self.policy.apps[i].trial.owner;
        self.seen[i] = Seen::default();
        let h = OpenProcess(0x1000, 0, id);
        if h == 0 {
            return;
        }
        if let Some(born) = self.check_id(h, i, id) {
            self.seen[i] = Seen {
                window,
                id,
                born,
                at: GetTickCount64(),
            };
            self.comparison.back(self.seen[i]);
            let a = &mut self.policy.apps[i];
            if (old.window, old.id, old.born) == (window, id, born) {
                a.back(self.seen[i].at)
            } else {
                a.trial = Trial::default();
                a.hinted = 0;
            }
            a.revisit(self.seen[i].at);
            self.policy.active = i + 1;
            self.observed = self.observed.saturating_add(1);
        }
        CloseHandle(h);
    }
    pub unsafe fn restore(&mut self) {
        if self.cooling.active && self.lease.until!=0 {
            self.cooling.feedback.restored(false);
        }
        self.lease.restore();
        self.coach.cancel();
        self.opening.cancel();
        let t = &mut self.policy.apps[self.slot].trial;
        if self.lease.pending {
            self.lease.pending = false;
            use benefit::ResultKind::*;
            let effect = if !self.lease.failed
                && self.lease.until == 0
                && t.start != 0
                && t.returned == 0
                && self.seen[self.slot].minimized()
                && WaitForSingleObject(self.lease.handle, 0) == 258
            {
                self.lease.effect
            } else {
                Unknown
            };
            let n = &mut self.results[match effect {
                Better => 0,
                Flat => 1,
                Worse => 2,
                Unknown => 3,
            }];
            *n = n.saturating_add(1);
            self.latest.running = false;
            self.latest.result = effect;
            self.latest.delta = if effect == Unknown { None } else { self.lease.delta };
            self.latest.readings = if effect == Unknown { [0;2] } else { self.lease.readings };
            self.profiles.outcome(self.slot, self.lease.token, self.lease.cpu_mode, effect);
            self.coach.finish(effect, GetTickCount64());
            t.effect = effect;
        }
        if self.lease.handle != 0
            && (self.restored() || WaitForSingleObject(self.lease.handle, 0) == 0)
        {
            CloseHandle(self.lease.handle);
            self.lease.cpu.class = false;
            self.lease.cpu.eco = false;
            self.cooling.active = false;
            self.lease.handle = 0;
            self.lease.next = 0;
            self.lease.until = 0;
        }
    }
    pub unsafe fn clear(&mut self) {
        self.restore();
        self.balance.reset();
        self.families.reset();
        self.loads.fill(Default::default());
        self.cooling.feedback=Default::default();
        self.cooling.applied=0;
        self.survey = Default::default();
        self.coach = Default::default();
        self.latest = Default::default();
        self.safe_until = 0;
        self.store_busy_until = 0;
        self.timing = Default::default();
        self.comparison=Default::default();
        self.profiles = Default::default();
        self.opening = Default::default();
        self.outcomes = 0;
        self.results = [0; 4];
        self.lease.pair = Default::default();
        self.policy.clear();
        self.extra = zeroed();
        self.guarded.fill(Default::default());
        self.seen.fill(Seen::default());
    }
    fn eligible(&self, i: usize, now: u64, model: &habits::Model) -> bool {
        let (p, until) = self.guarded[i];
        if now < until && (p.id, p.born) == (self.seen[i].id, self.seen[i].born) {
            return false;
        }
        if !self.accepts(i)
            || self.group_member(i,now) || self.families.slow(now)
            || self.active_work(i,now)
            || !self.survey.allows(i, now)
            || !self.seen[i].fresh(now)
            || !self.policy.ready(i, now)
        {
            return false;
        }
        if i >= COUNT {
            return self.survey.discovered(i) && !model.protected(&self.extra[i - COUNT].name, now);
        }
        let mut key = [0; 64];
        let b = APPS[i].0.as_bytes();
        key[..b.len()].copy_from_slice(b);
        !model.protected(&key, now)
    }
    fn defer(&self, i:usize, now:u64, model:&habits::Model) -> bool {
        let busy = self.store_busy_until > now;
        if i >= COUNT {
            return model.defer_memory(&self.extra[i-COUNT].name,now,busy);
        }
        let mut key = [0;64];
        let name = APPS[i].0.as_bytes();
        key[..name.len()].copy_from_slice(name);
        model.defer_memory(&key,now,busy)
    }
    fn ready_at(&self, i:usize, cpu:bool, now:u64) -> u64 {
        let a=&self.policy.apps[i];
        a.away.saturating_add(a.guard(self.policy.tempo))
            .saturating_add(30000*a.risk[cpu as usize] as u64)
            .saturating_add(self.timing.delay(now,cpu))
    }
    fn cpu_allowed(&self, i: usize, now: u64, pressure: bool) -> bool {
        pressure
            && self.policy.cold(i)
            && if i < COUNT {
                !self.survey.discovered(i)
            } else {
                self.survey.cpu_ready(i, now) && self.policy.apps[i].risk[1] < 6
            }
    }
    pub unsafe fn tick(&mut self, model: &habits::Model) {
        if !self.enabled()
            || GetTickCount64() < self.network_until.max(self.workload_until)
            || model.engine.context.protect(GetTickCount64())
        {
            self.restore();
            return;
        }
        let now = GetTickCount64();
        if self.balance.protect(now) || self.families.slow(now){self.restore();return;}
        if self.cooling.active { self.cool_tick(now, model); return; }
        let pressure = model.engine.cpu_pressure(now) || self.balance.cpu(now);
        if self.lease.handle == 0 {
            if now < self.lease.cooldown
                || !self.seen.iter().any(|s| s.id != 0)
                || (!pressure && !Lease::tight(performance::transition()))
            {
                return;
            }
            let context = performance::read();
            let tight = Lease::tight(context);
            let mut best = 0;
            // With both pressures present, compare both actions on eligible apps.
            // Keep the original candidate order and avoid duplicate RAM checks.
            let rounds=if pressure && tight {2*SLOTS}else{SLOTS};
            for offset in 0..rounds {
                let i = (self.cursor + offset) % SLOTS;
                let prior = self.policy.apps[i].trial;
                if prior.start != 0 && now.saturating_sub(prior.start) <= 1_800_000 {
                    continue;
                }
                if !self.eligible(i, now, model) {
                    continue;
                }
                let can_cpu=self.cpu_allowed(i,now,pressure);
                if offset>=SLOTS && !can_cpu {continue;}
                let cpu=can_cpu && offset<SLOTS;
                if now < self.ready_at(i,cpu,now) {
                    continue;
                }
                if !cpu && (!tight || !self.survey.memory_ready(i, now) || self.defer(i,now,model)) {
                    continue;
                }
                let app = self.seen[i];
                if !app.minimized() {
                    continue;
                }
                let rights = if cfg!(qa) { 0x101400 } else { 0x101600 };
                let h = OpenProcess(rights, 0, app.id);
                if h == 0 {
                    continue;
                }
                let mib = discovery::private_mib(h).unwrap_or(0);
                if self.check_id(h, i, app.id) != Some(app.born)
                    || priority(h) != Some(5)
                    || !discovery::ordinary(h)
                    || (!cpu && mib < 16)
                    || !self.survey.consistent(i, h, cpu, now)
                {
                    CloseHandle(h);
                    continue;
                }
                let age = now.saturating_sub(self.ready_at(i,cpu,now)) / 1000;
                let Some(bonus) = self.coach.rank(app, cpu, now) else {
                    CloseHandle(h);
                    continue;
                };
                // Resolve file identity only after the live process passes eligibility.
                let token = if i < COUNT { [0;16] } else {
                    identity_key::token(h, app.born, &self.extra[i-COUNT].name).unwrap_or_default()
                };
                let (blocked,keep)=if cpu {(false,false)} else {self.comparison.policy(i,token,context.power)};
                if blocked { CloseHandle(h); continue; }
                let prior = self.profiles.permit(i, token, cpu, context.power, self.can_learn(now, context.power));
                let Some(prior_bonus) = prior else {
                    CloseHandle(h);
                    continue;
                };
                if !self.opening.allows(app, cpu, now) {
                    CloseHandle(h);
                    continue;
                }
                if offset>=SLOTS && prior_bonus==0 {CloseHandle(h);continue;}
                let base=discovery::score(age,mib,!self.survey.discovered(i))+bonus;
                let mut score=self.utility(i,cpu,prior_bonus,base,now);
                if pressure && tight && prior_bonus!=0 {
                    score+=prior_bonus*10*self.families.bias(now,cpu);
                }
                if self.lease.handle != 0 {
                    if score <= best {
                        CloseHandle(h);
                        continue;
                    }
                    CloseHandle(self.lease.handle);
                }
                best = score;
                self.opening.choose();
                self.coach.choose(app, cpu, bonus);
                self.lease.calibrating = prior_bonus == 0;
                self.lease.power = context.power;
                self.lease.token = token;
                self.lease.cpu_mode = cpu;
                self.lease.keep=keep;
                self.lease.light_cpu = cpu && i >= COUNT;
                self.lease.load = performance::transition();
                self.slot = i;
                self.lease.handle = h;
            }
            if self.lease.handle != 0 {
                self.cursor = (self.slot + 1) % SLOTS;
                self.checks = self.checks.saturating_add(1);
            }
        }
        if self.lease.handle == 0 {
            return;
        }
        let app = self.seen[self.slot];
        if !self.opening.valid(app, self.lease.cpu_mode, now)
            || (self.coach.selected() && !matches!(self.coach.rank(app, self.lease.cpu_mode, now), Some(1..)))
            || !self.eligible(self.slot, now, model)
            || now < self.ready_at(self.slot,self.lease.cpu_mode,now)
            || (self.lease.calibrating && self.timing.pause(now))
            || WaitForSingleObject(self.lease.handle, 0) != 258
            || (if self.lease.cpu_mode {
                !self.cpu_allowed(self.slot, now, pressure)
            } else {
                self.defer(self.slot,now,model) || !Lease::tight(performance::transition())
            })
            || !app.minimized()
            || times(self.lease.handle).map(|x| x.0) != Some(app.born)
        {
            self.restore();
            return;
        }
        let before = self.lease.count;
        if self.lease.cpu_mode && self.lease.next != 0 && now >= self.lease.next {
            let sample = performance::transition();
            let floor = if self.lease.until == 0 { 75 } else { 60 };
            if sample.load(self.lease.load).unwrap_or(0) < floor {
                self.restore();
                return;
            }
            self.lease.load = sample;
        }
        if self.lease.until == 0
            && self.lease.next != 0
            && now >= self.lease.next
            && (!services::non_service(app.id)
                || !discovery::family_ok(app.id, self.slot >= COUNT)
                || (self.slot >= COUNT
                    && (self.check_id(self.lease.handle, self.slot, app.id) != Some(app.born)
                        || identity_key::token(self.lease.handle, app.born,
                            &self.extra[self.slot-COUNT].name) != Some(self.lease.token)
                        || discovery::private_mib(self.lease.handle).unwrap_or(0)
                            < dynamic::FLOOR))
                || !discovery::ordinary(self.lease.handle)
                || !self
                    .survey
                    .consistent(self.slot, self.lease.handle, self.lease.cpu_mode, now)
                || (!self.lease.cpu_mode
                    && discovery::private_mib(self.lease.handle).unwrap_or(0) < 16)
                || !app.minimized())
        {
            self.restore();
            return;
        }
        // A failed local endpoint check is never evidence of inactivity.
        if (self.lease.calibrating || self.slot >= COUNT || self.coach.guarded() || self.opening.guarded())
            && self.lease.next != 0
            && now >= self.lease.next
            && !endpoints::offline(app.id)
        {
            self.restore();
            self.lease.cooldown = now + 120000;
            return;
        }
        // Recheck authorization at both boundaries. Never turn an automatic
        // candidate into a calibration after expiry or a power-source change.
        if self.lease.next != 0 && now >= self.lease.next {
            let power = performance::read().power;
            if power != self.lease.power || (self.lease.until == 0 &&
                self.profiles.permit(self.slot, self.lease.token, self.lease.cpu_mode,
                    power, self.can_learn(now, power)).map(|n| n == 0) != Some(self.lease.calibrating)) {
                self.restore();
                return;
            }
        }
        if self.lease.calibrating && self.lease.control && self.lease.until == 0
            && self.lease.next != 0 && now >= self.lease.next
            && !self.lease.pair.ready(self.lease.handle, self.lease.cpu_mode) {
            self.restore();
            self.lease.cooldown = now + 120000;
            return;
        }
        let active=self.lease.until!=0;
        self.lease.step(now);
        if !active && self.lease.until!=0 {
            self.comparison.cancel();
            self.lease.pair_mib=self.lease.pair.reference().kib/1024;
        }
        if active && self.lease.until==0 && !self.lease.cpu_mode && !self.lease.failed
            && self.lease.effect!=benefit::ResultKind::Unknown {
            self.capture_return(now,app);
        }
        if self.lease.count != before {
            if self.lease.calibrating {
                self.charge_trial(now);
            }
            let app_name = if self.slot < COUNT { APPS[self.slot].1 }
                else { label(&self.extra[self.slot-COUNT].name) };
            self.latest = Latest { started: now, running: true, cpu: self.lease.cpu_mode, ..Default::default() };
            for (dst, byte) in self.latest.name.iter_mut().zip(app_name.bytes()) { *dst = byte; }
            self.opening.apply();
            self.coach.applied();
            self.lease.pending = true;
            self.policy.apps[self.slot].trial = Trial {
                token: self.lease.token,
                start: now,
                owner: app,
                reference: self.lease.pair.reference(),
                mode: self.lease.cpu_mode as usize,
                ..Default::default()
            };
            self.policy.apps[self.slot].hinted = now;
        }
        if self.lease.next == 0 {
            self.restore();
        }
    }
}
unsafe fn priority(h: H) -> Option<u32> {
    let mut v = 0;
    (GetProcessInformation(h, 0, &mut v, 4) != 0).then_some(v)
}
unsafe fn activity(h: H) -> Option<[u64; 4]> {
    let mut io = [0u64; 6];
    if GetProcessIoCounters(h, io.as_mut_ptr()) == 0 {
        return None;
    }
    Some([times(h)?.1, io[0], io[1], io[2]])
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetPriorityClass(h: H) -> u32;
    fn SetPriorityClass(h: H, class: u32) -> i32;
}
const NORMAL: u32 = 0x20;
const BELOW: u32 = 0x4000;
pub(super) const AUTO: [u32; 3] = [1, 0, 0];
pub(super) const ECO: [u32; 3] = [1, 1, 1];
pub(super) unsafe fn qos(h: H) -> Option<[u32; 3]> {
    let mut v = AUTO;
    (GetProcessInformation(h, 4, v.as_mut_ptr(), 12) != 0).then_some(v)
}
#[derive(Default)]
struct CpuLease {
    class: bool,
    eco: bool,
    count: u32,
}
impl CpuLease {
    fn held(&self) -> bool {
        self.class || self.eco
    }
    unsafe fn intact(&self, h: H) -> bool {
        self.class && self.eco && GetPriorityClass(h) == BELOW && qos(h) == Some(ECO)
    }
    unsafe fn apply(&mut self, h: H) -> bool {
        if self.held() || GetPriorityClass(h) != NORMAL || qos(h) != Some(AUTO) {
            return false;
        }
        if SetProcessInformation(h, 4, ECO.as_ptr(), 12) == 0 {
            return false;
        }
        self.eco = true;
        if qos(h) == Some(ECO) && GetPriorityClass(h) == NORMAL && SetPriorityClass(h, BELOW) != 0 {
            self.class = true;
            if self.intact(h) {
                self.count = self.count.saturating_add(1);
                return true;
            }
        }
        self.undo(h);
        false
    }
    unsafe fn undo(&mut self, h: H) {
        // Only undo the exact settings we still own. Preserve external overrides.
        if self.class {
            match GetPriorityClass(h) {
                0 => {}
                BELOW => {
                    if SetPriorityClass(h, NORMAL) != 0 && GetPriorityClass(h) == NORMAL {
                        self.class = false;
                    }
                }
                _ => self.class = false,
            }
        }
        if self.eco {
            match qos(h) {
                None => {}
                Some(ECO) => {
                    if SetProcessInformation(h, 4, AUTO.as_ptr(), 12) != 0 && qos(h) == Some(AUTO) {
                        self.eco = false;
                    }
                }
                _ => self.eco = false,
            }
        }
    }
}
struct Lease {
    keep:bool,
    pair_mib:u32,
    calibrating: bool,
    power: u8,
    control: bool,
    delta: Option<i64>,
    readings: [u32; 2],
    token: [u8; 16],
    pair: benefit::Pair,
    pending: bool,
    effect: benefit::ResultKind,
    cpu: CpuLease,
    cpu_mode: bool,
    light_cpu: bool,
    checked: u64,
    load: performance::Snapshot,
    handle: H,
    next: u64,
    until: u64,
    cooldown: u64,
    baseline: [u64; 4],
    failed: bool,
    count: u32,
}
impl Lease {
    pub unsafe fn restore(&mut self) {
        self.next = 0;
        if self.keep {
            // The control never changed priority. Never undo another client's change.
            self.until=0;
            return;
        }
        if self.cpu_mode {
            self.cpu.undo(self.handle);
            if self.cpu.held() {
                self.failed = true;
                self.next = GetTickCount64() + 2000;
            } else {
                self.until = 0;
            }
            return;
        }
        if self.until == 0 {
            return;
        }
        let h = self.handle;
        match priority(h) {
            Some(4) => {
                if SetProcessInformation(h, 0, &5, 4) == 0 || priority(h) != Some(5) {
                    self.failed = true;
                    self.next = GetTickCount64() + 2000;
                    return;
                }
            }
            Some(_) => self.failed = true,
            None => {
                self.failed = true;
                self.next = GetTickCount64() + 2000;
                return;
            }
        }
        self.until = 0;
    }
    fn tight(s: performance::Snapshot) -> bool {
        s.total != 0 && s.available <= s.reserve(0)
    }
    unsafe fn step(&mut self, now: u64) {
        let h = self.handle;
        let Some(current) = activity(h) else {
            self.restore();
            return;
        };
        let quiet = if self.light_cpu {
            discovery::light(self.baseline, current, now.saturating_sub(self.checked))
        } else {
            current == self.baseline
        };
        if self.until != 0 {
            let intact = quiet
                && if self.cpu_mode {
                    self.cpu.intact(h)
                } else {
                    priority(h) == Some(if self.keep {5} else {4})
                };
            if now >= self.until || !intact {
                if intact {
                    (self.effect, self.readings, self.delta) = self.pair.finish(h, self.cpu_mode);
                }
                self.restore();
            } else {
                self.checked = now;
                self.baseline = current;
                self.next = (now + 2000).min(self.until);
            }
            return;
        }
        if now < self.cooldown {
            self.next = 0;
            return;
        }
        if self.next != 0 && !quiet {
            self.next = 0;
            return;
        }
        if self.next == 0 {
            self.checked = now;
            self.control = false;
            self.delta = None;
            self.pair.begin(h);
            self.effect = Default::default();
            self.baseline = current;
            self.next = now + 15000;
            return;
        }
        if now < self.next {
            return;
        }
        let late = now - self.next > 2000;
        self.next = 0;
        if late || priority(h) != Some(5) {
            return;
        }
        if !self.control {
            self.control = true;
            self.checked = now;
            self.baseline = current;
            self.pair.control(h);
            self.next = now + 10000;
            return;
        }
        self.cooldown = now + 120000;
        if cfg!(qa) && !cfg!(bg_probe) {
            return;
        }
        if self.cpu_mode {
            self.checked = now;
            self.baseline = current;
            if !self.cpu.apply(h) {
                self.restore();
                return;
            }
            self.until = now + 10000;
            self.pair.mark(h);
            self.count += 1;
            self.next = now + 2000;
            return;
        }
        if self.keep {
            self.until=now+10000;
            self.pair.mark(h);
            self.next=now+2000;
            return;
        }
        if SetProcessInformation(h, 0, &4, 4) == 0 {
            self.failed = true;
            return;
        }
        self.until = now + 10000;
        if priority(h) != Some(4) {
            self.failed = true;
            self.restore();
            return;
        }
        self.pair.mark(h);
        self.count += 1;
        self.next = now + 2000;
    }
}

#[cfg(all(qa, any(bg_probe, idle_probe)))]
pub unsafe fn automatic_probe() -> bool {
    let mut v = [0; 2];
    setup::GetEnvironmentVariableW(
        wide::<32>("MWL_AUTOMATIC_PROBE").as_ptr(),
        v.as_mut_ptr(),
        2,
    ) == 1
        && v[0] == 49
}
#[cfg(all(qa, any(bg_probe, idle_probe)))]
pub unsafe fn delayed_probe() -> bool {
    let mut v = [0; 2];
    setup::GetEnvironmentVariableW(wide::<32>("MWL_DELAYED_PROBE").as_ptr(), v.as_mut_ptr(), 2) == 1
        && v[0] == 49
}
// An isolated, explicitly supplied idle fixture. The test supplies pressure and
// window state without moving the user's focus or consuming system memory.
#[cfg(all(qa, bg_probe))]
pub unsafe fn probe(t: &mut Target, model: &mut habits::Model) -> u32 {
    if qos(-1) == Some(AUTO) {
        let mut power = energy::Energy::default();
        power.apply(true);
        let eco = qos(-1) == Some(ECO);
        power.apply(false);
        if !eco || qos(-1) != Some(AUTO) {
            return 134;
        }
    }
    if !evidence::families::tests(&mut t.families) || !attribution::tests() || !balance::tests() || !energy::gpu::tests(&mut t.balance.gpu){return 161;}
    if !cooling::tests(&mut t.lease) || !recurrence::tests() || !discovery::tests() {
        return 131;
    }
    let trusted = wide::<96>(r"C:\Program Files\ImageGlass\ImageGlass.exe");
    let end = trusted.iter().position(|&v| v == 0).unwrap_or(96);
    if !valid_location(10, &trusted[..end])
        || valid_location(11, &trusted[..end])
        || index("chrome").is_some()
    {
        return 132;
    }
    let mut a = Return::default();
    a.away = 1;
    a.trial.start = 100;
    a.back(200);
    if !a.observe(300, true)
        || a.observe(400, true)
        || a.risk != [6, 0]
        || a.allows(false, 0, 130000)
        || !a.allows(true, 0, 130000)
    {
        return 121;
    }
    use benefit::ResultKind::*;
    for (j, path) in VIEWERS.iter().enumerate() {
        let p = wide::<96>(path);
        let n = p.iter().position(|&v| v == 0).unwrap_or(96);
        let i = j + 13;
        if !valid_location(i, &p[..n]) || index(APPS[i].0) != Some(i) {
            return 140;
        }
        let mut other = p;
        other[0] = 68;
        if valid_location(i, &other[..n]) {
            return 141;
        }
    }
    if !comparison::tests() || !pacing::tests() || !benefit::tests() || !followup::tests() {
        return 136;
    }
    for (mode, effect, delay, expected) in [
        (1, Unknown, 100, [6, 2]),
        (0, Unknown, 200000, [6, 2]),
        (0, Better, 200000, [5, 2]),
        (1, Flat, 200000, [5, 2]),
        (1, Flat, 200000, [5, 3]),
        (0, Worse, 200000, [8, 3]),
    ] {
        a.trial = Trial {
            start: 10,
            mode,
            effect,
            ..Default::default()
        };
        a.back(10 + delay);
        if a.observe(100 + delay, false) {
            return 122;
        }
        a.observe(2200 + delay, false);
        if a.risk != expected {
            return 123;
        }
    }
    a.trial.start = 10;
    a.back(20);
    if a.observe(10000, true) || a.risk != [8, 3] {
        return 124;
    }
    let mut val = [0u16; 16];
    let n = setup::GetEnvironmentVariableW(
        wide::<32>("MWL_IDLE_FIXTURE").as_ptr(),
        val.as_mut_ptr(),
        16,
    );
    if n == 0 || n > 10 {
        return 61;
    }
    let mut id = 0u32;
    for &v in &val[..n as usize] {
        if !(48..=57).contains(&v) {
            return 61;
        }
        id = id.saturating_mul(10).saturating_add((v - 48) as u32);
    }
    let h = OpenProcess(0x1400 | 0x200 | 0x100000, 0, id);
    if !discovery::ordinary(h)
        || !discovery::family_ok(id, false)
        || discovery::private_mib(h).is_none()
    {
        return 133;
    }
    let mut path = [0; 512];
    let mut size = 512;
    if h == 0
        || QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut size) == 0
        || !ends(&path[..size as usize], r"\dist\qa\IdleProbe.exe")
        || priority(h) != Some(5)
    {
        return 62;
    }
    if !endpoints::tests(id) {
        return 145;
    }
    if !dynamic::tests(t, h) {
        return 143;
    }
    model.clear();
    let mut key = [0u8; 64];
    key[0] = b'x';
    model.event(key, 20000, 20000, performance::Snapshot::default());
    t.seen[0] = Seen {
        window: 1,
        id,
        born: 1,
        at: 1,
    };
    let p = &mut t.policy;
    p.transition(habits::Change::Start, 1);
    p.active = 1;
    p.transition(habits::Change::Same, 100);
    if p.apps[0].away != 0 {
        return 81;
    }
    p.transition(habits::Change::Switch, 1000);
    if p.tempo != 8 || p.ready(0, 121000) || !p.ready(0, 145000) {
        return 82;
    }
    p.apps[0].revisit(4000);
    p.apps[0].away = 5000;
    p.apps[0].revisit(8000);
    if p.apps[0].guard(0) != 100000 {
        return 83;
    }
    p.apps[0].away = 9000;
    p.apps[0].hinted = 160000;
    p.apps[0].revisit(165000);
    if p.apps[0].penalty != 1 || p.apps[0].guard(0) < 170000 {
        return 84;
    }
    p.apps[0].away = 166000;
    p.apps[0].revisit(400000);
    if p.apps[0].penalty != 1 {
        return 85;
    }
    p.apps[0].away = 401000;
    p.apps[0].hinted = 600000;
    p.apps[0].revisit(800000);
    if p.apps[0].penalty != 0 {
        return 86;
    }
    p.apps[0].away = 801000;
    p.apps[0].hinted = 900000;
    p.transition(habits::Change::Start, 901000);
    if p.ready(0, 1000000) || p.apps[0].hinted != 0 || p.tempo != 0 {
        return 87;
    }
    p.clear();
    p.apps[0].away = 1;
    if t.eligible(0, 20000, model) {
        return 88;
    }
    if !t.eligible(0, 120001, &model) || t.eligible(0, 2, &model) || t.eligible(0, 2000000, &model)
    {
        return 67;
    }
    t.prefs = 1;
    if t.eligible(0, 120001, &model) {
        return 68;
    }
    t.prefs = OFF;
    if t.eligible(0, 120001, &model) {
        return 69;
    }
    t.prefs = 0;
    let mut pad = [0; 64];
    pad[..7].copy_from_slice(b"notepad");
    for i in 1..=8 {
        let now = 120001 + i * 1000;
        model.event(
            if i % 2 == 1 { pad } else { key },
            now,
            now,
            performance::Snapshot::default(),
        );
        if i % 2 == 1 && t.eligible(0, now, &model) {
            return 70;
        }
    }
    if t.eligible(0, 128001, &model)
        || !valid_location(0, &wide::<64>(r"C:\Windows\System32\notepad.exe")[..31])
        || valid_location(
            0,
            &wide::<64>(r"X:\untrusted\notepad.exe")[..r"X:\untrusted\notepad.exe".len()],
        )
    {
        return 71;
    }
    let policy = &mut t.policy;
    policy.apps[0].samples = 2;
    if !policy.cold(0) {
        return 120;
    }
    policy.apps[0].penalty = 1;
    if policy.cold(0) {
        return 121;
    }
    policy.apps[0].penalty = 0;
    policy.tempo = 16;
    if policy.cold(0) {
        return 122;
    }
    if automatic_probe() && !discovery::replay(t, model, id, h) {
        return 144;
    }
    let t = &mut t.lease;
    t.handle = h;
    let mut s = performance::Snapshot::default();
    s.total = 8000;
    s.available = 500;
    if Lease::tight(s) || index("explorer").is_some() || index("notepad").is_none() {
        return 63;
    }
    s.available = 300;
    if !Lease::tight(s) {
        return 64;
    }
    // A changed operation counter must cancel the idle check.
    t.step(1000);
    t.baseline[1] = t.baseline[1].wrapping_add(1);
    t.step(16000);
    if t.next != 0 || priority(h) != Some(5) || t.count != 0 {
        return 72;
    }
    if GetPriorityClass(h) != NORMAL {
        return 123;
    }
    if qos(h) != Some(AUTO) {
        return 124;
    }
    t.cpu_mode = true;
    t.light_cpu = true;
    t.step(20000);
    t.step(35000);
    if t.cpu.held() || t.count != 0 {return 151;}
    t.step(45000);
    if !t.cpu.intact(h) || t.cpu.count != 1 || priority(h) != Some(5) {
        t.restore();
        return 125;
    }
    t.baseline[1] = t.baseline[1].wrapping_add(1);
    t.step(46000);
    if t.cpu.held() || GetPriorityClass(h) != NORMAL || qos(h) != Some(AUTO) {
        return 126;
    }
    if !t.cpu.apply(h) || SetPriorityClass(h, 0x40) == 0 {
        return 127;
    }
    t.restore();
    if GetPriorityClass(h) != 0x40 || qos(h) != Some(AUTO) || SetPriorityClass(h, NORMAL) == 0 {
        return 128;
    }
    if automatic_probe() {
        t.cooldown = 0;
        t.step(GetTickCount64());
        WaitForSingleObject(h, 15100);
        t.step(GetTickCount64());
        if t.cpu.held() { t.restore(); return 152; }
        WaitForSingleObject(h, 10050);
        t.step(GetTickCount64());
        if !t.cpu.intact(h) {
            t.restore();
            return 146;
        }
        for _ in 0..5 {
            WaitForSingleObject(h, 2010);
            t.step(GetTickCount64());
        }
        if t.cpu.held() || GetPriorityClass(h) != NORMAL || qos(h) != Some(AUTO) || t.failed {
            t.restore();
            return 147;
        }
    }
    t.cpu_mode = false;
    t.light_cpu = false;
    t.count = 0;
    t.cooldown = 0;
    let mut flag=[0;2];
    t.keep=setup::GetEnvironmentVariableW(wide::<32>("MWL_KEEP_PROBE").as_ptr(),flag.as_mut_ptr(),2)==1 && flag[0]==49;
    let event = CreateEventW(0, 1, 0, core::ptr::null());
    t.step(GetTickCount64());
    WaitForSingleObject(event, 15100);
    t.step(GetTickCount64());
    if t.count != 0 || priority(h) != Some(5) || !t.control { t.restore(); return 153; }
    WaitForSingleObject(event, 10050);
    t.step(GetTickCount64());
    if t.keep {
        let mut ok=t.until!=0 && priority(h)==Some(5);
        for _ in 0..5 {
            WaitForSingleObject(event,2010);
            t.step(GetTickCount64());
            ok &= priority(h)==Some(5) && t.count==0;
        }
        ok &= t.until==0 && !t.failed;
        t.restore();
        CloseHandle(h);
        CloseHandle(event);
        return if ok {0} else {161};
    }
    if t.count != 1 || priority(h) != Some(4) {
        t.restore();
        CloseHandle(h);
        return 65;
    }
    let reference = t.pair.reference();
    for _ in 0..5 {
        WaitForSingleObject(event, 2010);
        t.step(GetTickCount64());
    }
    t.step(GetTickCount64());
    let ok = t.count == 1 && t.next == 0 && t.until == 0 && priority(h) == Some(5) && !t.failed;
    t.restore();
    if let Some(net) = t.delta {
        #[link(name = "kernel32", kind = "raw-dylib")]
        extern "system" { fn GetStdHandle(which: u32) -> H; }
        let mut buf = [0; 128];
        let mut text = Text { buf: &mut buf, len: 0 };
        let _ = writeln!(text, "trial_drop_kib={} adjusted_drop_kib={}",
            t.readings[0] as i64 - t.readings[1] as i64, net);
        write(GetStdHandle(-11i32 as u32), &text.buf[..text.len]);
    }
    if ok && delayed_probe() {
        WaitForSingleObject(event, 171000);
        let end = followup::Baseline::sample(h);
        if reference.kib == 0 || end.kib == 0 || priority(h) != Some(5) {
            return 142;
        }
        let (slot, _) = reference.assess(end, false, t.effect, false);
        CloseHandle(h);
        CloseHandle(event);
        return 150 + slot as u32;
    }
    CloseHandle(h);
    CloseHandle(event);
    if ok {
        match t.effect {
            Flat => 0,
            Unknown => 137,
            Better => 138,
            Worse => 139,
        }
    } else {
        66
    }
}
