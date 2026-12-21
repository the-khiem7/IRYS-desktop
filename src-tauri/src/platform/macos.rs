//! Read-only CoreGraphics probes. Neither call captures screen or input content.
extern "C" {
    fn irys_idle_seconds() -> f64;
    fn irys_fullscreen() -> bool;
}

pub fn idle_secs() -> u32 {
    // SAFETY: both C functions have no arguments and return scalars by value.
    let seconds = unsafe { irys_idle_seconds() };
    if seconds.is_finite() {
        seconds as u32
    } else {
        0
    }
}

pub fn fullscreen_active() -> bool {
    // SAFETY: probes.c returns C99 bool and releases its window list internally.
    unsafe { irys_fullscreen() }
}
