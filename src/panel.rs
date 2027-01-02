//! One modeless, on-demand Win32 window, painted on the tray thread.
use super::*;
type Rect = [i32; 4];
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn BeginPaint(w: H, p: *mut usize) -> H;
    fn EndPaint(w: H, p: *const usize) -> i32;
    fn FillRect(dc: H, r: *const Rect, b: H) -> i32;
    fn DrawTextW(dc: H, s: *const u16, n: i32, r: *mut Rect, flags: u32) -> i32;
    fn InvalidateRect(w: H, r: usize, erase: i32) -> i32;
    fn ShowWindow(w: H, n: i32) -> i32;
    fn AdjustWindowRect(r: *mut Rect, bits: u32, menu: i32) -> i32;
    fn SystemParametersInfoW(code: u32, n: u32, r: *mut Rect, flags: u32) -> i32;
    fn GetWindow(w: H, cmd: u32) -> H;
    fn IsIconic(w: H) -> i32;
}
#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn CreateFontW(
        h: i32,
        w: i32,
        e: i32,
        o: i32,
        weight: i32,
        i: u32,
        u: u32,
        s: u32,
        c: u32,
        out: u32,
        clip: u32,
        q: u32,
        f: u32,
        name: *const u16,
    ) -> H;
    fn SelectObject(dc: H, obj: H) -> H;
    fn DeleteObject(obj: H) -> i32;
    fn GetStockObject(n: i32) -> H;
    fn SetDCBrushColor(dc: H, rgb: u32) -> u32;
    fn SetTextColor(dc: H, rgb: u32) -> u32;
    fn SetBkMode(dc: H, mode: i32) -> i32;
}
const W: i32 = 610;
const HEIGHT: i32 = 524;
static mut WINDOW: H = 0;

