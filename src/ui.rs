//! One language preference shared by the tray, setup and update workers.
#[cfg(tray)]
use super::*;
#[cfg(tray)]
use core::sync::atomic::{AtomicU8, Ordering::Relaxed};
#[cfg(tray)]
static LANGUAGE: AtomicU8 = AtomicU8::new(0);
#[cfg(tray)]
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetUserDefaultLangID() -> u16;
    fn GetUserDefaultGeoName(p: *mut u16, n: i32) -> i32;
}
#[cfg(tray)]
pub fn tr() -> bool {
    let cached = LANGUAGE.load(Relaxed);
    if cached != 0 {
        return cached == 2;
    }
    unsafe {
        let v = setup::language(None).unwrap_or(0);
        let mut geo = [0; 8];
        let local = if matches!(v, 1 | 2) {
            v == 2
        } else {
            GetUserDefaultLangID() & 1023 == 31
                || (GetUserDefaultGeoName(geo.as_mut_ptr(), 8) > 0 && geo[..2] == [84, 82])
        };
        set(local);
        local
    }
}
#[cfg(tray)]
pub fn set(t: bool) {
    LANGUAGE.store(if t { 2 } else { 1 }, Relaxed)
}
#[cfg(tray)]
pub unsafe fn toggle() {
    let next = !tr();
    set(next);
    if setup::language(Some(if next { 2 } else { 1 })).is_none() {
        setup::message(
            0,
            if next {
                "Dil yalnızca bu oturum için değiştirildi."
            } else {
                "Language changed for this session only."
            },
            false,
        );
    }
}
#[cfg(not(tray))]
pub fn tr() -> bool {
    false
}

macro_rules! loc {
    ($en:expr,$tr:expr) => {
        if crate::ui::tr() {
            $tr
        } else {
            $en
        }
    };
}
macro_rules! local_write {
    ($dst:expr,$en:literal,$tr:literal $(,$arg:expr)* $(,)?)=>{
        if crate::ui::tr(){write!($dst,$tr $(,$arg)*)}else{write!($dst,$en $(,$arg)*)}
    };
}
