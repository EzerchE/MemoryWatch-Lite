//! Main-thread cycles, never wall time or a CPU-frequency conversion.
use super::*;
#[link(name="kernel32",kind="raw-dylib")]
extern "system" {
    fn QueryThreadCycleTime(thread:H,cycles:*mut u64)->i32;
}
pub fn clock()->Option<u64> {
    let mut cycles=0;
    (unsafe{QueryThreadCycleTime(-2,&mut cycles)}!=0).then_some(cycles)
}
#[derive(Default)]
pub struct Meter {
    pub mean:u32, // thousands of cycles, smoothed with weight 1/4
    pub n:u32,
    pub signals:u32,
    quiet:u8,
    pub saved:u32,
}
impl Meter {
    pub fn record(&mut self,start:Option<u64>,useful:bool) {
        self.update(start.zip(clock()).and_then(|(a,b)|b.checked_sub(a)),useful);
    }
    fn update(&mut self,cycles:Option<u64>,useful:bool) {
        let Some(delta)=cycles.filter(|v|(1..=2_000_000_000).contains(v)) else {
            self.quiet=0;
            return;
        };
        let k=delta.div_ceil(1000) as u32;
        self.mean=if self.n==0 {k} else {(self.mean*3+k+2)/4};
        self.n=self.n.saturating_add(1);
        if useful {
            self.signals=self.signals.saturating_add(1);
            self.quiet=0;
        } else {
            self.quiet=self.quiet.saturating_add(1);
        }
    }
    pub fn costly(&self)->bool {
        (self.mean>=500 && self.quiet>=2) || (self.mean>=100 && self.quiet>=4)
    }
    pub fn save(&mut self) {self.saved=self.saved.saturating_add(1);}
    #[cfg(stall_probe)]
    pub fn force_quiet(&mut self) {self.quiet=2;}
    pub fn reset(&mut self) {self.quiet=0;}
}

#[cfg(stall_probe)]
pub fn tests()->bool {
    let mut m=Meter::default();
    m.update(Some(600000),false);
    if m.costly() {return false;}
    m.update(Some(600000),false);
    if !m.costly() {return false;}
    m.update(Some(600000),true);
    if m.costly() || m.signals!=1 {return false;}
    for _ in 0..4 {m.update(Some(200000),false);}
    if !m.costly() {return false;}
    m.update(None,false);
    if m.costly() || m.n!=7 {return false;}
    for _ in 0..30 {m.update(Some(3000),false);}
    !m.costly() && clock().is_some()
}
