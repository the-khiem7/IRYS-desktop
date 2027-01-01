//! The base break window doubles as the toast. Extra overlays reuse its config.
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::WebviewWindowBuilder;
use tauri::{AppHandle, LogicalSize, Manager, Monitor, PhysicalPosition, WebviewWindow};

use crate::core::BreakStyle;

pub const BREAK: &str = "break";
const EXTRA: &str = "break-overlay-";
// Invalidate pending WebView2 creation when a break ends or is replaced.
static GENERATION: AtomicUsize = AtomicUsize::new(0);

pub fn is_break(label: &str) -> bool {
    label == BREAK || label.starts_with(EXTRA)
}

pub const SETTINGS: &str = "settings";

const TOAST_W: f64 = 380.0;
const TOAST_H: f64 = 150.0;
const TOAST_MARGIN: f64 = 24.0;
/// Tauri 2 exposes a monitor's full bounds but not its work area, so the toast
/// keeps clear of the bottom edge by a fixed allowance instead of measuring the
/// taskbar. Generous enough for a taskbar at its default height.
const TASKBAR_ALLOWANCE: f64 = 56.0;

pub fn show_break(app: &AppHandle, style: BreakStyle) {
    let Some(win) = app.get_webview_window(BREAK) else {
        return;
    };

    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let monitor = target_monitor(app, &win);

    match style {
        BreakStyle::Overlay => place_overlay(&win, monitor.as_ref()),
        BreakStyle::Toast => place_toast(&win, monitor.as_ref()),
    }

    let _ = win.set_always_on_top(true);
    let _ = win.show();

    if matches!(style, BreakStyle::Overlay) {
        // Focus so Escape works without needing a click first. This only
        // requests window focus - it never captures raw input or blocks the OS,
        // and Skip/Snooze stay visible, so the overlay is always escapable.
        let _ = win.set_focus();
        if let Some(target) = monitor {
            show_other_monitors(app, &target, generation);
        }
    }
}

fn show_other_monitors(app: &AppHandle, target: &Monitor, generation: usize) {
    let Ok(monitors) = app.available_monitors() else {
        return;
    };
    let origins = monitors.iter().map(|monitor| *monitor.position());
    for (slot, index) in extra_outputs(*target.position(), origins).enumerate() {
        let monitor = monitors[index].clone();
        let label = format!("{EXTRA}{slot}");
        if let Some(win) = app.get_webview_window(&label) {
            place_overlay(&win, Some(&monitor));
            let _ = win.show();
            continue;
        }

        // Creating WebView2 inside a synchronous command or tray callback can deadlock.
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let Some(mut config) = app
                .config()
                .app
                .windows
                .iter()
                .find(|w| w.label == BREAK)
                .cloned()
            else {
                return;
            };
            config.label = label;
            let result = WebviewWindowBuilder::from_config(&app, &config)
                .and_then(|builder| builder.build());
            match result {
                Ok(win) => {
                    place_overlay(&win, Some(&monitor));
                    // A skip or snooze may have happened while the webview loaded.
                    let _ = app.run_on_main_thread(move || {
                        if GENERATION.load(Ordering::SeqCst) == generation {
                            let _ = win.show();
                        }
                    });
                }
                Err(err) => eprintln!("Could not create break overlay: {err}"),
            }
        });
    }
}

pub fn hide_break(app: &AppHandle) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    for (label, win) in app.webview_windows() {
        if is_break(&label) {
            let _ = win.hide();
        }
    }
}

pub fn show_settings(app: &AppHandle) {
    if let Some(win) = app.get_webview_window(SETTINGS) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

/// The monitor the break should appear on: the one holding the cursor, since
/// that is the screen the user is actually working on. Falls back to the primary
/// monitor, and then to leaving the window where it is.
fn target_monitor(app: &AppHandle, win: &WebviewWindow) -> Option<Monitor> {
    if let Ok(cursor) = win.cursor_position() {
        if let Ok(Some(monitor)) = win.monitor_from_point(cursor.x, cursor.y) {
            return Some(monitor);
        }
    }
    app.primary_monitor().ok().flatten()
}

fn place_overlay(win: &WebviewWindow, monitor: Option<&Monitor>) {
    if let Some(monitor) = monitor {
        // Cover the monitor by matching its bounds rather than asking for real
        // fullscreen: fullscreen mode on Windows fights with transparency and
        // with always-on-top.
        let _ = win.set_position(*monitor.position());
        let _ = win.set_size(*monitor.size());
    }
}

fn place_toast(win: &WebviewWindow, monitor: Option<&Monitor>) {
    let _ = win.set_size(LogicalSize::new(TOAST_W, TOAST_H));

    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let origin = monitor.position();
        let size = monitor.size();

        let to_px = |logical: f64| (logical * scale).round() as i32;

        let x = origin.x + size.width as i32 - to_px(TOAST_W) - to_px(TOAST_MARGIN);
        let y = origin.y + size.height as i32
            - to_px(TOAST_H)
            - to_px(TOAST_MARGIN + TASKBAR_ALLOWANCE);

        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}

// Mirrored displays share a desktop origin. Keep one window per distinct origin.
fn extra_outputs(
    target: PhysicalPosition<i32>,
    origins: impl Iterator<Item = PhysicalPosition<i32>>,
) -> impl Iterator<Item = usize> {
    let mut seen = vec![target];
    origins.enumerate().filter_map(move |(index, origin)| {
        if seen.contains(&origin) {
            return None;
        }
        seen.push(origin);
        Some(index)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlays_exclude_cursor_display_and_mirrors() {
        let primary = PhysicalPosition::new(0, 0);
        let left = PhysicalPosition::new(-1920, 0);
        let above = PhysicalPosition::new(0, -1080);
        let displays = [primary, left, above, primary, left];
        assert_eq!(
            extra_outputs(left, displays.into_iter()).collect::<Vec<_>>(),
            [0, 2]
        );
        assert_eq!(extra_outputs(primary, [primary].into_iter()).count(), 0);
    }
}
