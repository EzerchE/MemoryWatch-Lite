//! Combine existing low-memory, CPU and I/O signals with the busiest GPU engine.
use super::*;
const CPU: u8 = 1;
const GPU: u8 = 2;
const DISK: u8 = 4;
const RAM: u8 = 8;

pub(crate) struct Balance {
    pub gpu: energy::gpu::Gpu,
    prev: u8,
    active: u8,
    at: u64,
    events: u32,
    graphics: Option<u32>,
    load: Option<u32>,
    #[cfg(qa)]
    pub metrics: [u32; 5],
}

fn decide(
    prev: u8,
    load: Option<u32>,
    gpu: Option<u32>,
    disk: bool,
    tight: bool,
    low: bool,
) -> (u8, u8) {
    let bits = (load.is_some_and(|x| x >= 85) as u8) * CPU
        | (gpu.is_some_and(|x| x >= 90) as u8) * GPU
        | (disk as u8) * DISK
        | ((tight || low) as u8) * RAM;
    // Storage is already debounced across successive read intervals.
    (bits, (bits & prev) | (bits & DISK) | (low as u8) * RAM)
}
impl Balance {
    pub fn reset(&mut self) {
        self.prev = 0;
        self.active = 0;
        self.at = 0;
        self.graphics = None;
        self.gpu.reset();
    }
    pub fn needs_evidence(&self) -> bool {
        self.prev != 0
    }
    pub fn group_gpu(&self, belongs: impl Fn(u32) -> bool) -> Option<u8> {
        self.graphics.and_then(|_| self.gpu.group(belongs))
    }
    pub fn share(&self, id: u32) -> Option<u8> {
        self.graphics.and_then(|_| self.gpu.share(id))
    }
    pub fn flags(&self, now: u64) -> u8 {
        if self.at != 0 && now.wrapping_sub(self.at) <= 45000 {
            self.active
        } else {
            0
        }
    }
    pub fn constrained(&self, now: u64) -> bool {
        self.flags(now) != 0
    }
    pub fn protect(&self, now: u64) -> bool {
        self.flags(now) & (GPU | DISK) != 0
    }
    pub fn cpu(&self, now: u64) -> bool {
        self.flags(now) & CPU != 0
    }
    pub fn memory(&self, now: u64) -> bool {
        self.flags(now) & RAM != 0
    }
    pub fn describe(&self, t: &mut Text, now: u64, enabled: bool) {
        if self.at == 0 || now.wrapping_sub(self.at) > 45000 {
            return;
        }
        let _ = write!(t, "CPU ");
        for (v, sep) in [(self.load, " | GPU "), (self.graphics, " | ")] {
            if let Some(x) = v {
                let _ = write!(t, "{}%", x);
            } else {
                let _ = write!(t, "—");
            }
            let _ = write!(t, "{}", sep);
        }
        let f = self.flags(now);
        if f == 0 {
            let _ = writeln!(
                t,
                "{}",
                loc!("No sustained pressure detected", "Sürekli baskı saptanmadı")
            );
            return;
        }
        let _ = write!(t, "{}", loc!("Pressure ", "Baskı "));
        for (bit, label) in [
            (CPU, "CPU"),
            (GPU, "GPU"),
            (DISK, loc!("Disk", "Disk")),
            (RAM, "RAM"),
        ] {
            if f & bit != 0 {
                let _ = write!(t, "{} ", label);
            }
        }
        let _ = writeln!(
            t,
            "{}",
            if !enabled {
                loc!("| Monitor only", "| Yalnız izleme")
            } else if self.protect(now) {
                loc!("| App changes paused", "| Uygulama ayarları beklemede")
            } else {
                loc!("| Verified profiles only", "| Yalnız doğrulanmış profiller")
            }
        );
    }
}
impl Target {
    pub unsafe fn balance_load(&mut self, e: &mut energy::Energy, now: u64, low: bool) {
        let disk = self.timing.disk_busy(now);
        let s = e.prev;
        let b = &mut self.balance;
        if b.events != e.power_events || now.wrapping_sub(b.at) > 45000 {
            b.reset();
            b.events = e.power_events;
        }
        b.load = e.load;
        b.graphics = b.gpu.sample(now);
        (b.prev, b.active) = decide(b.prev, b.load, b.graphics, disk, Lease::tight(s), low);
        b.at = now;
        #[cfg(qa)]
        {
            if let Some(g) = b.graphics {
                b.metrics[0] += 1;
                b.metrics[1] = b.metrics[1].max(g);
            }
            b.metrics[2] |= b.active as u32;
            b.metrics[3] += (b.active.count_ones() > 1) as u32;
            b.metrics[4] += b.protect(now) as u32;
        }
        let guard = b.protect(now);
        let busy = b.constrained(now);
        if guard || (busy && self.lease.calibrating && self.lease.handle != 0) {
            self.restore();
        }
    }
    pub unsafe fn finish_balance(&mut self, e: &mut energy::Energy, now: u64) {
        let slow = self.families.slow(now);
        if self.lease.handle != 0 && (slow || self.group_member(self.slot, now)) {
            self.restore();
        }
        e.finish(self.enabled(), self.balance.constrained(now) || slow);
    }
}

#[cfg(bg_probe)]
pub(super) fn tests() -> bool {
    let (all, one) = decide(0, Some(90), Some(95), true, true, false);
    let (_, two) = decide(all, Some(85), Some(90), true, true, false);
    all == 15
        && one == DISK
        && two == 15
        && decide(all, Some(84), None, false, false, false).1 == 0
        && decide(0, None, None, false, false, true).1 == RAM
        && decide(all, Some(88), None, false, true, false).1 == (CPU | RAM)
}
