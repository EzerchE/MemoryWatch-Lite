//! Session-local feedback for routine checks. No timer or process handles.
use super::*;

#[derive(Default)]
pub struct Cadence {
    quiet:u8,
    idle:u8,
    #[cfg(qa)]
    pub slower:u32,
    #[cfg(qa)]
    pub skipped:u32,
    #[cfg(qa)]
    pub resets:u32,
}

impl Cadence {
    pub fn reset(&mut self) {
        #[cfg(qa)]
        if self.quiet>=3 || self.idle>=2 {self.resets=self.resets.saturating_add(1);}
        self.quiet=0;
        self.idle=0;
    }
    // A new observation takes precedence over the old streak immediately.
    fn learn(&mut self,idle:bool,fast:bool,urgent:bool) {
        if urgent || (!idle && !fast) {self.reset();}
        else if idle {
            self.quiet=0;
            self.idle=self.idle.saturating_add(1).min(3);
        } else {
            self.idle=0;
            self.quiet=self.quiet.saturating_add(1).min(8);
        }
    }
    pub fn active_ms(&self,base:u64)->u64 {
        if self.quiet>=3 {base.max(4000)} else {base}
    }
    pub fn idle_ms(&self,base:u64)->u64 {
        if self.idle>=2 {base.max(15000)} else {base}
    }
    fn thin(&self,age:u64,fast:bool,stable:bool)->bool {
        // One skipped analysis at most. The next poll is at most 4 s away.
        self.quiet>=5 && fast && stable && (4000..=4400).contains(&age)
    }
}

impl Detector {
    // Windows events and foreground changes can shorten an existing wait.
    pub fn wake(&mut self,now:u64) {
        self.cadence.reset();
        self.context_cost.reset();
        if self.start==0 {self.due=self.due.min(now.saturating_add(2000));}
    }
    fn fast(&self)->bool {
        self.start==0 && self.response.is_some_and(|(_,_,stall)| !stall) && self.latency_ms<=16
    }
    pub fn thin(&mut self,age:u64,stable:bool)->bool {
        let usual=self.cadence.thin(age,self.fast(),stable);
        let early=!usual && self.context_cost.costly() && self.cadence.quiet>=3 &&
            self.fast() && stable && (4000..=4400).contains(&age);
        if early {self.context_cost.save();}
        let skip=usual || early;
        #[cfg(qa)]
        if skip {self.cadence.skipped=self.cadence.skipped.saturating_add(1);}
        skip
    }
    pub fn adapt(&mut self,now:u64,energy:&energy::Energy,urgent:bool) {
        if self.start!=0 || self.recent(now) {self.cadence.reset();return;}
        self.cadence.learn(self.idle,self.fast(),urgent);
        let delay=if self.idle {self.cadence.idle_ms(energy.idle_ms())}
            else {self.cadence.active_ms(energy.interval())};
        let next=now.saturating_add(delay);
        if next>self.due {
            self.due=next;
            #[cfg(qa)]
            {self.cadence.slower=self.cadence.slower.saturating_add(1);}
        }
    }
}

#[cfg(stall_probe)]
pub(super) fn tests()->bool {
    let mut d=Detector::default();
    let e=energy::Energy::default();
    for i in 0..6 {
        d.response=Some((1,1,false));
        d.due=2000;
        d.adapt(0,&e,false);
        if d.due!=if i<2 {2000} else {4000} {return false;}
    }
    if !d.thin(4000,true) || d.thin(4500,true) || d.thin(8000,true) ||
        d.thin(4000,false) {return false;}
    d.wake(100);
    if d.due!=2100 || d.thin(4000,true) {return false;}
    d.idle=true;
    d.adapt(1000,&e,false);
    d.adapt(6000,&e,false);
    if d.due!=21000 {return false;}
    d.wake(7000);
    if d.due!=9000 {return false;}
    d.idle=false;
    d.due=9300;
    d.start=9000;
    d.adapt(9000,&e,false);
    d.wake(9100);
    if d.due!=9300 {return false;}
    d.start=0;
    for _ in 0..6 {d.adapt(9000,&e,false);}
    d.adapt(10000,&e,true);
    if d.thin(4000,true) {return false;}
    for _ in 0..6 {d.adapt(11000,&e,false);}
    d.latency_ms=32;
    d.adapt(12000,&e,false);
    if d.cadence.quiet!=0 || !replay() {return false;}
    d.cadence.quiet=3;
    d.latency_ms=0;
    d.context_cost.mean=700;
    d.context_cost.force_quiet();
    d.thin(4000,true) && !d.thin(8000,true) && !d.thin(4000,false) && d.context_cost.saved==1
}

// Feed the production context gate and scheduler a repeatable active workload.
#[cfg(stall_probe)]
fn replay()->bool {
    let mut d=Detector::default();
    let mut c=workload::Context::default();
    let e=energy::Energy::default();
    let (mut now,mut probes,mut passes)=(1000u64,0u32,0u32);
    while now<121000 {
        probes+=1;
        d.response=Some((1,1,false));
        d.due=now+2000;
        let mut urgent=false;
        if c.due(now) {
            let s=Snapshot::routine_fixture(now);
            let (age,stable)=c.stable(s,now);
            urgent=!stable;
            if !d.thin(age,stable) {
                c.signals(now,1,false,false,(passes>0).then_some(80));
                c.sample(s,now);
                passes+=1;
            }
        }
        d.adapt(now,&e,urgent);
        now=d.due;
    }
    let mut low=Snapshot::routine_fixture(now);
    low.available=100;
    let (_,stable)=c.stable(low,now);
    !stable && probes==34 && passes==18 && d.cadence.skipped==12 && c.samples==passes-1
}
