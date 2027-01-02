//! A short EcoQoS hint with no priority-class or memory changes.
use super::*;
#[path = "thermal_feedback.rs"]
mod thermal_feedback;

#[derive(Default)]
pub(crate) struct Cooling {
    pub active: bool,
    pub feedback: thermal_feedback::Feedback,
    id: u32,
    control: bool,
    core: u32,
    pub applied: u32,
    retry: u64,
}

fn computing(old: [u64; 4], new: [u64; 4], ms: u64) -> bool {
    (2000..=3500).contains(&ms)
        && old[1..] == new[1..]
        && new[0].saturating_sub(old[0]) >= ms * 5000
}

impl CpuLease {
    unsafe fn eco_only(&mut self, h: H) -> bool {
        if self.held()
            || GetPriorityClass(h) != NORMAL
            || qos(h) != Some(AUTO)
            || SetProcessInformation(h, 4, ECO.as_ptr(), 12) == 0
        {
            return false;
        }
        self.eco = true;
        if qos(h) == Some(ECO) && GetPriorityClass(h) == NORMAL {
            return true;
        }
        self.undo(h);
        false
    }
}

impl Target {
    pub fn describe_cooling(&self, t: &mut Text) {
        self.cooling.feedback.summary(t);
        if self.cooling.active {
            let _ = writeln!(
                t,
                "{}",
                if self.lease.failed {
                    loc!(
                        "Retrying EcoQoS restore",
                        "EcoQoS geri alma yeniden deneniyor"
                    )
                } else if self.cooling.control {
                    loc!("Measuring without EcoQoS", "EcoQoS olmadan ölçülüyor")
                } else if self.lease.cpu.eco {
                    loc!("Temporary EcoQoS for heat", "Isı için geçici EcoQoS")
                } else {
                    loc!(
                        "Checking background activity",
                        "Arka plan etkinliği denetleniyor"
                    )
                }
            );
        } else if self.cooling.applied != 0 {
            let _ = local_write!(
                t,
                "Thermal hints ended: {}\n",
                "Biten ısı müdahalesi: {}\n",
                self.cooling.applied
            );
            self.cooling.feedback.describe(t);
        }
    }
    fn cool_allowed(&self, i: usize, now: u64, model: &habits::Model) -> bool {
        let a = self.seen[i];
        i < COUNT
            && self.enabled()
            && now >= self.network_until.max(self.workload_until)
            && !model.engine.context.protect(now)
            && now >= self.store_busy_until
            && self.eligible(i, now, model)
            && self.cpu_allowed(i, now, true)
            && now >= self.ready_at(i, true, now)
            && self.opening.allows(a, true, now)
            && self.coach.rank(a, true, now).is_some()
            && self
                .profiles
                .permit(i, [0; 16], true, self.safe_power, false)
                .is_some()
    }
    pub unsafe fn cool(
        &mut self,
        ev: &evidence::Monitor,
        e: &energy::Energy,
        now: u64,
        model: &habits::Model,
    ) {
        self.cooling.feedback.sample(e, now);
        if self.cooling.active {
            self.restore();
            return;
        }
        if self.balance.protect(now) || self.lease.handle != 0 || e.startup.observing() || e.mode == 2 || !self.enabled() {
            return;
        }
        let Some((id, born)) = ev.hot_candidate(now) else {
            return;
        };
        let Some(i) = self.seen[..COUNT]
            .iter()
            .position(|a| (a.id, a.born) == (id, born))
        else {
            return;
        };
        let prior = self.policy.apps[i].trial.start;
        let core = ev.hot_core();
        let control = now < self.cooling.retry && self.cooling.feedback.control(i, born, core);
        if (!control
            && (now < self.cooling.retry.max(self.lease.cooldown)
                || !self.cooling.feedback.allowed(i, self.safe_power)))
            || (prior != 0 && now.saturating_sub(prior) <= 1800000)
            || !self.cool_allowed(i, now, model)
            || !self.seen[i].minimized()
        {
            return;
        }
        let h = OpenProcess(
            if control || cfg!(qa) {
                0x101400
            } else {
                0x101600
            },
            0,
            id,
        );
        if h == 0 {
            return;
        }
        let baseline = activity(h);
        if baseline.is_none()
            || self.check_id(h, i, id) != Some(born)
            || !discovery::ordinary(h)
            || priority(h) != Some(5)
            || GetPriorityClass(h) != NORMAL
            || qos(h) != Some(AUTO)
        {
            CloseHandle(h);
            return;
        }
        self.slot = i;
        self.cooling.active = true;
        self.cooling.id = id;
        self.cooling.control = control;
        self.cooling.core = core;
        if !control {
            self.cooling.retry = now + 300000;
        } else {
            self.cooling.feedback.consume();
        }
        let l = &mut self.lease;
        l.handle = h;
        l.keep = false;
        l.calibrating = false;
        l.cpu_mode = true;
        l.failed = false;
        l.baseline = baseline.unwrap_or_default();
        l.checked = now;
        l.power = self.safe_power;
        l.next = now + 2000;
    }
    pub(super) unsafe fn cool_tick(&mut self, now: u64, model: &habits::Model) {
        let i = self.slot;
        let a = self.seen[i];
        let h = self.lease.handle;
        if self.lease.failed
            || a.id != self.cooling.id
            || !self.cool_allowed(i, now, model)
            || !a.minimized()
            || WaitForSingleObject(h, 0) != 258
            || times(h).map(|x| x.0) != Some(a.born)
        {
            self.restore();
            return;
        }
        if now < self.lease.next {
            return;
        }
        if self.lease.until != 0 && now >= self.lease.until {
            // Restore before further checks. A short final slice is normal when
            // earlier timer dispatches ran slightly late.
            let l = &mut self.lease;
            let intact = qos(h) == Some(if self.cooling.control { AUTO } else { ECO });
            l.restore();
            let ok = intact
                && !l.failed
                && !l.cpu.held()
                && qos(h) == Some(AUTO)
                && now <= l.checked + 3500
                && GetPriorityClass(h) == NORMAL
                && performance::read().power == l.power
                && activity(h).is_some_and(|x| x[1..] == l.baseline[1..]);
            self.cooling.feedback.restored(ok);
            self.restore();
            return;
        }
        if performance::read().power != self.lease.power
            || !services::non_service(a.id)
            || !discovery::family_ok(a.id, false)
            || !endpoints::offline(a.id)
            || !discovery::ordinary(h)
            || self.check_id(h, i, a.id) != Some(a.born)
            || priority(h) != Some(5)
            || GetPriorityClass(h) != NORMAL
            || !a.minimized()
        {
            self.restore();
            return;
        }
        let Some(current) = activity(h) else {
            self.restore();
            return;
        };
        let l = &mut self.lease;
        if !computing(l.baseline, current, now.saturating_sub(l.checked)) {
            self.restore();
            return;
        }
        if l.until == 0 {
            let rejected = if self.cooling.control {
                qos(h) != Some(AUTO)
            } else {
                cfg!(qa) || !l.cpu.eco_only(h)
            };
            if rejected {
                self.restore();
                return;
            }
            if !self.cooling.control {
                self.cooling.applied = self.cooling.applied.saturating_add(1);
                l.cooldown = now + 300000;
            }
            self.cooling
                .feedback
                .start(i, now, a.born, self.cooling.core, self.cooling.control);
            l.until = now + 8000;
        } else if qos(h) != Some(if self.cooling.control { AUTO } else { ECO }) {
            self.restore();
            return;
        }
        l.checked = now;
        l.baseline = current;
        l.next = (now + 2000).min(l.until);
    }
}

#[cfg(bg_probe)]
pub(super) unsafe fn tests(lease: &mut Lease) -> bool {
    if !thermal_feedback::tests() {
        return false;
    }
    let x = [0; 4];
    let y = [10000000, 0, 0, 0];
    if !computing(x, y, 2000)
        || computing(x, y, 3501)
        || computing(x, [9999999, 0, 0, 0], 2000)
        || computing(x, [10000000, 0, 1, 0], 2000)
    {
        return false;
    }
    if qos(-1) == Some(AUTO) && GetPriorityClass(-1) == NORMAL {
        lease.handle = -1;
        lease.cpu_mode = true;
        lease.until = 8000;
        let c = &mut lease.cpu;
        if !c.eco_only(-1) || c.eco_only(-1) || c.class {
            return false;
        }
        lease.restore();
        lease.handle = 0;
        lease.cpu_mode = false;
        return lease.until == 0
            && !lease.cpu.held()
            && qos(-1) == Some(AUTO)
            && GetPriorityClass(-1) == NORMAL;
    }
    false
}
