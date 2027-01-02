//! Time to two settled CPU intervals after an automatic launch.
#[cfg(tray)]
use super::*;

// Other history fields count days from the Windows FILETIME epoch (1601).
// Store days since 1970 so the day and duration together fit in four bytes.
const EPOCH: u32 = 134_774;
pub const BYTES: usize = 40;
#[derive(Default)]
pub struct Startup {
    // Five (UTC day, seconds) pairs for each power source, newest first.
    history: [[(u16, u16); 5]; 2],
    start: Option<u64>,
    last: u64,
    source: Option<bool>,
    quiet: bool,
    pub elapsed: u16,
    pub typical: u16,
    pub count: u8,
    pub slow: bool,
    pub settled: bool,
    pub invalid: bool,
}

impl Startup {
    #[cfg(tray)]
    pub fn observing(&self) -> bool { self.start.is_some() }
    pub fn begin(&mut self, now: u64) {
        *self = Self { history: self.history, start: Some(now), last: now, ..Default::default() };
    }
    pub fn encode(&self, out: &mut [u8]) {
        for (&(day, seconds), b) in self.history.iter().flatten().zip(out.chunks_exact_mut(4)) {
            b[..2].copy_from_slice(&day.to_le_bytes());
            b[2..].copy_from_slice(&seconds.to_le_bytes());
        }
    }
    pub fn decode(&mut self, data: &[u8], today: u32) {
        self.history = Default::default();
        for (row, bytes) in self.history.iter_mut().zip(data.chunks_exact(20)) {
            let mut n = 0;
            for b in bytes.chunks_exact(4) {
                let day = u16::from_le_bytes([b[0], b[1]]);
                let seconds = u16::from_le_bytes([b[2], b[3]]);
                if day != 0 && today.wrapping_sub(EPOCH + day as u32) < 30 && (30..=300).contains(&seconds) {
                    row[n] = (day, seconds);
                    n += 1;
                }
            }
        }
    }
    pub fn sample(&mut self, now: u64, dc: Option<bool>, load: Option<u32>, pressure: bool, today: u32) -> bool {
        let Some(start) = self.start else { return false };
        let dt = now.saturating_sub(self.last);
        let first = self.source.is_none();
        if dc.is_none() || (!first && (dc != self.source || load.is_none() || dt < 15000))
            || dt > 45000 || (first && dt >= 15000) {
            self.invalid = true;
            self.slow = false;
            self.start = None;
            return false;
        }
        self.last = now;
        let row = &mut self.history[(dc == Some(true)) as usize];
        if first {
            self.source = dc;
            let mut values = (*row).map(|(_, seconds)| seconds);
            values.sort_unstable();
            self.count = values.iter().filter(|&&s| s > 0).count() as u8;
            if self.count >= 3 {
                let n = self.count as usize;
                self.typical = (values[5 - n/2 - 1] + values[5 - (n+1)/2]) / 2;
            }
            return false;
        }
        let ms = now.saturating_sub(start);
        self.elapsed = (ms.min(300000) / 1000) as u16;
        self.slow = self.typical != 0 && self.elapsed >= self.typical + 30.max(self.typical.div_ceil(2));
        let quiet = !pressure && load.is_some_and(|v| v <= 40);
        if ms <= 300000 && self.quiet && quiet {
            self.start = None;
            self.settled = true;
            if let Ok(day @ 1..) = u16::try_from(today.saturating_sub(EPOCH)) {
                row.rotate_right(1);
                row[0] = (day, self.elapsed);
                return true;
            }
        }
        self.quiet = quiet;
        if ms >= 300000 { self.start = None; }
        false
    }
    #[cfg(tray)]
    pub fn describe(&self, t: &mut Text) {
        if self.invalid {
            let _ = local_write!(t, "Interrupted sign-in excluded", "Kesintili açılış değerlendirme dışı");
            return;
        }
        let state = if self.slow { loc!("Slow sign-in", "Yavaş açılış") }
            else if self.settled { loc!("Load settled", "Yük sakinleşti") }
            else if self.elapsed >= 300 { loc!("Still busy at limit", "Süre doldu, yük sürüyor") }
            else { loc!("Observing", "İzleniyor") };
        let _ = local_write!(t, "{} {}{} s", "{} {}{} sn", state, if self.settled {""} else {">="}, self.elapsed);
        if self.typical != 0 {
            let _ = local_write!(t, " | Typical {} s ({} runs)", " | Olağan {} sn ({} açılış)", self.typical, self.count);
        } else {
            let _ = local_write!(t, " | Prior runs {}/3", " | Önceki açılış {}/3", self.count);
        }
    }
}
#[cfg(selftest)]
pub fn tests() -> bool {
    let mut a = Startup::default();
    let mut data = [0; BYTES];
    for length in [30,45,30,90] {
        a.begin(0);
        for i in (0..=length).step_by(15) {
            let cpu = if i + 15 >= length { 25 } else { 90 };
            if a.sample(i*1000, Some(false), Some(cpu), false, EPOCH + 20500) != (i == length) {return false}
        }
        if !a.settled || a.slow != (length == 90) {return false}
        a.encode(&mut data);
        a = Startup::default();
        a.decode(&data,EPOCH + 20501);
    }
    for dc in [true, false] {
        a.begin(0);
        for i in 0..=20 {
            if a.sample(i*15000, Some(dc), Some(5), true,EPOCH + 20501) {return false}
        }
        if a.slow == dc || a.settled || (!dc && a.typical != 37) {return false}
    }
    for (time,dc) in [(46000,false),(15000,true)] {
        a.begin(0);
        a.sample(0,Some(false),None,false,EPOCH + 20501);
        a.sample(time,Some(dc),Some(20),false,EPOCH + 20501);
        if !a.invalid || a.slow {return false}
    }
    a.decode(&data,EPOCH + 20530);
    a.history == [[(0,0);5];2]
}