static mut VIEW: Option<View> = None;
#[derive(Clone, Copy, PartialEq, Eq)]
struct Row {
    level: usize,
    label: &'static str,
    note: &'static str,
    value: [u8; 56],
    len: usize,
}
impl Row {
    fn new(level: usize, label: &'static str, note: &'static str, value: fmt::Arguments) -> Self {
        let mut b = [0; 56];
        let mut t = Text {
            buf: &mut b,
            len: 0,
        };
        let _ = t.write_fmt(value);
        let len = t.len;
        Self {
            level,
            label,
            note,
            value: b,
            len,
        }
    }
}
#[derive(PartialEq, Eq)]
struct View {
    latest: background::Latest,
    slots: (usize, usize),
    trials: u8,
    auto_enabled: bool,
    restored: bool,
    failed: bool,
    tr: bool,
    active: bool,
    learned: u8,
    dc: bool,
    rows: [Row; 6],
    summary: &'static str,
}
fn pick(tr: bool, en: &'static str, local: &'static str) -> &'static str {
    if tr {
        local
    } else {
        en
    }
}
#[inline(never)]
unsafe fn snapshot(o: &focus::Observer, pressure: bool) -> View {
    let now = GetTickCount64();
    let tr = ui::tr();
    let l = |a, b| pick(tr, a, b);
    #[cfg(not(all(qa, setup_probe)))]
    let active = o.active();
    let e = &o.energy;
    #[cfg(not(all(qa, setup_probe)))]
    let (ac, dc, temp, mw, cause, eco, ac_n, dc_n) = e.status(now);
    #[cfg(all(qa, setup_probe))]
    let (active, ac, dc, temp, mw, cause, eco, ac_n, dc_n) =
        (true, true, false, 865u32, 0u32, 3, true, 6, 0);
    let known = ac || dc;
    let ram = if cfg!(all(qa, setup_probe)) {
        801
    } else {
        free()
    };
    let cpu = e.load.unwrap_or(0);
    let busy = cpu >= 85;
    let guarded = o.target.network_until > now || cfg!(all(qa, setup_probe));
    let hot = cause == 3;
    let recent = o.stalls.recent(now);
    let mut rows = [
        Row::new(
            if o.hint.fault || pressure && ram <= 256 {
                3
            } else if pressure {
                2
            } else {
                0
            },
            l("Memory", "Bellek"),
            if o.hint.fault {
                l(
                    "Priority check failed. New memory hints are paused.",
                    "Öncelik doğrulanamadı. Yeni bellek ayarları duraklatıldı.",
                )
            } else if o.hint.deadline().is_some() {
                l(
                    "Temporarily lowered my own memory priority.",
                    "Kendi bellek önceliğimi geçici olarak düşürdüm.",
                )
            } else if pressure && e.health.memory.sustained() {
                l("Sustained pressure. Watching recovery without closing apps.",
                  "Bellek baskısı sürüyor. Uygulama kapatmadan toparlanmayı izliyorum.")
            } else if pressure && o.hint.disabled {
                l(
                    "Low memory. Monitor memory hints are disabled.",
                    "Bellek azaldı. İzleyicinin bellek ayarı kapalı.",
                )
            } else if pressure {
                l(
                    "Low memory. Monitoring recovery without closing apps.",
                    "Bellek azaldı. Uygulama kapatmadan durumu izliyorum.",
                )
            } else {
                l(
                    "Windows reports no memory pressure.",
                    "Windows bellek baskısı bildirmiyor.",
                )
            },
            format_args!("{} MiB {}", ram, l("available", "kullanılabilir")),
        ),
        Row::new(
            if !known || e.load.is_none() {
                1
            } else if busy {
                2
            } else {
                0
            },
            l("Processor", "İşlemci"),
            if !known || e.load.is_none() {
                l("Measuring processor load.", "İşlemci yükünü ölçüyorum.")
            } else if o.target.workload_until > now {
                l(
                    "Heavy activity. Background priority changes deferred.",
                    "Yoğun kullanım algılandı. Öncelik değişiklikleri ertelendi.",
                )
            } else if !o.target.restored() {
                l(
                    "A temporary background priority change is active.",
                    "Geçici arka plan önceliği ayarı etkin.",
                )
            } else if busy && e.health.cpu.sustained() {
                l("Sustained CPU load. Monitoring recovery.",
                  "İşlemci yükü uzun süredir yüksek. Toparlanmayı izliyorum.")
            } else if busy {
                l(
                    "Watching high load. No priority change is active.",
                    "Yüksek yük izleniyor. Öncelik değişikliği yok.",
                )
            } else {
                l(
                    "No background priority change is active.",
                    "Arka plan önceliklerinde değişiklik yok.",
                )
            },
            format_args!("{}%", cpu),
        ),
        Row::new(
            if temp == 0 {
                1
            } else if temp >= 850 || e.heat.throttled() {
                3
            } else if hot {
                2
            } else {
                0
            },
            l("Thermal zone", "Isı bölgesi"),
            if temp == 0 {
                l(
                    "Windows zone unavailable. Retrying automatically.",
                    "Windows ısı bölgesi yok. Yeniden deneyeceğim.",
                )
            } else if e.heat.throttled() {
                l("Windows thermal limit. App discovery paused.",
                  "Windows ısı kısıtlaması. Uygulama taraması durdu.")
            } else if e.heat.risk {
                l("Heat risk within 1 min. Checks reduced.",
                  "1 dk içinde ısınma riski. Kontroller azaldı.")
            } else if hot {
                l(
                    "Checks reduced. App discovery paused while cooling.",
                    "Kontroller azaldı. Uygulama taramasına ara verildi.",
                )
            } else {
                l(
                    "No heat protection needed. This is a Windows zone.",
                    "Isı önlemi gerekmiyor. Ölçüm Windows ısı bölgesine ait.",
                )
            },
            format_args!("{}.{}{}", temp / 10, temp % 10, " °C"),
        ),
        Row::new(
            if !known {
                1
            } else if cause != 0 {
                2
            } else {
                0
            },
            l("Power", "Enerji"),
            if !known {
                l(
                    "Waiting for a reliable power reading.",
                    "Güç kaynağı bilgisi bekleniyor.",
                )
            } else if e.mode == 1 && !e.saving() && eco {
                l(
                    "Quiet period. Efficiency mode and fewer checks.",
                    "Sakin kullanımda verimlilik moduna geçip kontrolleri azalttım.",
                )
            } else if eco {
                l(
                    "I am using Windows efficiency mode to save energy.",
                    "Enerji tasarrufu için Windows verimlilik modunda çalışıyorum.",
                )
            } else if e.saving() {
                l(
                    "Reduced the frequency of routine checks.",
                    "Rutin kontrolleri seyrekleştirdim.",
                )
            } else if e.mode == 1 {
                l(
                    "Quiet period. I am checking less frequently.",
                    "Sakin kullanım nedeniyle kontrolleri seyrekleştirdim.",
                )
            } else {
                l(
                    "Monitoring usage without changing the power plan.",
                    "Güç planını değiştirmeden kullanımı izliyorum.",
                )
            },
            format_args!(
                "{}",
                if cause == 3 {
                    l("Heat guard", "Isı koruması")
                } else if cause == 2 {
                    l("Low battery", "Düşük pil")
                } else if cause == 1 {
                    l("High draw", "Yüksek tüketim")
                } else if known && e.mode == 2 && !e.saving() {
                    if dc {
                        l("Battery · Responsive", "Pilde · Hızlı yanıt")
                    } else {
                        l("AC · Responsive", "Prizde · Hızlı yanıt")
                    }
                } else if known && e.mode == 1 && !e.saving() {
                    if dc {
                        l("Battery · Quiet", "Pilde · Sakin")
                    } else {
                        l("AC · Quiet", "Prizde · Sakin")
                    }
                } else if dc {
                    l("Battery · Balanced", "Pilde · Dengeli")
                } else if ac {
                    l("AC · Balanced", "Prizde · Dengeli")
                } else {
                    "—"
                }
            ),
        ),
        Row::new(
            if recent || e.startup.slow {
                2
            } else if o.stalls.checks == 0 {
                1
            } else {
                0
            },
            l("Responsiveness", "Takılmalar"),
            if recent {
                l(
                    "Recent delay recorded. No apps were closed.",
                    "Yakın zamanda takılma kaydettim. Uygulama kapatmadım.",
                )
             } else if e.startup.slow {
                l("Sign-in load lasted longer than usual. See Details.",
                  "Açılış yükü olağandan uzun sürdü. Ayrıntılara bakın.")
            } else if o.stalls.checks == 0 {
                l("Waiting for an active window.", "Etkin pencere bekleniyor.")
            } else {
                l(
                    "No confirmed freezes in the past minute.",
                    "Son bir dakikada doğrulanmış takılma yok.",
                )
            },
            format_args!(
                "{} {} {}",
                l("Session", "Bu oturumda"),
                o.stalls.episodes,
                l("freezes", "takılma")
            ),
        ),
        Row::new(
            if !guarded && o.graph.scans == 0 { 1 } else { 0 },
            l("VPN & remote access", "VPN ve uzak erişim"),
            if guarded {
                l(
                    "Deferring priority changes to protect network activity.",
                    "Ağ trafiğini korumak için öncelik değişikliklerini erteledim.",
                )
            } else {
                l(
                    "Monitoring network activity without changing connections.",
                    "Bağlantıları değiştirmeden ağ etkinliğini izliyorum.",
                )
            },
            format_args!(
                "{}",
                if guarded {
                    l("Protected", "Korumada")
                } else if o.graph.scans == 0 {
                    "—"
                } else {
                    l("Monitoring", "İzleniyor")
                }
            ),
        ),
    ];
    if !known || e.load.is_none() {
        rows[1].len = 0
    }
    if o.stalls.checks == 0 {
        rows[4].len = 0
    }
    if temp == 0 {
        if let Some((i,value))=e.devices.fallback(now){
            let title=[l("CPU temperature","CPU sıcaklığı"),l("GPU temperature","GPU sıcaklığı"),
                l("SSD temperature","SSD sıcaklığı"),l("Board I/O","Anakart G/Ç")][i];
            rows[2]=Row::new(1,title,l("Component only. No Windows zone for prediction.",
                "Bileşen ölçümü. Tahmin için Windows bölgesi yok."),
                format_args!("{}.{} °C",value/10,value%10));
        }else{
            rows[2]=Row::new(1,l("Temperature","Sıcaklık"),l("No readings. Check sensor sources in Details.",
              "Veri yok. Ayrıntılar bölümünde kaynakları kontrol edin."),format_args!("—"));
        }
    }
    if mw > 0 && cause == 0 {
        let r = &mut rows[3];
        let mut t = Text {
            buf: &mut r.value,
            len: r.len,
        };
        let _ = write!(t, "   {}.{} W", mw / 1000, mw / 100 % 10);
        r.len = t.len
    }
    if !active {
        for r in &mut rows[1..] {
            r.level = 1;
            r.len = 0;
            r.note = l(
                "Learning is paused. No new observations.",
                "Öğrenme duraklatıldı. Yeni ölçüm alınmıyor.",
            )
        }
    }
    order(&mut rows);
    let summary = if !active {
        l("Learning paused", "Öğrenme duraklatıldı")
    } else if rows[0].level == 3 {
        l("Critical condition", "Kritik durum")
    } else if rows[0].level == 2 {
        l("Needs attention", "Dikkat gerekiyor")
    } else if rows[0].level == 1 {
        l("Collecting data", "Veri toplanıyor")
    } else {
        l("All checks normal", "Her şey normal")
    };
    View {
        latest: o.target.latest,
        slots: o.target.profiles.occupancy(),
        trials: o.target.trials(),
        auto_enabled: o.target.enabled(),
        tr,
        active,
        rows,
        summary,
        restored: known && e.loaded[dc as usize],
        failed: o.history.failed,
        learned: if dc { dc_n } else { ac_n },
        dc,
    }
}
fn order(rows: &mut [Row]) {
    for i in 1..rows.len() {
        let mut j = i;
        while j > 0 && rows[j].level > rows[j - 1].level {
            rows.swap(j, j - 1);
            j -= 1
        }
    }
}

