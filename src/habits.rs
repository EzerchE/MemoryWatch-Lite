// Online next-app model. No windows, handles, event logs or paths retained.
use super::*;
#[path="forecast.rs"]
mod forecast;
const N: usize = 24;
const GAP: u64 = 300_000;
type Name = [u8; 64];

// Every transition row has 24 counters with a combined maximum of 32.
// Unary runs with zero separators need at most 56 bits. The zero row is
// all zeroes. Expand only the row being read, never the whole table.
#[derive(Clone, Copy, Default)]
struct Packed([u8; 7]);
impl Packed {
    fn encode(row: [u8; N]) -> Self {
        let mut bits = 0u64;
        let mut offset = 0;
        for count in row {
            bits |= ((1u64 << count) - 1) << offset;
            offset += count as u32 + 1;
        }
        let mut packed = Self::default();
        packed.0.copy_from_slice(&bits.to_le_bytes()[..7]);
        packed
    }
    fn decode(self) -> [u8; N] {
        let mut raw = [0; 8];
        raw[..7].copy_from_slice(&self.0);
        let mut bits = u64::from_le_bytes(raw);
        let mut row = [0; N];
        for value in &mut row {
            if bits == 0 { break; }
            *value = bits.trailing_ones() as u8;
            bits >>= *value + 1;
        }
        row
    }
}

