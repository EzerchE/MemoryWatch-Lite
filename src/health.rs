//! Session-only evidence. No process names, file writes or additional wakeups.
#[cfg(tray)]
use super::*;

#[derive(Default)]
pub struct Track {
    streak: u8,
    pub episodes: u16,
}

impl Track {
    fn step(&mut self, high: bool) {
        if !high {
            self.streak = 0;
        } else if self.streak < 3 {
            self.streak += 1;
            if self.streak == 3 {
                self.episodes = self.episodes.saturating_add(1);
            }
        }
    }

    pub fn sustained(&self) -> bool {
        self.streak == 3
    }
}

#[derive(Default)]
pub struct Health {
    until: u64,
    last: u64,
    pub cpu: Track,
    pub memory: Track,
    pub samples: u16,
    peak: u32,
    phases: [(u32, u16); 2],
    pub floor: Option<u32>,
    pressure_samples: u16,
    pub observations: u32,
}

impl Health {
    pub fn begin(&mut self, now: u64) {
        self.until = now.saturating_add(300_000);
    }

    pub fn sample(&mut self, now: u64, cpu: Option<u32>, available: Option<u32>, pressure: bool) {
        if now.saturating_sub(self.last) > 45_000 {
            self.cpu.step(false);
            self.memory.step(false);
        }
        self.last = now;
        self.observations = self.observations.saturating_add(1);
        let opening = self.until != 0 && now <= self.until;
        self.memory.step(pressure);
        self.cpu.step(cpu.is_some_and(|v| v >= 85));
        if opening {
            if let Some(mib) = available {
                self.floor = Some(self.floor.unwrap_or(mib).min(mib));
            }
            if let Some(v) = cpu {
                self.samples = self.samples.saturating_add(1);
                self.peak = self.peak.max(v);
                let phase = &mut self.phases[(self.until - now < 240000) as usize];
                phase.0 = phase.0.saturating_add(v);
                phase.1 = phase.1.saturating_add(1);
            }
            self.pressure_samples = self.pressure_samples.saturating_add(pressure as u16);
        }
    }

    #[cfg(tray)]
    pub fn describe(&self, t: &mut Text, now: u64) {
        let _ = local_write!(t,
            "Sustained episodes | CPU {} | Memory pressure {}\n",
            "Uzun süren olaylar | İşlemci {} | Bellek baskısı {}\n",
            self.cpu.episodes, self.memory.episodes);
        if self.until == 0 {
            let _ = local_write!(t, "Sign-in not observed", "Oturum açılışı gözlenmedi");
            return;
        }
        let phase = if now <= self.until {
            loc!("Sign-in monitoring", "Açılış izleniyor")
        } else {
            loc!("Sign-in (5 min)", "Açılış (5 dk)")
        };
        let _ = local_write!(t, "{} | Pressure samples {}", "{} | Baskı örneği {}", phase, self.pressure_samples);
        if self.samples != 0 {
            let _ = local_write!(t, " | Peak CPU {}%", " | En yüksek CPU %{}", self.peak);
        }
        if let Some(mib) = self.floor {
            let _ = local_write!(t, " | Min free {} MiB", " | En az boş {} MiB", mib);
        }
        for (i, &(sum, n)) in self.phases.iter().enumerate() {
            if n > 0 {
                let period = if i == 0 {loc!("First minute", "İlk dakika")} else {loc!("Minutes 2–5", "2–5. dakika")};
                let _ = local_write!(t, " | {} mean CPU {}%", " | {} ort. CPU %{}", period, sum / n as u32);
            }
        }
    }
}

#[cfg(selftest)]
pub fn tests() -> bool {
    let mut h = Health::default();
    h.sample(1000, Some(99), Some(2), true);
    if h.floor.is_some() || h.samples != 0 { return false; }
    h = Health::default();
    h.begin(1000);
    for i in 1..=4 {
        h.sample(i*15000, Some(85), Some(500), true);
        if h.cpu.sustained() != (i >= 3) { return false; }
    }
    h.sample(120000, Some(91), Some(400), true);
    if h.cpu.sustained() || h.memory.sustained() { return false; }
    h.sample(135000, None, None, false);
    for i in 0..3 {
        h.sample(301000+i*15000, Some(if i==0 {88} else {99}), Some(if i==0 {600} else {1}), true);
    }
    h.cpu.episodes == 2 && h.memory.episodes == 2 && h.peak == 91 && h.floor == Some(400)
        && h.phases == [(340, 4), (179, 2)] && h.samples == 6 && h.pressure_samples == 6 && h.observations == 9
}
