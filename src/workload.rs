//! Session-only context. App categories can veto changes, never grant access.
use super::performance::{Pattern, Snapshot};
const GENERAL: usize = 0;
const DEV: usize = 1;
const WEB: usize = 2;
const MEDIA: usize = 3;
const COMMS: usize = 4;
const TRANSFER: usize = 5;
pub fn compiler(name: &str) -> bool {
    matches!(
        name,
        "rustc"
            | "cl"
            | "clang"
            | "clang++"
            | "clang-cl"
            | "cc1"
            | "cc1plus"
            | "csc"
            | "javac"
            | "swiftc"
            | "zig"
            | "link"
            | "lld-link"
            | "ninja"
            | "msbuild"
    )
}
#[cfg(tray)]
pub fn general(name: &str) -> bool {
    category(name) == GENERAL && !compiler(name)
}
fn category(name: &str) -> usize {
    match name {
        "code" | "devenv" | "idea64" | "rider64" | "pycharm64" | "rustrover64"
        | "windowsterminal" | "powershell" | "pwsh" | "cmd" | "cursor" | "codex" => DEV,
        "chrome" | "msedge" | "firefox" | "brave" | "opera" | "vivaldi" => WEB,
        "vlc" | "mpv" | "wmplayer" | "mediaplayer" | "mpc-hc64" | "obs64" => MEDIA,
        "teams" | "ms-teams" | "zoom" | "discord" | "webex" => COMMS,
        "qbittorrent" | "transmission-qt" | "filezilla" | "idman" => TRANSFER,
        _ => GENERAL,
    }
}
#[derive(Default)]
pub struct Context {
    stamp: u64,
    disk_avg: u32,
    disk_last: u32,
    disk_samples: u32,
    disk_prediction: u32,
    pub evaluated: u32,
    pub confirmed: u32,
    misses: u8,
    pub disk_reads: u32,
    pub disk_risks: u32,
    pub builds: u32,
    scene: u8,
    commit_drop: u32,
    commit_risk: bool,
    class: usize,
    switched: u64,
    rapid: u8,
    idle: bool,
    hot: u8,
    last: Snapshot,
    at: u64,
    previous_drop: u32,
    risk: u32,
    patterns: [Pattern; 6],
    pub samples: u32,
    pub forecasts: u32,
    pub guarded: u32,
}
impl Context {
    pub fn signals(&mut self, now: u64, shell: u32, zoom: bool, build: bool, rate: Option<u32>) {
        let valid = self.stamp != 0 && (4000..=9000).contains(&now.saturating_sub(self.stamp));
        self.stamp = now;
        self.scene = match shell {
            3 => 1,
            _ if zoom && self.class == COMMS => 2,
            4 if matches!(self.class, COMMS | WEB) => 2,
            4 => 3,
            2 if self.class == COMMS => 2,
            2 => 4,
            _ if build => 5,
            _ => 0,
        };
        if build {
            self.builds = self.builds.saturating_add(1)
        }
        // Validate against the original threshold before adapting the next one.
        if let Some(rate) = rate.filter(|_| valid && self.disk_prediction != 0) {
            self.evaluated = self.evaluated.saturating_add(1);
            if rate >= self.disk_prediction {
                self.confirmed = self.confirmed.saturating_add(1);
                self.misses = self.misses.saturating_sub(1);
            } else {
                self.misses = (self.misses + 1).min(4)
            }
        }
        self.disk_prediction = 0;
        if !valid {
            self.disk_samples = 0;
            self.disk_last = 0
        }
        if let Some(kib) = rate {
            self.disk_reads = self.disk_reads.saturating_add(1);
            // Estimate the next interval from the slower of two sustained rates.
            let floor = kib.min(self.disk_last);
            let threshold =
                self.disk_avg.saturating_mul(2).clamp(8192, 65536) + (self.misses as u32) * 2048;
            if floor >= threshold {
                self.disk_prediction = threshold;
                self.disk_risks = self.disk_risks.saturating_add(1);
            }
            self.disk_last = kib;
            self.disk_avg = (self.disk_avg * 7 + kib.min(1048576)) / 8;
            self.disk_samples = self.disk_samples.saturating_add(1);
        } else {
            self.disk_last = 0;
            self.disk_samples = 0
        }
    }
    fn current(&self, now: u64) -> bool {
        self.stamp != 0 && now.saturating_sub(self.stamp) <= 9000
    }
    pub fn disk_title(&self, now: u64) -> &'static str {
        if !self.current(now) || self.disk_samples == 0 {
            loc!("Disk n/a", "Disk verisi yok")
        } else if self.disk_prediction > 0 {
            loc!("Disk load likely", "Disk yükü bekleniyor")
        } else if self.disk_samples < 2 {
            loc!("Disk learning", "Disk kullanımı öğreniliyor")
        } else {
            loc!("Disk normal", "Disk normal")
        }
    }
    fn reset_trend(&mut self) {
        self.commit_drop = 0;
        self.commit_risk = false;
        self.at = 0;
        self.previous_drop = 0;
        self.risk = 0;
        self.hot = 0;
    }
    pub fn gap(&mut self) {
        self.reset_trend();
        self.switched = 0;
        self.rapid = 0;
        self.stamp = 0;
        self.class = GENERAL;
        self.idle = false;
    }
    pub fn focus(&mut self, name: &str, now: u64) {
        let class = category(name);
        if class != self.class || self.idle {
            self.reset_trend();
        }
        self.idle = false;
        self.class = class;
        self.rapid = if self.switched != 0 && now.saturating_sub(self.switched) <= 4000 {
            (self.rapid + 1).min(3)
        } else {
            0
        };
        self.switched = now;
    }
    pub fn inactive(&mut self) {
        self.stamp = 0;
        self.idle = true;
        self.rapid = 0;
        self.reset_trend();
    }
    #[cfg(tray)]
    pub fn stable(&self,s:Snapshot,now:u64)->(u64,bool) {
        let age=now.saturating_sub(self.at);
        let safe=self.fresh(now) && !self.idle && !self.protect(now) &&
            !self.commit_risk && self.risk<32 && self.hot==0 &&
            self.disk_samples>=2 && self.disk_last<8192 &&
            s.total>0 && s.total==self.last.total && s.available>s.reserve(128) &&
            s.commit_left>s.reserve(256) && s.available.abs_diff(self.last.available)<=96 &&
            s.commit_left.abs_diff(self.last.commit_left)<=128 &&
            s.load(self.last).is_some_and(|p|p<70);
        (age,safe)
    }
    pub fn due(&self, now: u64) -> bool {
        self.at == 0 || now.saturating_sub(self.at) >= 4000
    }
    pub fn sample(&mut self, s: Snapshot, now: u64) {
        self.idle = false;
        let dt = now.saturating_sub(self.at);
        if self.at == 0
            || !(4000..=9000).contains(&dt)
            || s.total == 0
            || s.total != self.last.total
        {
            self.reset_trend();
        } else {
            self.samples = self.samples.saturating_add(1);
            self.hot = if s.load(self.last).is_some_and(|p| p >= 85) {
                (self.hot + 1).min(2)
            } else {
                0
            };
            // Normalize to a 15 s horizon. Require two declines and use the slower rate.
            let drop = self.last.available.saturating_sub(s.available);
            let projected = if drop >= 8 {
                ((drop as u64 * 15000 / dt).min((s.total / 10) as u64)) as u32
            } else {
                0
            };
            let loss = if s.commit_left == 0 {
                0
            } else {
                self.last.commit_left.saturating_sub(s.commit_left)
            };
            let projected_commit = ((loss as u64 * 15000 / dt).min((s.total / 10) as u64)) as u32;
            let sustained = projected_commit.min(self.commit_drop);
            self.commit_risk = sustained >= 32
                && s.commit_left <= s.reserve(sustained)
                && s.available <= s.reserve(s.total / 10);
            self.commit_drop = projected_commit;
            let pattern = &mut self.patterns[self.class];
            let floor = projected.min(self.previous_drop);
            // Use only past samples for the contextual prior. Never exceed the recent trend.
            self.risk = pattern
                .estimate()
                .map_or(floor, |avg| floor / 2 + avg.min(floor) / 2);
            pattern.learn(projected);
            self.previous_drop = projected;
            if self.commit_risk
                || (self.risk >= 32
                    && s.available > s.reserve(0)
                    && s.available <= s.reserve(self.risk))
            {
                self.forecasts = self.forecasts.saturating_add(1);
            }
        }
        self.last = s;
        self.at = if s.total == 0 { 0 } else { now };
        if self.protect(now) {
            self.guarded = self.guarded.saturating_add(1)
        }
    }
    fn fresh(&self, now: u64) -> bool {
        self.at != 0 && now.saturating_sub(self.at) <= 9000
    }
    pub fn imminent(&self, s: Snapshot, now: u64) -> bool {
        self.fresh(now)
            && s.total == self.last.total
            && ((self.commit_risk
                && s.commit_left != 0
                && s.commit_left <= self.last.commit_left
                && s.available <= s.reserve(s.total / 10))
                || (self.risk >= 32
                    && s.available > s.reserve(0)
                    && s.available <= s.reserve(self.risk)))
    }
    fn fast(&self, now: u64) -> bool {
        self.rapid >= 3 && now.saturating_sub(self.switched) <= 8000
    }
    pub fn quiet(&self, now: u64) -> bool {
        self.class == COMMS || (self.current(now) && matches!(self.scene, 1..=4))
    }
    pub fn protect(&self, now: u64) -> bool {
        (self.current(now) && (self.scene != 0 || self.disk_prediction != 0))
            || matches!(self.class, MEDIA | COMMS)
            || (!self.idle && self.fast(now))
            || (self.fresh(now) && self.hot >= 2 && matches!(self.class, DEV | TRANSFER))
    }
    pub fn title(&self, now: u64) -> &'static str {
        if self.current(now) {
            match self.scene {
                1 => return loc!("Likely game (D3D)", "Olası oyun (D3D)"),
                2 => return loc!("Possible meeting", "Olası toplantı"),
                3 => return loc!("Presentation", "Sunum"),
                4 => return loc!("Full screen", "Tam ekran"),
                5 => return loc!("Build tools active", "Derleme araçları etkin"),
                _ => {}
            }
        }
        if self.idle {
            return loc!("No recent input", "Yakın zamanda giriş yok");
        }
        if self.fast(now) {
            return loc!("Rapid switching", "Hızlı geçişler");
        }
        let hot = self.fresh(now) && self.hot >= 2;
        match self.class {
            DEV if hot => loc!(
                "Dev tools + high CPU",
                "Geliştirme araçları ve yüksek işlemci yükü"
            ),
            DEV => loc!("Dev tools", "Geliştirme araçları"),
            WEB => loc!("Browser", "Tarayıcı"),
            MEDIA => loc!("Media app", "Medya uygulaması"),
            COMMS => loc!("Communications", "İletişim"),
            TRANSFER => loc!("Transfer app", "Aktarım uygulaması"),
            _ if hot => loc!("High CPU", "Yüksek işlemci yükü"),
            _ => loc!("General", "Genel"),
        }
    }
}
#[cfg(selftest)]
pub fn tests() -> bool {
    if !compiler("rustc") || compiler("code") {
        return false;
    }
    let mut probe = Context::default();
    probe.focus("msedge", 1);
    for (i, (state, build, name)) in [
        (3, false, "Likely game (D3D)"),
        (4, false, "Possible meeting"),
        (5, true, "Build tools active"),
        (2, false, "Full screen"),
    ]
    .iter()
    .enumerate()
    {
        let now = 5000 + i as u64 * 5000;
        probe.signals(now, *state, false, *build, None);
        if !probe.protect(now) || probe.title(now) != *name || probe.protect(now + 10000) {
            return false;
        }
    }
    probe.gap();
    for (t, v, guard) in [
        (25000, 16000, false),
        (30000, 16000, true),
        (35000, 100, false),
        (40000, 50000, false),
        (55000, 50000, false),
    ] {
        probe.signals(t, 5, false, false, Some(v));
        if probe.protect(t) != guard || (probe.disk_title(t) == "Disk load likely") != guard {
            return false;
        }
    }
    if probe.evaluated != 1 || probe.confirmed != 0 || probe.misses != 1 {
        return false;
    }
    probe.signals(60000, 5, false, false, Some(60000));
    probe.signals(65000, 5, false, false, Some(60000));
    if probe.confirmed != 1 || probe.misses != 0 {
        return false;
    }
    probe.signals(66000, 5, false, false, None);
    if probe.disk_title(66000) != "Disk n/a" || probe.protect(66000) {
        return false;
    }
    probe.gap();
    probe.focus("zoom", 1000);
    probe.signals(2000, 5, true, false, None);
    if !probe.quiet(2000) || probe.title(2000) != "Possible meeting" {
        return false;
    }
    probe.gap();
    let mut mem = Snapshot::default();
    mem.total = 8000;
    mem.available = 1000;
    for (t, left) in [(60000, 700), (65000, 620), (70000, 540)] {
        mem.commit_left = left;
        probe.sample(mem, t);
        if probe.imminent(mem, t) != (t == 70000) {
            return false;
        }
    }
    let mut c = Context::default();
    c.focus("chrome", 1);
    let mut s = Snapshot::default();
    s.total = 8000;
    for (t, m) in [(1000, 700), (6000, 620), (11000, 540)] {
        s.available = m;
        c.sample(s, t);
        if c.imminent(s, t) != (t == 11000) {
            return false;
        }
    }
    if c.title(11000) != "Browser" || c.imminent(s, 21000) || c.protect(11000) {
        return false;
    }
    s.available = 560;
    c.sample(s, 16000);
    if c.imminent(s, 16000) {
        return false;
    }
    c.focus("zoom", 17000);
    if !c.protect(17000) || c.imminent(s, 17000) {
        return false;
    }
    c.inactive();
    if !c.protect(18000) || c.title(18000) != "No recent input" {
        return false;
    }
    c.gap();
    for t in 1..=4 {
        c.focus("unknown", t * 1000)
    }
    if !c.protect(4000) || c.protect(13000) {
        return false;
    }
    c.gap();
    c.focus("code", 20000);
    c.sample(s, 21000);
    s.available = 450;
    c.sample(s, 26000);
    s.available = 420;
    c.sample(s, 40000);
    c.due(45000) && !c.imminent(s, 40000) && !c.protect(40000) && c.forecasts == 1
}
