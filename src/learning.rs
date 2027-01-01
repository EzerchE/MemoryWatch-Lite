// Per-application feedback. Index zero is reserved for missing identities.
const PROFILES: usize = 35;
#[derive(Default, Copy, Clone)]
struct Model {
    updated: u64,
    trials: u32,
    efficiency: u64, // per mille of pre-trim private WS still absent
    weak: u8,
    until: u64,
}
impl Model {
    fn learn(&mut self, now: u64, before: u64, minimum: u64) {
        self.updated = utc_ms();
        let rate = minimum.min(before).saturating_mul(1000) / before.max(1);
        self.efficiency = if self.trials == 0 {
            rate
        } else {
            (self.efficiency + rate) / 2
        };
        self.trials = self.trials.saturating_add(1);
        self.weak = if rate < 250 {
            self.weak.saturating_add(1)
        } else {
            0
        };
        self.until = if self.weak >= 2 { now + COOLDOWN } else { now };
    }
    fn score(&self, now: u64, floor: u64) -> u64 {
        if now < self.until || floor < 2 * M {
            return 0;
        }
        let weight = if self.trials == 0 {
            500
        } else {
            self.efficiency.max(100)
        };
        floor.saturating_mul(weight) / 1000
    }
}
#[derive(Default, Copy, Clone)]
struct History {
    samples: [u64; 6],
    candidate: bool,
    group: usize,
    profile: usize,
    minimum: u64,
    early: bool,
}
impl History {
    fn observe(&mut self, ws: u64, gap: bool) {
        if gap {
            self.samples.fill(0);
        }
        self.samples.rotate_left(1);
        self.samples[5] = ws;
    }
    fn floor(&self) -> u64 {
        *self.samples.iter().min().unwrap()
    }
    fn start(&mut self, id: usize, out: &Outcome, model: &mut Model) {
        self.profile = id;
        self.minimum = out.drop;
        self.early = false;
        model.until = out.at + FIVE + 35001;
    }
    fn check(
        &mut self,
        now: u64,
        gap: bool,
        ws: u64,
        out: &mut Outcome,
        model: &mut Model,
        t: &mut Tot,
    ) {
        let elapsed = now.saturating_sub(out.at);
        if gap || elapsed > FIVE + 35000 || (!self.early && elapsed > 95000) {
            self.profile = 0;
            return;
        }
        if elapsed >= 60000 {
            self.early = true;
        }
        let left = out.before.saturating_sub(ws).min(out.drop);
        self.minimum = self.minimum.min(left);
        if self.minimum <= out.drop / 2 {
            out.rebound = true;
        }
        if elapsed >= FIVE {
            self.profile = 0;
            model.learn(now, out.before, self.minimum);
            t.long_checks += 1;
            t.minimum += self.minimum;
            t.at_five += left;
        }
    }
}
struct Learner {
    models: [Model; PROFILES],
    names: [[u8; 64]; 32],
}
impl Learner {
    fn profile(&mut self, group: usize, key: Option<[u8; 64]>) -> Option<usize> {
        match group {
            0 | 1 => Some(group + 1),
            3 => {
                let name = key?;
                let i = self.names.iter().position(|n| n[0] == 0 || *n == name)?;
                self.names[i] = name;
                Some(3 + i)
            }
            _ => None,
        }
    }
}
impl Watch {
    unsafe fn rank(&mut self, now: u64) -> Option<(Pick, usize)> {
        let mut pick = Pick::default();
        let mut selected = 0;
        for (index, s) in self.table.iter().enumerate() {
            if !s.history.candidate || s.last != now {
                continue;
            }
            let group = s.history.group;
            let name = if group == 3 {
                let nodes = &self.hosts.nodes[..self.hosts.len];
                nodes
                    .iter()
                    .find(|n| n.pid == s.pid && n.born == s.born)
                    .and_then(|n| launcher(nodes, *n))
                    .and_then(|(pid, born)| host_name(pid, born, self.session))
            } else {
                None
            };
            let t = &mut self.totals[group];
            let Some(id) = self.learner.profile(group, name) else {
                t.skipped += 1;
                continue;
            };
            let model = &self.learner.models[id];
            let score = model.score(now, s.history.floor());
            if score == 0 {
                t.skipped += 1;
                continue;
            }
            if score > pick.bytes {
                pick.consider(index, group, score);
                selected = id;
            }
        }
        (selected != 0).then_some((pick, selected))
    }

