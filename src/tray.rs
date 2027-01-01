// Live build. A single UI thread owns the window and monitor.
use super::*;
#[repr(C)]
struct IconData {
    size: u32,
    window: H,
    id: u32,
    flags: u32,
    callback: u32,
    icon: H,
    tip: [u16; 128],
    state: u32,
    mask: u32,
    info: [u16; 256],
    timeout: u32,
    title: [u16; 64],
    style: u32,
    guid: [u8; 16],
    balloon: H,
}
#[repr(C)]
pub struct Message {
    window: H,
    id: u32,
    w: usize,
    l: isize,
    time: u32,
    point: [i32; 2],
    private: u32,
}
#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn Shell_NotifyIconW(op: u32, data: *const IconData) -> i32;
}
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    pub fn CreateWindowExW(
        style: u32,
        class: *const u16,
        title: usize,
        bits: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        module: H,
        arg: usize,
    ) -> H;
    fn SetWindowLongPtrW(w: H, index: i32, value: isize) -> isize;
    fn DefWindowProcW(w: H, msg: u32, a: usize, b: isize) -> isize;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn DestroyWindow(w: H) -> i32;
    fn CreateIcon(
        module: H,
        w: i32,
        h: i32,
        planes: u8,
        bits: u8,
        and: *const u8,
        xor: *const u8,
    ) -> H;
    fn DestroyIcon(h: H) -> i32;
    fn MsgWaitForMultipleObjectsEx(
        n: u32,
        handles: *const H,
        ms: u32,
        mask: u32,
        flags: u32,
    ) -> u32;
    pub fn PeekMessageW(m: *mut Message, w: H, low: u32, high: u32, flags: u32) -> i32;
    fn DispatchMessageW(m: *const Message) -> isize;
    fn CreatePopupMenu() -> H;
    pub fn AppendMenuW(menu: H, flags: u32, id: usize, text: *const u16) -> i32;
    fn TrackPopupMenu(menu: H, flags: u32, x: i32, y: i32, reserved: i32, w: H, rect: usize)
        -> i32;
    fn DestroyMenu(menu: H) -> i32;
    fn GetCursorPos(point: *mut i32) -> i32;
    fn SetForegroundWindow(w: H) -> i32;
    fn PostMessageW(w: H, m: u32, a: usize, b: isize) -> i32;
}
static mut TASKBAR: u32 = 0;
unsafe extern "system" fn proc(w: H, msg: u32, a: usize, b: isize) -> isize {
    if msg == 0x8001 && b == 0x200 {
        PostMessageW(w, 0x8004, 0, 0);
        return 0;
    }
    if msg == 0x8001 && matches!(b, 0x202 | 0x205 | 0x7b | 0x400 | 0x401) {
        PostMessageW(w, 0x8002, 0, 0);
        return 0;
    }
    if msg != 0 && msg == TASKBAR {
        PostMessageW(w, 0x8003, 0, 0);
        return 0;
    }
    DefWindowProcW(w, msg, a, b)
}
pub fn wide<const N: usize>(s: &str) -> [u16; N] {
    let mut out = [0; N];
    for (p, c) in out[..N - 1].iter_mut().zip(s.encode_utf16()) {
        *p = c;
    }
    out
}
#[inline(never)]
unsafe fn icon(low: bool) -> H {
    let mut pixels = [0u32; 256];
    let mut mask = [255u8; 32];
    for y in 0..16usize {
        for x in 0..16usize {
            let d = x.min(15 - x);
            let e = y.min(15 - y);
            if d + e < 2 {
                continue;
            }
            let bars = matches!(x,3..=4|7..=8|11..=12) && y >= 8 - x / 4 * 2 && y <= 11;
            pixels[16 * y + x] = if !bars {
                0xff102335
            } else if low {
                0xffffb85a
            } else {
                0xff62e5c5
            };
            mask[2 * y + x / 8] &= !(128 >> (x % 8));
        }
    }
    CreateIcon(0, 16, 16, 1, 32, mask.as_ptr(), pixels.as_ptr().cast())
}
pub struct Tray {
    data: IconData,
    normal: H,
    amber: H,
    pub handoff: bool,
    mute_cpu: bool,
    ready: H,
    update_at: u64,
    prune_at: u64,
    added: bool,
}
impl Tray {
    pub unsafe fn open(&mut self) -> bool {
        if update::pruning() {
            self.prune_at = GetTickCount64() + 5000;
        }
        if setup::automatic(true) {
            self.update_at = GetTickCount64() + 90_000;
        }
        self.normal = icon(false);
        self.amber = icon(true);
        TASKBAR = RegisterWindowMessageW(wide::<32>("TaskbarCreated").as_ptr());
        let w = CreateWindowExW(
            0,
            wide::<8>("STATIC").as_ptr(),
            0,
            0x80000000,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        );
        self.data.window = w;
        self.data.size = size_of::<IconData>() as u32;
        self.data.id = 1;
        self.data.callback = 0x8001;
        w != 0
            && self.normal != 0
            && self.amber != 0
            && SetWindowLongPtrW(w, -4, proc as *const () as isize) != 0
    }
    unsafe fn send(&mut self) -> bool {
        // Test namespace still exercises the message window and waits, without adding tray icons.
        if cfg!(qa) {
            return true;
        }
        // NIF_MESSAGE | NIF_ICON | NIF_TIP only. Pressure never requests a balloon.
        self.data.flags = 7;
        self.added = Shell_NotifyIconW(self.added as u32, &self.data) != 0;
        self.added
    }
    pub unsafe fn update(&mut self, free: u64, pressure: bool) -> bool {
        let mut buf = [0; 96];
        let mut text = Text {
            buf: &mut buf,
            len: 0,
        };
        let _ = write!(
            text,
            "{} | {} MiB available | {}",
            env!("MWL_TITLE"),
            free,
            if pressure { "Pressure" } else { "Normal" }
        );
        self.data.tip =
            wide(core::str::from_utf8(&text.buf[..text.len]).unwrap_or("MemoryWatch Lite"));
        self.data.icon = if pressure { self.amber } else { self.normal };
        if !self.send() {
            return false;
        }
        if self.ready == 0 {
            self.ready = update::ready();
        }
        self.ready != 0
    }
    pub fn window(&self) -> H {
        self.data.window
    }
    #[inline(never)]
    unsafe fn build_menu(&self, observer: &focus::Observer) -> H {
        let root = CreatePopupMenu();
        let status = CreatePopupMenu();
        let settings = CreatePopupMenu();
        if root == 0 || status == 0 || settings == 0 {
            for h in [root, status, settings] {
                if h != 0 {
                    DestroyMenu(h);
                }
            }
            return 0;
        }
        let add = |m: H, flags: u32, id: usize, s: &str| {
            AppendMenuW(m, flags, id, wide::<160>(s).as_ptr());
        };
        let mut b = [0; 160];
        let mut t = Text {
            buf: &mut b,
            len: 0,
        };
        let _ = write!(t, "Status   {} MiB free", free());
        add(
            root,
            16,
            status as usize,
            core::str::from_utf8(&t.buf[..t.len]).unwrap_or("Status"),
        );
        add(root, 16, settings as usize, "Settings");
        add(root, 0, 9, "Check and update");
        add(root, 0, 4, "Buy me a coffee");
        add(root, 0x800, 0, "");
        add(root, 0, 1, "Exit");
        AppendMenuW(status, 1, 0, self.data.tip.as_ptr());
        let info = |line: &Text| {
            add(
                status,
                1,
                0,
                core::str::from_utf8(&line.buf[..line.len]).unwrap_or("Status"),
            )
        };
        if observer.active() {
            t.len = 0;
            observer.energy.describe(&mut t, GetTickCount64());
            info(&t);
            let a = &observer.model.engine.alerts;
            t.len = 0;
            if let Some(base) = a.baseline() {
                let _ = write!(t, "Usual CPU {}%  |  {} episodes", base, a.count);
            } else {
                let _ = write!(t, "Learning CPU load");
            }
            info(&t);
            t.len = 0;
            let now = GetTickCount64();
            observer.graph.describe(&mut t, now);
            info(&t);
            t.len = 0;
            let review = observer.history.status(&mut t);
            add(
                status,
                if review { 0 } else { 1 },
                16,
                core::str::from_utf8(&t.buf[..t.len]).unwrap_or("History"),
            );
            t.len = 0;
            add(status, 0, 18, "Service activity...");
            observer.stalls.describe(&mut t, now);
            info(&t);
            t.len = 0;
            observer.model.engine.describe(
                performance::read(),
                now,
                observer.model.expected(now),
                &mut t,
            );
            info(&t);
            t.len = 0;
            observer.model.summary(&mut t, now);
            info(&t);
            t.len = 0;
            observer.model.stats(&mut t);
            info(&t);
            t.len = 0;
            let _ = write!(
                t,
                "Memory hints  |  {} applied, {} restored",
                observer.hint.applied, observer.hint.restored
            );
            info(&t);
            t.len = 0;
            let [better, flat, worse, skip] = observer.target.results;
            let _ = write!(
                t,
                "Before / during  |  {} better, {} flat, {} worse, {} skipped",
                better, flat, worse, skip
            );
            info(&t);
            t.len = 0;
            observer.history.describe_returns(&mut t);
            info(&t);
            t.len = 0;
            let (_, checks, applied) = observer.target.counts();
            let (_, windows, matched, ready) = observer.target.discovery();
            let _ = write!(
                t,
                "{} | Minimized {} / supported {} / idle {} | Checks {} / hints {} (EcoQoS {}) / results {}",
                if observer.target.tempo() >= 16 {
                    "Rapid switching"
                } else {
                    "Adaptive"
                },
                windows,matched,ready,checks,
                applied,
                observer.target.eco_count(),
                observer.target.outcomes
            );
            info(&t);
        } else {
            add(status, 1, 0, "Learning paused");
        }
        add(status, 0x800, 0, "");
        if observer.active() && observer.services.measured < observer.services.hosts {
            add(status, 0, 19, "Analyze missing hosts (admin, 20s)...");
        }
        add(status, 0, 8, "About");
        add(status, 0, 15, "License");
        setup::options(settings);
        add(settings, 0x800, 0, "");
        add(
            settings,
            if observer.active() { 8 } else { 0 },
            2,
            "Learn app switches",
        );
        let flag = |on: bool| {
            if !observer.active() {
                1
            } else if on {
                8
            } else {
                0
            }
        };
        add(settings, flag(!self.mute_cpu), 10, "CPU alerts");
        add(
            settings,
            if observer.hint.fault {
                1
            } else {
                flag(!observer.hint.disabled)
            },
            3,
            "Monitor memory hints",
        );
        let sub = CreatePopupMenu();
        if sub != 0 {
            observer.target.menu(settings, sub, observer.active());
        }
        let trim = CreatePopupMenu();
        if trim != 0 {
            observer.history.trim_menu(settings, trim);
        }
        root
    }
    #[inline(never)]
    unsafe fn menu(&mut self, observer: &mut focus::Observer) -> bool {
        let w = self.data.window;
        let menu = self.build_menu(observer);
        if menu == 0 {
            return false;
        }
        let mut point = [0; 2];
        GetCursorPos(point.as_mut_ptr());
        SetForegroundWindow(w);
        let item = TrackPopupMenu(menu, 0x182, point[0], point[1], 0, w, 0);
        if item == 2 {
            if observer.active() {
                if setup::message(
                    w,
                    "Pause learning, clear local history and stop background optimization?",
                    true,
                ) {
                    if !observer.pause() {
                        setup::message(
                            w,
                            "Learning paused for now. Could not erase saved history or save pause.",
                            false,
                        );
                    }
                }
            } else {
                observer.resume(w);
            }
        }
        if item == 3 {
            observer.hint.disabled = !observer.hint.disabled;
            observer.hint.restore(GetTickCount64());
        }
        match item{
            9=>{self.update_at=0;if !update::launch(false){setup::message(w,"Native updater could not start. Download the EXE from the official release page.",false);}},
            4=>setup::support(w),
            5|6|13|14|17=>{if observer.target.restored(){self.handoff=setup::action(w,item);}},
            10=>self.mute_cpu=!self.mute_cpu,
            15=>setup::license(w),
            16=>history::review(w),
            18=>observer.services.show(w),
            19=>update::admin_report(w,observer.services.measured,observer.services.hosts),
            500..=505|510..=515=>observer.history.trim(w,item),
            7|400..=418|430..=437=>{observer.target.change(w,item);if !observer.target.enabled(){observer.energy.apply(false);}},
            8=>{if setup::message(w,"Adaptive Windows performance assistant. Checks local TCP and Windows service activity for indirect use and checks sustained resource costs before suggesting startup changes. Adapts CPU and memory priority under pressure. Adapts to battery and heat. Native Rust updates at sign-in. Optional sustained service load analysis. See Settings to opt out. Noncommercial use.\n\nSupport development at buymeacoffee.com/ezerche?",true){setup::support(w);}},
            _=>{}
        }
        let exit = item == 1 || self.handoff;
        PostMessageW(w, 0, 0, 0);
        DestroyMenu(menu);
        exit
    }