pub enum Change {
    Start,
    Same,
    Switch,
}
// One rolling result window per source app. Never score the updated row.
#[derive(Clone,Copy,Default)]
struct Accuracy { bits:u8, n:u8 }
impl Accuracy {
    fn add(&mut self, correct:bool) {
        self.bits = (self.bits << 1) | correct as u8;
        self.n = (self.n + 1).min(8);
    }
    fn weak(self) -> bool {
        self.n >= 4 && self.bits.count_ones()*2 < self.n as u32
    }
}
pub struct Model {
    accuracy: [Accuracy; N],
    forecast: forecast::Forecast,
    pub engine: performance::Engine,
    patterns: [performance::Pattern; N],
    names: [Name; N],
    ids: [u64; N],
    recent: [u64; N],
    counts: [Packed; N],
    current: usize, // one-based, zero means no active context
    previous: usize,
    last_wall: u64,
    last_awake: u64,
    changes: u32,
    forecasts: u32,
    hits: u32,
    baseline: u32,
}
impl Model {
    pub fn clear(&mut self) {
        self.forecast = Default::default();
        self.engine = Default::default();
        self.patterns.fill(Default::default());
        self.names.fill([0; 64]);
        self.ids.fill(0);
        self.recent.fill(0);
        self.counts.fill(Packed::default());
        self.accuracy.fill(Accuracy::default());
        self.break_chain();
        self.changes = 0;
        self.forecasts = 0;
        self.hits = 0;
        self.baseline = 0;
    }
    pub fn break_chain(&mut self) {
        self.forecast.reset();
        self.engine.reset_interval();
        self.current = 0;
        self.previous = 0;
    }
    fn index(&mut self, key: Name) -> usize {
        let id = key
            .iter()
            .fold(14695981039346656037u64, |v, b| {
                (v ^ *b as u64).wrapping_mul(1099511628211)
            })
            .max(1);
        if let Some(i) = self.ids.iter().position(|&v| v == id) {
            self.names[i] = key;
            return i;
        }
        let i = self.ids.iter().position(|&n| n == 0).unwrap_or_else(|| {
            (0..N)
                .filter(|&j| j + 1 != self.current)
                .min_by_key(|&j| self.recent[j])
                .unwrap()
        });
        self.forecast.forget(i);
        self.accuracy[i] = Accuracy::default();
        self.patterns[i] = Default::default();
        self.ids[i] = id;
        self.names[i] = key;
        self.counts[i] = Packed::default();
        for packed in &mut self.counts {
            let mut row = packed.decode();
            if row[i] != 0 {
                row[i] = 0;
                *packed = Packed::encode(row);
            }
        }
        if self.previous == i + 1 {
            self.previous = 0;
        }
        i
    }
    #[cfg(tray)]
    pub fn export(&self, bytes: &mut [u8]) {
        for i in 0..N {
            let row = &mut bytes[i * 32..][..32];
            row[..8].copy_from_slice(&self.ids[i].to_le_bytes());
            row[8..].copy_from_slice(&self.counts[i].decode());
        }
    }
    #[cfg(tray)]
    pub fn import(&mut self, bytes: &[u8], age: u32) {
        self.clear();
        for i in 0..N {
            let row = &bytes[i * 32..][..32];
            self.ids[i] = u64::from_le_bytes(row[..8].try_into().unwrap());
            if row[8..].iter().map(|&v| v as u32).sum::<u32>() <= 32 {
                let values = core::array::from_fn(|j| row[j + 8] >> (age / 7).min(7));
                self.counts[i] = Packed::encode(values);
            }
        }
    }
    pub(super) fn predict(&self) -> Option<(usize,u32,u32)> {
        if self.accuracy[self.current.checked_sub(1)?].weak() {return None;}
        self.candidate()
    }
    fn candidate(&self) -> Option<(usize, u32, u32)> {
        if self.previous == 0 {
            return None;
        }
        let row = self.counts[self.current.checked_sub(1)?].decode();
        let total = row.iter().map(|&v| v as u32).sum::<u32>();
        if total < 4 {
            return None;
        }
        let best = *row.iter().max()?;
        if row.iter().filter(|&&v| v == best).count() != 1 {
            return None;
        }
        let i = row.iter().position(|&v| v == best)?;
        (self.names[i][0] != 0).then_some((i, best as u32, total))
    }
    #[cfg(selftest)]
    fn observe(&mut self, key: Name, wall: u64, awake: u64) {
        self.event(key, wall, awake, Default::default());
    }
    #[cfg(tray)]
    pub fn protected(&self, name: &Name, now: u64) -> bool {
        self.current == 0
            || now.saturating_sub(self.last_wall) > GAP
            || self.names[self.current - 1] == *name
            || self
                .candidate()
                .is_some_and(|(i, _, _)| self.names[i] == *name)
    }
    pub fn expected(&self, now: u64) -> Option<u32> {
        if now.saturating_sub(self.last_wall) > GAP {
            return None;
        }
        self.patterns[self.predict()?.0].estimate()
    }
    pub fn should_yield(&self, now: u64, s: performance::Snapshot) -> bool {
        if s.total == 0 || now.saturating_sub(self.last_wall) > 30000 {
            return false;
        }
        let Some((_, votes, total)) = self.predict() else {
            return false;
        };
        if votes * 4 < total * 3 {
            return false;
        }
        self.expected(now)
            .is_some_and(|drop| drop >= 32 && s.available <= s.reserve(drop))
    }
    pub fn event(&mut self, key: Name, wall: u64, awake: u64, s: performance::Snapshot) -> Change {
        let gap = wall.saturating_sub(self.last_wall);
        if gap > GAP || gap.saturating_sub(awake.saturating_sub(self.last_awake)) > 2000 {
            self.break_chain();
        }
        self.last_wall = wall;
        self.last_awake = awake;
        if self.current != 0 && self.names[self.current - 1] == key {
            return Change::Same;
        }
        // The interval just ended in the outgoing app's context.
        let mut initial = performance::Pattern::default();
        let slot = if self.current == 0 {
            &mut initial
        } else {
            &mut self.patterns[self.current - 1]
        };
        self.engine.context.focus(label(&key), wall);
        self.engine.sample(s, wall, slot);
        // Score BEFORE eviction and before updating any count.
        let mut decay = false;
        if let Some((guess, _, _)) = self.candidate() {
            let correct = self.names[guess] == key;
            let record = &mut self.accuracy[self.current - 1];
            if !record.weak() {
                self.forecasts += 1;
                self.hits += correct as u32;
                self.baseline += (self.previous != 0 && self.names[self.previous - 1] == key) as u32;
            }
            // Shadow scoring lets a suppressed prediction recover without
            // removing protection from the potential next app.
            record.add(correct);
            decay = !correct && record.weak();
        }
        let next = self.index(key);
        self.forecast.switch(self.current,next,wall);
        if self.current != 0 {
            let begin = forecast::clock();
            let mut row = self.counts[self.current - 1].decode();
            if decay || row.iter().map(|&v| v as u32).sum::<u32>() >= 32 {
                for v in row.iter_mut() {
                    *v /= 2;
                }
            }
            row[next] += 1;
            self.counts[self.current - 1] = Packed::encode(row);
            self.forecast.timing(begin,forecast::clock(),wall);
            self.changes += 1;
        }
        self.recent[next] = wall;
        self.previous = self.current;
        self.current = next + 1;
        if self.previous == 0 {
            Change::Start
        } else {
            Change::Switch
        }
    }
    #[cfg(tray)]
    pub fn summary(&self, line: &mut Text, wall: u64) {
        if self.current != 0 && self.accuracy[self.current-1].weak() {
            let _ = write!(line, "{}",loc!("Relearning app switches","Uygulama geçişleri yeniden öğreniliyor"));
            return;
        }
        if wall.saturating_sub(self.last_wall) <= GAP {
            if let Some((index, n, total)) = self.predict() {
                let _ = local_write!(
                    line,
                    "Next likely app: {}  ({}% of weighted switches)",
                    "Sıradaki olası uygulama {} (ağırlıklı geçişlerin %{} kadarı)",
                    label(&self.names[index]),
                    100 * n / total
                );
                return;
            }
        }
        let _ = local_write!(
            line,
            "Learning app switches | No clear prediction",
            "Uygulama geçişleri öğreniliyor | Henüz net tahmin yok"
        );
    }
    #[cfg(tray)]
    pub fn stats(&self, line: &mut Text) {
        let _ = local_write!(
            line,
            "{} switches | {} correct out of {} predictions",
            "{} geçiş | {} doğru / {} tahmin",
            self.changes,
            self.hits,
            self.forecasts
        );
    }
    #[cfg(all(tray, qa))]
    pub unsafe fn report(
        &self,
        h: &yielding::Hint,
        bg: (u32, u32, u32),
        scan: (u32, u32, u32, u32),
        tempo: u8,
        stalls: &stall::Detector,
        svc: &services::Monitor,
        e: &energy::Energy,
        graph: &impact::Graph,
        evidence: &evidence::Monitor,
        cool_applied:u32,
        cool_pairs:u32,
        balance:[u32;5],
        gpu_peak_kib:u32,
        groups:[u32;5],learning:[u32;13],
        timing:(u32,u32,usize,usize,u64,[u32;6]),
        pairs:(u32,u32),
    ) {
        #[link(name = "kernel32", kind = "raw-dylib")]
        extern "system" {
            fn GetStdHandle(which: u32) -> H;
        }
        let mut bytes = [0; 1536];
        let mut text = Text {
            buf: &mut bytes,
            len: 0,
        };
        let _ = write!(
            text,
            "switches={} predictions={} hits={} previous_app_hits={} model_bytes={} intervals={} applied={} restored={} fault={} cpu_baseline={} cpu_alerts={} seen={} checks={} applied_bg={} tempo={} probes={} stalls={} services={} hosts={} measured={} shared={} linked={} with_links={} commit_mib={} cpu_ms={} context_samples={} ram_forecasts={} guarded={} disk_samples={} disk_forecasts={} build_samples={} disk_checked={} disk_hits={} scans={} minimized={} supported={} learned={} energy_samples={} dc={} rates={} mean_mw={} zones={} max_deci_c={} monitor_eco={} reduced={} link_checks={} link_samples={} link_events={} net_checks={} net_paths={} net_bridges={} net_signals={} vpn_seen={} vpn_busy={} remote_tcp={} routed={} remote_busy={} remote_hits={} energy_adapted={} ac_profile={} dc_profile={} health_samples={} startup_samples={} cpu_events={} memory_events={} settle_seconds={} settled={} slow={} evidence_scans={} matched_processes={} codec_samples={} codec_ns={} return_probes={} last_reply_ms={} store_reads={} store_pairs={} store_sum_tenths={} store_peak_kib={} commit_pct={} commit_left_mib={} page_used_mib={} page_size_mib={} extra_wait_s={} io_pairs={} read_us={} usual_us={} pages_sec={} cost_ms_sec={} io_delays={} priority_pairs={} priority_skips={} cadence_slower={} cadence_skipped={} cadence_resets={}",
            self.changes,
            self.forecasts,
            self.hits,
            self.baseline,
            size_of::<Model>(),
            self.engine.intervals,h.applied,h.restored,h.fault as u8,self.engine.alerts.baseline().unwrap_or(101),self.engine.alerts.count,bg.0,bg.1,bg.2,tempo,stalls.checks,stalls.episodes,svc.running,svc.hosts,svc.measured,svc.shared,svc.linked,svc.protected,svc.commit,svc.cpu_ms,self.engine.context.samples,self.engine.context.forecasts,self.engine.context.guarded,self.engine.context.disk_reads,self.engine.context.disk_risks,self.engine.context.builds,self.engine.context.evaluated,self.engine.context.confirmed,scan.0,scan.1,scan.2,scan.3,e.samples,e.on_battery,e.rates,e.watts_sum/e.rates.max(1) as u64,e.zones,e.max_zone,e.eco_samples,e.reduced,graph.checks,graph.pairs,graph.linked,graph.scans,graph.routes,graph.bridges,graph.vetoes,graph.traffic.vpn_seen,graph.traffic.vpn_busy,graph.traffic.sessions,graph.traffic.routed,graph.traffic.remote_busy,graph.remote_hits,e.adapted,e.status(GetTickCount64()).6,e.status(GetTickCount64()).7,e.health.observations,e.health.samples,e.health.cpu.episodes,e.health.memory.episodes,e.startup.elapsed,e.startup.settled as u8,e.startup.slow as u8,evidence.scans,evidence.matched,self.forecast.samples,self.forecast.codec_ns,self.forecast.returns,self.forecast.last_ms,evidence.meter.reads,evidence.meter.pairs,evidence.meter.sum,evidence.meter.peak_kib,timing.0,timing.1,timing.2,timing.3,timing.4,timing.5[0],timing.5[1],timing.5[2],timing.5[3],timing.5[4],timing.5[5],pairs.0,pairs.1,stalls.cadence.slower,stalls.cadence.skipped,stalls.cadence.resets,
        );
        write(GetStdHandle(-11i32 as u32), &text.buf[..text.len]);
        text.len=0;
        let (limit,events,hit,fp,miss)=e.heat.metrics();
        let _=write!(text," sensor={} power_events={} cost_context={} cost_discovery={} cost_service={} cost_heat={} cost_saved={} cost_signals={} cost_runs={} temp_cpu={} temp_gpu={} temp_ssd={} temp_board={} hwinfo={} reason_checks={} heat_risk={} heat_limited={} heat_limit={} heat_events={} heat_hits={} heat_false={} heat_missed={} heat_skipped={} heat_filtered={} clock_samples={} clock_min={} clock_max={} heat_compared={} heat_rejected={} heat_censored={} heat_ready={} fallback={}",
            e.sensor,e.power_events,stalls.context_cost.mean,stalls.discovery_cost.mean,stalls.service_cost.mean,e.thermal_cost.mean,
            [ &stalls.context_cost,&stalls.discovery_cost,&stalls.service_cost,&e.thermal_cost ].iter().map(|m|m.saved as u64).sum::<u64>(),
            stalls.context_cost.signals,stalls.context_cost.n,
            e.devices.values[0],e.devices.values[1],e.devices.values[2],e.devices.values[3],e.devices.shared_samples,e.heat.checks,e.heat.warnings,e.heat.limited,limit,events,hit,fp,miss,e.heat.skipped,e.heat.filtered,e.clock.valid,e.clock.low,e.clock.high,e.heat.compared,e.heat.rejected,e.heat.censored,e.heat.evidence().3 as u8,if e.sensor==0{e.devices.fallback(GetTickCount64()).map_or(0,|x|x.0+1)}else{0}
        );
        write(GetStdHandle(-11i32 as u32), &text.buf[..text.len]);
        text.len=0;
        let _=writeln!(text," cool_matches={} cool_applied={} cool_pairs={} gpu_samples={} gpu_peak={} pressure_mask={} combined={} app_pauses={} gpu_peak_kib={} app_intervals={} app_cpu={} app_gpu={} app_read={} app_ram={} app_gpu_valid={} app_io_valid={} groups={} group_max={} group_mib={} group_fg={} group_gpu={} group_updates={} group_profiles={} group_leaks={} group_risks={} group_growth_scored={} group_growth_hits={} group_freeze_scored={} group_freeze_hits={} group_growth_missed={} group_freeze_missed={} group_growth_trials={} group_freeze_trials={} group_selected={}",evidence.hot_matches,cool_applied,cool_pairs,balance[0],balance[1],balance[2],balance[3],balance[4],gpu_peak_kib,evidence.load_stats[4],evidence.load_stats[0],evidence.load_stats[1],evidence.load_stats[2],evidence.load_stats[3],evidence.load_stats[5],evidence.load_stats[6],groups[0],groups[1],groups[2],groups[3],groups[4],learning[0],learning[1],learning[2],learning[3],learning[4],learning[5],learning[6],learning[7],learning[8],learning[9],learning[10],learning[11],learning[12]);
        write(GetStdHandle(-11i32 as u32), &text.buf[..text.len]);
    }
}
#[cfg(selftest)]
#[inline(never)]
pub fn tests() -> bool {
    if size_of::<[Packed; N]>() != 168 {return false;}
    for i in 0..N {
        for j in 0..N {
            for n in 0..=32u8 {
                let mut row = [0;N];
                row[i] = n;
                row[j] += 32-n;
                if Packed::encode(row).decode() != row {return false;}
            }
        }
    }
    for n in 0..=32 {
        let mut row = [0;N];
        for i in 0..n { row[(i*7)%N] += 1; }
        if Packed::encode(row).decode() != row {return false;}
    }
    let mut model: Model = unsafe { zeroed() };
    if !forecast::tests(&mut model) {return false;}
    let app = |id: u8| {
        let mut k = [0; 64];
        k[0] = id;
        k
    };
    model.observe(app(1),1000,1000);
    model.observe(app(2),2000,2000);
    model.observe(app(1),8000,8000);
    model.bind_return(8,9);
    model.probe_return(8,10,8100,60,false,None);
    if model.forecast.returns != 0 {return false;}
    model.observe(app(2),9000,9000);
    model.bind_return(7,8);
    model.probe_return(7,8,9100,42,false,None);
    model.probe_return(7,8,9200,50,false,None);
    if model.forecast.returns != 1 || model.forecast.last_ms != 42 {return false;}
    model.clear();
    // A gains headroom, B loses 200 MiB. At A, anticipate B's dip,
    // which differs from the session-wide mean of 100 MiB.
    let mut s = performance::Snapshot::default();
    s.total = 8000;
    for i in 1..=9 {
        s.available = if i % 2 == 1 { 550 } else { 750 };
        model.event(app(if i % 2 == 1 { 1 } else { 2 }), i * 2000, i * 2000, s);
    }
    let mut ample = s;
    ample.available = 2000;
    if !model.should_yield(18000, s)
        || model.should_yield(18000, ample)
        || model.should_yield(48001, s)
        || model.should_yield(18000, Default::default())
    {
        return false;
    }
    if model.expected(18000) != Some(200)
        || model.engine.delay(s, 18000, 9000, model.expected(18000)) != 6000
        || model.engine.delay(s, 18000, 9000, None) != 9000
        || model.expected(18001 + GAP).is_some()
    {
        return false;
    }
    model.clear();
    if model.engine.intervals != 0 || model.patterns.iter().any(|p| p.estimate().is_some()) {
        return false;
    }
    let mut t = 0;
    let mut add = |m: &mut Model, id| {
        t += 100;
        m.observe(app(id), t, t);
    };
    // Twenty-two transitions. The first twelve warm up three outgoing rows.
    for i in 0..23 {
        add(&mut model, 1 + i % 3);
    }
    if (model.forecasts, model.hits, model.baseline) != (10, 10, 0) {
        return false;
    }
    model.clear();
    for _ in 0..4 {
        add(&mut model, 1);
        add(&mut model, 1);
        add(&mut model, 2);
    }
    if model.changes != 7 || model.forecasts != 0 {
        return false;
    }
    add(&mut model, 1);
    if model.predict() != Some((1, 4, 4)) {
        return false;
    }
    let src = model.current-1;
    for _ in 0..3 {model.accuracy[src].add(false);}
    if model.predict().is_none() {return false;}
    model.accuracy[src].add(false);
    if model.predict().is_some() || model.candidate().is_none() || model.expected(model.last_wall).is_some() {return false;}
    for _ in 0..8 {model.accuracy[src].add(true);}
    if model.predict().is_none() || model.accuracy[src].bits!=255 {return false;}
    model.accuracy[src]=Accuracy::default();
    add(&mut model, 3);
    if model.forecasts != 1 || model.hits != 0 {
        return false;
    }
    for _ in 0..80 {
        add(&mut model, 1);
        add(&mut model, 3);
    }
    add(&mut model, 1);
    if model.predict().map(|x| x.0) != Some(2) || model.hits < 100 {
        return false;
    }
    let before = model.changes;
    model.observe(app(2), t + GAP + 1, t + GAP + 1);
    model.observe(app(3), t + GAP + 9000, t + GAP + 100);
    if model.changes != before {
        return false;
    }
    model.clear();
    for i in 1..=N + 1 {
        model.observe(app(i as u8), i as u64, i as u64);
    }
    if model.names[0] != app((N + 1) as u8)
        || model.counts[0].decode() != [0; N]
        || model.counts[N - 1].decode()[0] != 1
    {
        return false;
    }
    model.clear();
    for (i, k) in [1, 2, 1, 2, 1, 3, 1, 3, 1].iter().enumerate() {
        model.observe(app(*k), i as u64, i as u64);
    }
    model.predict().is_none() && model.forecasts == 0 && size_of::<Model>() < 3072
}