unsafe fn block(dc: H, x: i32, y: i32, w: i32, h: i32, c: u32) {
    SetDCBrushColor(dc, c);
    FillRect(dc, &[x, y, x + w, y + h], GetStockObject(18));
}
#[inline(never)]
unsafe fn label(dc: H, font: H, x: i32, y: i32, right: i32, c: u32, s: &str, align: u32) {
    let old = SelectObject(dc, font);
    SetTextColor(dc, c);
    DrawTextW(
        dc,
        wide::<140>(s).as_ptr(),
        -1,
        &mut [x, y, right, y + 24],
        0x8024 | align,
    );
    SelectObject(dc, old);
}
#[inline(never)]
unsafe fn paint(dc: H, v: &View) {
    let font = |height, weight| {
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide::<12>("Segoe UI").as_ptr(),
        )
    };
    let (body, bold, title) = (font(-14, 400), font(-15, 600), font(-22, 600));
    let l = |a, b| pick(v.tr, a, b);
    let prev = SetBkMode(dc, 1);
    block(dc, 0, 0, W, HEIGHT, 0xffffff);
    block(dc, 0, 0, W, 72, 0x352310);
    for i in 0..3 {
        block(dc, 21 + i * 7, 37 - i * 5, 4, 10 + i * 5, 0xc5e562)
    }
    label(dc, title, 56, 10, 485, 0xffffff, v.summary, 0);
    label(
        dc,
        body,
        57,
        36,
        483,
        0xe6d9bf,
        if !v.active {
            l(
                "Resume learning in Settings",
                "Öğrenmeyi Ayarlar'dan başlatabilirsiniz",
            )
        } else if v.failed {
            l(
                "History unavailable · learning for this session",
                "Geçmiş kullanılamıyor · yalnızca bu oturumda öğreniyorum",
            )
        } else if v.restored && v.learned >= 4 {
            if v.dc {
                l("Battery profile restored", "Pil profili geri yüklendi")
            } else {
                l("Plugged-in profile restored", "Priz profili geri yüklendi")
            }
        } else if v.learned < 4 {
            if v.dc {
                l("Learning your battery usage", "Pil kullanımını öğreniyorum")
            } else {
                l(
                    "Learning your usage pattern",
                    "Kullanım düzenini öğreniyorum",
                )
            }
        } else if v.dc {
            l("Battery profile active", "Pil profili etkin")
        } else {
            l("Plugged-in profile active", "Priz profili etkin")
        },
        0,
    );
    label(
        dc,
        bold,
        494,
        23,
        592,
        0xc5e562,
        if v.tr {
            "English  [L]"
        } else {
            "Türkçe  [L]"
        },
        2,
    );
    let tags = [
        l("Normal", "Normal"),
        l("Pending", "Bekliyor"),
        l("Watch", "Dikkat"),
        l("Critical", "Kritik"),
    ];
    for (i, r) in v.rows.iter().enumerate() {
        let y = 72 + i as i32 * 55;
        let (c, bg) = [
            (0x496900, 0xf1f9e6),
            (0x705846, 0xf7f3ef),
            (0x004492, 0xdaf3ff),
            (0x2b23b1, 0xe9e8ff),
        ][r.level];
        block(dc, 18, y + 17, 84, 27, bg);
        block(dc, 18, y + 17, 3, 27, c);
        label(dc, bold, 21, y + 18, 102, c, tags[r.level], 1);
        label(dc, bold, 118, y + 6, 376, 0x392719, r.label, 0);
        label(
            dc,
            bold,
            378,
            y + 6,
            590,
            c,
            core::str::from_utf8(&r.value[..r.len]).unwrap_or(""),
            2,
        );
        label(dc, body, 118, y + 27, 598, 0x665345, r.note, 0);
        block(dc, 18, y + 54, W - 36, 1, 0xf5eee7);
    }
    block(dc, 0, 488, W, 36, 0xffffff);
    trial_band(dc, v, body, bold);
    label(
        dc,
        bold,
        414,
        494,
        590,
        0x635800,
        l("Details   [D]", "Ayrıntılar   [D]"),
        2,
    );
    SetBkMode(dc, prev);
    for h in [body, bold, title] {
        DeleteObject(h);
    }
}
#[inline(never)]
unsafe fn trial_band(dc: H, v: &View, body: H, bold: H) {
    use benefit::ResultKind::*;
    let l = |en, tr| pick(v.tr, en, tr);
    let a = v.latest;
    let x = 30;
    let y = 402;
    block(dc, 0, y, W, 86, 0xfaf7f1);
    let (result, color) = if !v.active {
        (l("Paused", "Duraklatıldı"), 0x705846)
    } else if a.started == 0 {
        (l("Monitoring", "İzleniyor"), 0x705846)
    } else if a.running {
        (l("Measuring", "Ölçülüyor"), 0x935808)
    } else {
        match a.result {
            Better => (l("Improved", "İyileşti"), 0x496900),
            Flat => (l("No clear change", "Belirgin fark yok"), 0x705846),
            Worse => (l("Worsened", "Kötüleşti"), 0x2b23b1),
            Unknown => (l("Inconclusive", "Veri yetersiz"), 0x705846),
        }
    };
    block(dc, 18, y+11, 3, 64, color);
    label(dc, bold, x, y+7, 212, 0x392719, l("Last intervention", "Son müdahale"), 0);
    if v.active {
        if let Some(effect) = a.follow {
            let (msg, ink) = match effect {
                Better if a.cpu => (l("Return responsive", "Dönüş sorunsuz"), 0x496900),
                Better => (l("RAM gain held", "RAM kazancı korundu"), 0x496900),
                Flat if a.result == Better => (l("RAM rebounded", "RAM tekrar arttı"), 0x935808),
                Flat => (l("Return unchanged", "Dönüşte fark yok"), 0x705846),
                Worse => (l("Adverse trial", "Olumsuz deneme"), 0x2b23b1),
                Unknown => (l("Return unclear", "Dönüş belirsiz"), 0x705846),
            };
            label(dc, body, 180, y+7, 389, ink, msg, 1);
        }
    }
    label(dc, bold, 390, y+7, 590, color, result, 2);
    let mut buf = [0; 160];
    let mut t = Text {buf: &mut buf, len: 0};
    let text = |t: &Text| {
        label(dc, body, x, y+30, 596, 0x392719,
            core::str::from_utf8(&t.buf[..t.len]).unwrap_or(""), 0);
    };
    if a.started == 0 || !v.active {
        let _ = write!(t, "{}", if v.active {
            l("No background app settings changed this session.",
              "Bu oturumda arka plan uygulamalarının ayarları değiştirilmedi.")
        } else {l("Learning is off.", "Öğrenme kapalı.")});
    } else {
        let n = a.name.iter().position(|&b| b==0).unwrap_or(a.name.len());
        let name = core::str::from_utf8(&a.name[..n]).unwrap_or("");
        let _ = write!(t, "{}  ·  {}", name, if a.cpu {
            l("High CPU load → EcoQoS and lower CPU priority",
              "Yüksek işlemci yükü → EcoQoS ve düşük işlemci önceliği")
        } else {
            l("Low available RAM → lower memory priority",
              "Düşük boş RAM → bellek önceliği düşürüldü")
        });
    }
    text(&t);
    t.len = 0;
    let [before, during] = a.readings;
    if v.active && a.started != 0 && !a.running && (before != 0 || during != 0) {
        if let Some(net) = a.delta {
            if a.cpu {
                let _ = write!(t, "{}  {} → {} ms   ·   {} {:+} ms",
                    l("Control → trial", "Kontrol → deneme"), before, during,
                    l("Time saved", "Kazanılan süre"), net);
            } else {
                let _ = write!(t, "{} {:+} KiB   ·   {} {:+} KiB",
                    l("RAM drop", "RAM düşüşü"), before as i64 - during as i64,
                    l("Above trend", "Eğilime göre fark"), net);
            }
        } else if a.cpu {
            let _ = write!(t, "{}  {} → {} ms", l("Foreground response", "Ön planda yanıt süresi"), before, during);
        } else {
            let _ = write!(t, "{}  {}.{} → {}.{} MiB", l("Private RAM", "Özel RAM"),
                before/1024, (before%1024)*10/1024, during/1024, (during%1024)*10/1024);
        }
    } else {
        let note = if !v.active || a.started == 0 {
            l("Only eligible minimized apps are considered.", "Yalnızca uygun, küçültülmüş uygulamalar değerlendirilir.")
        } else if a.running {
            l("Comparing before and during the trial.", "Önceki ve şimdiki ölçümler karşılaştırılıyor.")
        } else if a.result == Worse {
            l("Adverse signal detected. Retry delayed.", "Olumsuz sinyal algılandı. Yeni deneme ertelendi.")
        } else if a.result == Flat {
            l("No measurable benefit.", "Ölçülebilir fayda görülmedi.")
        } else {
            l("No comparable readings. No benefit claimed.", "Karşılaştırma için yeterli ölçüm yok.")
        };
        let _ = write!(t, "{}", note);
    }
    label(dc, body, x, y+53, 598, 0x665345, core::str::from_utf8(&t.buf[..t.len]).unwrap_or(""), 0);
    t.len = 0;
    let _ = write!(t, "{}  {}/{}", l("Dynamic profiles", "Dinamik profiller"), v.slots.0, v.slots.1);
    if v.active && v.auto_enabled {
        if v.trials > 0 {
            let _ = write!(t,"   ·   {} {}",l("Trials left", "Kalan deneme"),v.trials);
        } else {
            let _ = write!(t,"   ·   {}",l("Verified only", "Yalnız doğrulanmış"));
        }
    }
    label(dc, body, 18, 494, 408, 0x68594c, core::str::from_utf8(&t.buf[..t.len]).unwrap_or(""), 0);
}
unsafe extern "system" fn proc(w: H, m: u32, a: usize, b: isize) -> isize {
    match m {
        15 | 0x318 => {
            let mut ps = [0usize; 12];
            let dc = if m == 15 {
                BeginPaint(w, ps.as_mut_ptr())
            } else {
                a as H
            };
            if dc != 0 {
                if let Some(v) = (*core::ptr::addr_of!(VIEW)).as_ref() {
                    #[cfg(qa)]
                    {
                        PAINTS += 1;
                    }
                    paint(dc, v)
                }
            }
            if m == 15 {
                EndPaint(w, ps.as_ptr());
            }
            0
        }
        20 => 1,
        0x202 | 0x100 => {
            let (x, y) = (b as u16, (b >> 16) as u16);
            if m == 0x100 && a == 27 {
                DestroyWindow(w);
            } else if (m == 0x100 && a == 76) || (m == 0x202 && x >= 490 && y < 72) {
                ui::toggle();
                PostMessageW(GetWindow(w, 4), 0x8006, 0, 0);
            } else if (m == 0x100 && a == 68) || (m == 0x202 && x >= 410 && y >= 488) {
                PostMessageW(GetWindow(w, 4), 0x8007, 0, 0);
            }
            0
        }
        0x82 => {
            WINDOW = 0;
            VIEW = None;
            DefWindowProcW(w, m, a, b)
        }
        _ => DefWindowProcW(w, m, a, b),
    }
}
pub unsafe fn close() {
    if WINDOW != 0 {
        DestroyWindow(WINDOW);
    }
}
pub unsafe fn refresh(o: &focus::Observer, pressure: bool) {
    if WINDOW != 0 && IsIconic(WINDOW) == 0 {
        let next = snapshot(o, pressure);
        if (*core::ptr::addr_of!(VIEW)).as_ref() != Some(&next) {
            VIEW = Some(next);
            InvalidateRect(WINDOW, 0, 0);
        }
    }
}
unsafe fn create(owner: H) -> H {
    let mut r = [0, 0, W, HEIGHT];
    let bits = 0x00ca0000;
    AdjustWindowRect(&mut r, bits, 0);
    let mut work = [0, 0, 1024, 768];
    SystemParametersInfoW(48, 0, &mut work, 0);
    let (width, height) = (r[2] - r[0], r[3] - r[1]);
    let w = CreateWindowExW(
        0,
        wide::<8>("STATIC").as_ptr(),
        wide::<64>(env!("MWL_TITLE")).as_ptr() as usize,
        bits,
        ((work[0] + work[2] - width) / 2).max(work[0]),
        ((work[1] + work[3] - height) / 2).max(work[1]),
        width,
        height,
        owner,
        0,
        0,
        0,
    );
    if w != 0 && SetWindowLongPtrW(w, -4, proc as *const () as isize) == 0 {
        DestroyWindow(w);
        return 0;
    }
    w
}
pub unsafe fn show(owner: H, o: &focus::Observer, pressure: bool) {
    if WINDOW == 0 {
        WINDOW = create(owner);
    }
    if WINDOW == 0 {
        return;
    }
    VIEW = Some(snapshot(o, pressure));
    ShowWindow(WINDOW, 9);
    InvalidateRect(WINDOW, 0, 0);
    SetForegroundWindow(WINDOW);
}

