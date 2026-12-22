//! OS probes for the two suppression rules.
//!
//! The scheduling core is pure, so it cannot ask the OS anything. These two
//! functions are the whole boundary - the scheduler passes their
//! results to the core as [`crate::core::Env`].

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{fullscreen_active, idle_secs};

#[cfg(not(any(windows, target_os = "macos")))]
mod stub;
#[cfg(not(any(windows, target_os = "macos")))]
pub use stub::{fullscreen_active, idle_secs};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{fullscreen_active, idle_secs};
