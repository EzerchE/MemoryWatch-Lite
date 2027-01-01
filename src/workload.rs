//! Session-only context. App categories can veto changes, never grant access.
use super::performance::{Pattern, Snapshot};
const GENERAL: usize = 0;
const DEV: usize = 1;
const WEB: usize = 2;
const MEDIA: usize = 3;
const COMMS: usize = 4;
const TRANSFER: usize = 5;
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
    fn reset_trend(&mut self) {
        self.at = 0;
        self.previous_drop = 0;
        self.risk = 0;
        self.hot = 0;
    }
    pub fn gap(&mut self) {
        self.reset_trend();
        self.switched = 0;
        self.rapid = 0;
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
        self.idle = true;
        self.rapid = 0;
        self.reset_trend();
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
            let pattern = &mut self.patterns[self.class];
            let floor = projected.min(self.previous_drop);
            // Use only past samples for the contextual prior. Never exceed the recent trend.
            self.risk = pattern
                .estimate()
                .map_or(floor, |avg| floor / 2 + avg.min(floor) / 2);
            pattern.learn(projected);
            self.previous_drop = projected;
            if self.risk >= 32 && s.available > s.reserve(0) && s.available <= s.reserve(self.risk)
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
            && self.risk >= 32
            && s.available > s.reserve(0)
            && s.available <= s.reserve(self.risk)
    }
    fn fast(&self, now: u64) -> bool {
        self.rapid >= 3 && now.saturating_sub(self.switched) <= 8000
    }
    pub fn protect(&self, now: u64) -> bool {
        matches!(self.class, MEDIA | COMMS)
            || (!self.idle && self.fast(now))
            || (self.fresh(now) && self.hot >= 2 && matches!(self.class, DEV | TRANSFER))
    }
    pub fn title(&self, now: u64) -> &'static str {
        if self.idle {
            return "No recent input";
        }
        if self.fast(now) {
            return "Rapid switching";
        }
        let hot = self.fresh(now) && self.hot >= 2;
        match self.class {
            DEV if hot => "Dev tools + high CPU",
            DEV => "Dev tools",
            WEB => "Browser",
            MEDIA => "Media app",
            COMMS => "Communications",
            TRANSFER => "Transfer app",
            _ if hot => "High CPU",
            _ => "General",
        }
    }
}
#[cfg(selftest)]
pub fn tests() -> bool {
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