    pub unsafe fn listen(
        &mut self,
        quit: H,
        signal: H,
        due: Option<u64>,
        pressure: bool,
        observer: &mut focus::Observer,
    ) -> u32 {
        let handles = [quit, signal, self.ready];
        let mut hover = 0;
        loop {
            let now = GetTickCount64();
            if observer.hint.deadline().is_some_and(|d| now >= d) {
                observer.hint.restore(now);
            }
            if observer.target.deadline().is_some_and(|d| now >= d) {
                observer.target.tick(&observer.model);
            }
            if due.is_some_and(|d| now >= d) {
                return 2;
            }
            if self.prune_at != 0 && now >= self.prune_at {
                self.prune_at = 0;
                update::prune();
                continue;
            }
            if self.update_at != 0 && now >= self.update_at {
                self.update_at = 0;
                if setup::automatic(false) {
                    update::launch(true);
                }
                continue;
            }
            if observer.active() && now >= observer.services.due {
                observer.services.tick(now);
                // Only space out complete routine reports, never the paired measurement.
                if observer.services.due == now + 900_000 && observer.energy.saving() {
                    observer.services.due = now + 1800_000;
                }
                continue;
            }
            if observer.active() && now >= observer.stalls.deadline() {
                observer
                    .energy
                    .refresh(now, observer.stalls.idle, observer.target.enabled());
                observer
                    .stalls
                    .poll(now, observer.session, &observer.energy);
                let ctx = &mut observer.model.engine.context;
                if observer.stalls.idle {
                    ctx.inactive();
                    observer.graph.interrupt();
                } else if ctx.due(now) {
                    observer.signals.update(ctx, observer.session, now);
                    let s = performance::transition();
                    ctx.sample(s, now);
                    if ctx.protect(now) {
                        observer.target.restore();
                    }
                    let risk = ctx.imminent(s, now);
                    observer.dependencies(now, s.total);
                    observer
                        .target
                        .discover(&observer.model, observer.session, now);
                    observer
                        .hint
                        .update(now, risk || observer.model.should_yield(now, s));
                }
                if let Some((w, p, stall)) = observer.stalls.response.take() {
                    observer
                        .target
                        .pair()
                        .reply(w, observer.stalls.latency_ms, stall);
                    observer.history.dirty |= observer.target.feedback(
                        w,
                        p,
                        stall,
                        GetTickCount64(),
                        &mut observer.history,
                    );
                }
                observer.services.batch();
                continue;
            }
            let deadline = due
                .into_iter()
                .chain(observer.active().then_some(observer.stalls.deadline()))
                .chain(observer.active().then_some(observer.services.due))
                .chain((self.prune_at != 0).then_some(self.prune_at))
                .chain((self.update_at != 0).then_some(self.update_at))
                .chain(observer.hint.deadline())
                .chain(observer.target.deadline())
                .min();
            let ms = deadline.map_or(u32::MAX, |d| d.saturating_sub(now) as u32);
            match MsgWaitForMultipleObjectsEx(
                if self.ready == 0 { 2 } else { 3 },
                handles.as_ptr(),
                ms,
                0x4ff,
                4,
            ) {
                0 => return 0,
                1 => return 1,
                2 if self.ready != 0 => {
                    observer.target.restore();
                    observer.hint.restore(GetTickCount64());
                    if observer.target.restored() && observer.hint.deadline().is_none() {
                        return 0;
                    }
                    continue;
                }
                2 | 3 => {}
                258 => continue,
                _ => return 3,
            }
            let mut m: Message = zeroed();
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                match m.id {
                    0x12 => return 0,
                    0x8002 => {
                        observer.target.restore();
                        observer.hint.restore(GetTickCount64());
                        self.update(free(), pressure);
                        observer.stalls.interrupt();
                        if self.menu(observer) {
                            return 0;
                        }
                    }
                    0x8003 => {
                        self.added = false;
                        self.update(free(), pressure);
                    }
                    focus::CHANGED => {
                        observer.sample(m.l);
                        let a = &mut observer.model.engine.alerts;
                        if a.pending {
                            a.pending = false;
                            if !pressure
                                && !self.mute_cpu
                                && !cfg!(qa)
                                && !observer.model.engine.context.quiet(GetTickCount64())
                            {
                                self.data.flags = 0x10;
                                self.data.title = wide("Unusually high CPU load");
                                self.data.info=wide("CPU use stayed above your usual range across app switches. If work feels slow, check Task Manager before starting more tasks.");
                                self.data.style = 1;
                                Shell_NotifyIconW(1, &self.data);
                            }
                        }
                    }
                    0x8004 => {
                        let now = GetTickCount64();
                        if now >= hover {
                            hover = now + 1000;
                            self.update(free(), pressure);
                        }
                    }
                    _ => {
                        DispatchMessageW(&m);
                    }
                }
            }
        }
    }
    pub unsafe fn close(&mut self) {
        if self.added {
            Shell_NotifyIconW(2, &self.data);
        }
        if self.ready != 0 {
            CloseHandle(self.ready);
        }
        DestroyWindow(self.data.window);
        DestroyIcon(self.normal);
        DestroyIcon(self.amber);
    }
}

#[cfg(all(qa, setup_probe))]
#[inline(never)]
pub unsafe fn test_menu() -> bool {
    #[link(name = "user32", kind = "raw-dylib")]
    extern "system" {
        fn GetMenuItemCount(menu: H) -> i32;
        fn GetSubMenu(menu: H, pos: i32) -> H;
        fn GetMenuItemID(menu: H, pos: i32) -> u32;
    }
    let t: Tray = zeroed();
    let observer = &*core::ptr::addr_of!(DATA).cast::<Watch>();
    let root = t.build_menu(&observer.observer);
    let settings = GetSubMenu(root, 1);
    let ok = GetMenuItemCount(root) == 6
        && GetSubMenu(root, 0) != 0
        && settings != 0
        && GetMenuItemID(root, 2) == 9
        && GetMenuItemID(root, 5) == 1
        && GetMenuItemID(settings, 0) == 5
        && GetMenuItemID(settings, 1) == 14
        && GetMenuItemID(settings, 6) == 7
        && GetMenuItemCount(GetSubMenu(settings, 7)) == 19
        && GetMenuItemID(GetSubMenu(settings, 7), 18) == 418
        && GetSubMenu(settings, 8) != 0;
    DestroyMenu(root);
    ok
}