#[inline(never)]
pub unsafe fn details(o: &focus::Observer) {
    if WINDOW == 0 {
        return;
    }
    if !o.active() {
        setup::message(
            WINDOW,
            loc!("Learning paused", "Öğrenme duraklatıldı"),
            false,
        );
        return;
    }
    let now = GetTickCount64();
    let mut b = [0; 1896];
    let mut t = Text {
        buf: &mut b,
        len: 0,
    };
    macro_rules! line {
        () => {
            let _ = writeln!(t);
        };
    }
    o.energy.health.describe(&mut t, now);
    line!();
    if o.energy.startup.invalid || o.energy.startup.elapsed != 0 {
        o.energy.startup.describe(&mut t);
        line!();
    }
    let d=&o.stalls;
    let _=local_write!(t,"CPU kcycles | Context {} / Discovery {} / Service {} / Heat {}\n","CPU bin döngü | Bağlam {} / Keşif {} / Hizmet {} / Isı {}\n",
        d.context_cost.mean,d.discovery_cost.mean,d.service_cost.mean,o.energy.thermal_cost.mean);
    o.target.balance.describe(&mut t,now,o.target.enabled());
    o.target.families.describe(&mut t,now);
    o.evidence.contributors(&mut t,now);
    o.energy.devices.describe(&mut t,now);
    o.evidence.describe_hot(&mut t,now);
    o.target.describe_cooling(&mut t);
    let h=&o.energy.heat;
    let _=writeln!(t,"{}",if o.energy.status(now).2==0 || h.reason.is_none(){
        loc!("Thermal limit unknown","Isı kısıtlaması bilinmiyor")
    }else if h.throttled(){
        loc!("Windows thermal limit active","Windows ısı kısıtlaması etkin")
    }else if h.reason==Some(2){
        loc!("Electrical limit","Elektrik akımı sınırlı")
    }else{loc!("No thermal throttling reported","Isı kısıtlaması bildirilmedi")});
    if o.energy.status(now).2!=0 {h.describe(&mut t);}
    o.target.comparison.describe(&mut t);
    o.target.timing.describe(now,&mut t);
    o.model.forecast_details(&mut t);
    if let Some(cpu) = o.evidence.compression_cpu(now) {
        let _ = local_write!(t,"Compression process {}.{}% of one core","Sıkıştırma işlemi tek çekirdeğin %{},{} kadarı",cpu/10,cpu%10);
    } else {
        let _ = write!(t,"{}", loc!("Compression CPU unavailable","Sıkıştırma CPU verisi yok"));
    }
    line!();
    o.target.describe_incidents(&mut t);
    o.evidence.describe(&mut t, now, &o.energy);
    o.energy.describe(&mut t, now);
    line!();
    o.graph.describe(&mut t, now);
    line!();
    o.stalls.describe(&mut t, now);
    line!();
    o.history.status(&mut t);
    line!();
    o.model.summary(&mut t, now);
    line!();
    o.model.stats(&mut t);
    line!();
    o.history.describe_returns(&mut t);
    line!();
    let [better, flat, worse, skip] = o.target.results;
    let (_, checks, applied) = o.target.counts();
    let (_, windows, matched, ready) = o.target.discovery();
    let _=local_write!(t,"Memory hints | {} applied, {} restored\nBefore / during | {} better, {} flat, {} worse, {} skipped\nMinimized {} / supported {} / idle {} | Checks {} / hints {} (EcoQoS {}) / results {}\n","Bellek önceliği | {} uygulandı, {} geri alındı\nÖncesi / sonrası | {} iyi, {} aynı, {} kötü, {} atlandı\nKüçültülen {} / desteklenen {} / boşta {} | Denetim {} / işlem {} (EcoQoS {}) / sonuç {}\n",o.hint.applied,o.hint.restored,better,flat,worse,skip,windows,matched,ready,checks,applied,o.target.eco_count(),o.target.outcomes);
    o.model
        .engine
        .describe(performance::read(), now, o.model.expected(now), &mut t);
    line!();
    if let Some(base) = o.model.engine.alerts.baseline() {
        let _ = local_write!(
            t,
            "Usual CPU {}% | {} episodes\n",
            "Olağan işlemci yükü %{} | {} uyarı\n",
            base,
            o.model.engine.alerts.count
        );
    }
    let yes = |v| {
        if v {
            loc!("yes", "evet")
        } else {
            loc!("no", "hayır")
        }
    };
    let mode = if o.energy.saving() {
        loc!("Conservation", "Tasarruf")
    } else {
        match o.energy.mode {
            1 => loc!("Quiet", "Sakin"),
            2 => loc!("Responsive", "Hızlı yanıt"),
            _ => loc!("Balanced", "Dengeli"),
        }
    };
    let _ = local_write!(
        t,
        "Balance {} | Active checks {} s\n",
        "Denge {} | Etkin denetim {} sn\n",
        mode,
        o.stalls.cadence.active_ms(o.energy.interval()) / 1000
    );
    let (_, _, _, _, _, _, ac, dc) = o.energy.status(now);
    let _ = local_write!(
        t,
        "Profile samples (max 12) | AC {} | Battery {} | Idle check {}s\n",
        "Profil örnekleri (en çok 12) | Priz {} | Pil {} | Boşta denetim {} sn\n",
        ac,
        dc,
        o.stalls.cadence.idle_ms(o.energy.idle_ms()) / 1000
    );
    let _ = local_write!(
        t,
        "Restored profiles | AC {} | Battery {}\n",
        "Geri yüklenen profiller | Priz {} | Pil {}\n",
        yes(o.energy.loaded[0]),
        yes(o.energy.loaded[1])
    );
    report(WINDOW, core::str::from_utf8(&t.buf[..t.len]).unwrap_or(""));
}
#[inline(never)]
unsafe fn report(w: H, text: &str) {
    setup::MessageBoxW(
        w,
        wide::<1898>(text).as_ptr(),
        wide::<64>(loc!(
            "MemoryWatch Lite | Diagnostics",
            "MemoryWatch Lite | Ayrıntılar"
        ))
        .as_ptr(),
        0x40,
    );
}
#[cfg(all(qa, setup_probe))]
pub unsafe fn test(o: &focus::Observer) -> bool {
    let mut v = snapshot(o, false);
    for (i, r) in v.rows.iter_mut().enumerate() {
        r.level = [0, 2, 1, 3, 0, 2][i]
    }
    order(&mut v.rows);
    if v.rows.map(|r| r.level) != [3, 2, 2, 1, 0, 0] {
        return false;
    }
    let w = create(0);
    if w == 0 {
        return false;
    }
    WINDOW = w;
    ui::set(true);
    let mut demo = snapshot(o, true);
    demo.latest.started = 1;
    demo.latest.name[..10].copy_from_slice(b"Reader.exe");
    demo.latest.result = benefit::ResultKind::Better;
    demo.latest.follow = Some(benefit::ResultKind::Better);
    demo.latest.delta = Some(4096);
    demo.latest.readings = [98304, 91136];
    VIEW = Some(demo);
    #[link(name = "user32", kind = "raw-dylib")]
    extern "system" {
        fn GetGuiResources(process: H, kind: u32) -> u32;
    }
    let mut ok = render(w, true);
    close();
    let mut before = [0u32; 2];
    // Warm up both language glyph sets before testing for growth.
    for i in 0..24 {
        if i == 4 {
            before = [GetGuiResources(-1, 0), GetGuiResources(-1, 1)]
        }
        WINDOW = create(0);
        if WINDOW == 0 {
            return false;
        }
        ui::set(i % 2 == 0);
        VIEW = Some(snapshot(o, true));
        ok &= render(WINDOW, false);
        close();
        ok &= WINDOW == 0;
    }
    ok && GetGuiResources(-1, 0) <= before[0] && GetGuiResources(-1, 1) <= before[1]
}

