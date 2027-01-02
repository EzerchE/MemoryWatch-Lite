//! Forecast a short-term approach to the monitor's heat guard.
//! Only Windows zone samples may change the guard.
#[derive(Default)]
pub struct Heat {
    key: u32,
    last: u64,
    temp: u32,
    slope: u32,
    pub risk: bool,
    pub reason: Option<u32>,
    pub checks: u32,
    pub warnings: u32,
    pub limited: u32,
}
impl Heat {
    pub fn reset(&mut self) {
        self.last = 0;
        self.risk = false;
        self.reason = None;
        self.slope = 0;
    }
    pub fn sample(&mut self, now: u64, key: u32, t: u32, cpu: Option<u32>, reason: Option<u32>) {
        let dt = now.saturating_sub(self.last);
        let rate = if key != 0
            && self.key == key
            && self.temp != 0
            && self.last != 0
            && (15000..=45000).contains(&dt)
            && t > self.temp
        {
            (t - self.temp) * 60000 / dt as u32
        } else {
            0
        };
        self.reason = reason;
        let limited = self.throttled();
        // Use the slower of two consecutive slopes in tenths of C/minute.
        let trend = rate.min(self.slope);
        self.risk = reason.unwrap_or(0) == 0
            && (750..850).contains(&t)
            && cpu.is_some_and(|n| n >= 35)
            && trend >= 20
            && t + trend >= 850;
        self.checks += reason.is_some() as u32;
        self.warnings += self.risk as u32;
        self.limited += limited as u32;
        self.last = now;
        self.temp = t;
        self.key = key;
        self.slope = rate;
    }
    pub fn throttled(&self) -> bool {
        self.reason.is_some_and(|x| x & 1 != 0)
    }
}

#[cfg(stall_probe)]
pub fn tests() -> bool {
    let mut h = Heat::default();
    for (i, t) in [740, 770, 800].into_iter().enumerate() {
        h.sample(15000 * (i + 1) as u64, 1, t, Some(50), Some(0));
        if h.risk != (i == 2) {
            return false;
        }
    }
    h.sample(60000, 1, 810, Some(60), Some(2));
    if h.risk || h.throttled() {
        return false;
    }
    h.sample(75000, 1, 830, Some(60), Some(1));
    if !h.throttled() || h.risk {
        return false;
    }
    h.sample(90000, 2, 840, Some(60), None);
    if h.risk || h.throttled() {
        return false;
    }
    h.sample(105000, 2, 842, Some(80), Some(0));
    h.sample(180000, 2, 848, Some(80), Some(0));
    !h.risk && h.limited == 1 && h.warnings == 1
}