    unsafe fn select_helper(&mut self, now: u64) {
        let Some((pick, selected)) = self.rank(now) else {
            return;
        };
        let t = &mut self.totals[pick.group];
        let s = &mut self.table[pick.slot];
        let model = &mut self.learner.models[selected];
        t.profile = selected;
        t.trials = model.trials;
        t.score = pick.bytes;
        reclaim(s, now, t);
        if s.outcome.pending {
            s.history.start(selected, &s.outcome, model);
        }
    }
}
// Exercise the production ranker without opening process handles or trimming.
#[inline(never)]
unsafe fn ranking_tests(w: &mut Watch) -> bool {
    let now = COOLDOWN;
    let first = w.learner.profile(3, Some([1; 64]));
    let second = w.learner.profile(3, Some([2; 64]));
    if first != Some(3)
        || second != Some(4)
        || w.learner.profile(3, Some([1; 64])) != first
        || w.learner.profile(3, None).is_some()
        || w.learner.profile(4, None).is_some()
    {
        return false;
    }
    for i in 0..2 {
        let s = &mut w.table[i];
        s.last = now;
        s.history.candidate = true;
        s.history.group = i;
        s.history.samples.fill(if i == 0 { 16 * M } else { 4 * M });
    }
    if w.rank(now).map(|p| p.1) != Some(1) {
        return false;
    }
    w.learner.models[1].learn(now, 16 * M, 0);
    w.learner.models[2].learn(now, 4 * M, 3 * M);
    if w.rank(now).map(|p| p.1) != Some(2) {
        return false;
    }
    w.learner.models[1].learn(now, 16 * M, M);
    w.table[1].history.candidate = false;
    if w.rank(now).is_some() {
        return false;
    }
    w.table[..2].fill(Slot::default());
    w.learner.models.fill(Model::default());
    w.learner.names.fill([0; 64]);
    true
}
#[inline(never)]
fn learning_tests() -> bool {
    let mut h = History::default();
    let mut m = Model::default();
    let mut t = Tot::default();
    let mut out = Outcome {
        before: 16 * M,
        drop: 15 * M,
        ..Default::default()
    };
    for _ in 0..5 {
        h.observe(4 * M, false);
    }
    if h.floor() != 0 {
        return false;
    }
    h.observe(64 * M, false);
    if h.floor() != 4 * M || m.score(0, h.floor()) != 2 * M {
        return false;
    }
    h.observe(16 * M, true);
    if h.floor() != 0 {
        return false;
    }
    for run in 0..2 {
        out.at = run * COOLDOWN;
        h.start(1, &out, &mut m);
        if m.score(out.at + 90000, 16 * M) != 0 {
            return false;
        }
        for step in 1..=10 {
            let ws = if step == 4 { 16 * M } else { M };
            h.check(out.at + step * 30000, false, ws, &mut out, &mut m, &mut t);
        }
        if !out.rebound || t.minimum != 0 || h.profile != 0 {
            return false;
        }
    }
    let end = COOLDOWN + FIVE;
    if t.long_checks != 2 || m.score(end, 16 * M) != 0 || m.score(end + COOLDOWN, 16 * M) == 0 {
        return false;
    }
    let mut cold = Model::default();
    cold.learn(end, 4 * M, 3 * M);
    if cold.score(end + COOLDOWN, 4 * M) <= m.score(end + COOLDOWN, 16 * M) {
        return false;
    }
    h.start(1, &out, &mut m);
    h.check(out.at + 60000, true, M, &mut out, &mut m, &mut t);
    if h.profile != 0 || m.trials != 2 {
        return false;
    }
    h.start(1, &out, &mut m);
    h.check(out.at + 96000, false, M, &mut out, &mut m, &mut t);
    if h.profile != 0 || m.trials != 2 {
        return false;
    }
    out.rebound = false;
    h.start(1, &out, &mut m);
    for step in 1..=10 {
        h.check(
            out.at + step * 30000,
            false,
            if step == 3 { 4 * M } else { M },
            &mut out,
            &mut m,
            &mut t,
        );
    }
    !out.rebound
        && m.trials == 3
        && m.weak == 0
        && m.efficiency == 375
        && t.minimum == 12 * M
        && t.at_five == 45 * M
        && t.long_checks == 3
}