#[cfg(all(qa, setup_probe))]
unsafe fn render(w: H, export: bool) -> bool {
    #[link(name = "gdi32", kind = "raw-dylib")]
    extern "system" {
        fn CreateCompatibleDC(dc: H) -> H;
        fn DeleteDC(dc: H) -> i32;
        fn CreateDIBSection(
            dc: H,
            info: *const i32,
            usage: u32,
            p: *mut *mut u8,
            file: H,
            offset: u32,
        ) -> H;
        fn GdiFlush() -> i32;
    }
    let mut path = [0u16; 260];
    let n = setup::GetEnvironmentVariableW(
        wide::<32>("MWL_PANEL_PREVIEW").as_ptr(),
        path.as_mut_ptr(),
        260,
    );
    let dc = CreateCompatibleDC(0);
    let size = (W * HEIGHT * 4) as u32;
    let mut bits = core::ptr::null_mut();
    let info = [40, W, -HEIGHT, 32 * 65536 + 1, 0, size as i32, 0, 0, 0, 0];
    let bm = CreateDIBSection(dc, info.as_ptr(), 0, &mut bits, 0, 0);
    if bm == 0 || dc == 0 {
        return false;
    }
    let old = SelectObject(dc, bm);
    proc(w, 0x318, dc as usize, 0);
    GdiFlush();
    let mut ok = *bits != 0;
    if export && n > 0 && n < 260 {
        let file = CreateFileW(path.as_ptr(), 0x40000000, 0, 0, 1, 128, 0);
        if file == -1 {
            ok = false
        } else {
            let mut head = [0u8; 14];
            head[..2].copy_from_slice(b"BM");
            head[2..6].copy_from_slice(&(54 + size).to_le_bytes());
            head[10] = 54;
            for (ptr, len) in [
                (head.as_ptr(), 14),
                (info.as_ptr().cast(), 40),
                (bits, size),
            ] {
                let mut written = 0;
                ok &= WriteFile(file, ptr, len, &mut written, 0) != 0 && written == len;
            }
            CloseHandle(file);
        }
    }
    SelectObject(dc, old);
    DeleteObject(bm);
    DeleteDC(dc);
    ok
}

#[cfg(qa)]
static mut PAINTS: u32 = 0;
#[cfg(qa)]
static mut START: u64 = 0;
#[cfg(qa)]
static mut STAGE: u32 = 0;
#[cfg(qa)]
static mut SEEN: u32 = 0;
#[cfg(qa)]
pub unsafe fn trial(owner: H, o: &focus::Observer, pressure: bool, now: u64) {
    #[link(name = "user32", kind = "raw-dylib")]
    extern "system" {
        fn IsWindowVisible(w: H) -> i32;
    }
    if STAGE == 0 {
        let mut flag = [0; 2];
        STAGE = if setup::GetEnvironmentVariableW(
            wide::<24>("MWL_PANEL_TRIAL").as_ptr(),
            flag.as_mut_ptr(),
            2,
        ) == 1
            && flag[0] == 49
        {
            1
        } else {
            4
        };
        START = now;
    }
    let elapsed = now.saturating_sub(START);
    if STAGE == 1 && elapsed >= 23000 {
        WINDOW = create(owner);
        if WINDOW == 0 {
            STAGE = 4;
            return;
        }
        VIEW = Some(snapshot(o, pressure));
        ShowWindow(WINDOW, 8);
        ShowWindow(WINDOW, 8);
        STAGE = 2;
    }
    if STAGE == 2 {
        if WINDOW == 0 || IsWindowVisible(WINDOW) == 0 || IsIconic(WINDOW) != 0 {
            STAGE = 4;
            return;
        }
        SEEN += 1;
        if elapsed >= 98000 {
            close();
            STAGE = 3;
        }
    }
}
#[cfg(qa)]
pub unsafe fn trial_ok() -> bool {
    STAGE == 3 && PAINTS > 0 && SEEN >= 5 && WINDOW == 0
}
