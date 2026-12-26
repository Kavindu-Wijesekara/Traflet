//! Whether anyone can see the window. On Wayland neither GTK nor the page is
//! told about minimizing, but the compositor stops asking for frames, so a
//! requested repaint never happens.

use gtk::prelude::WidgetExt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use tauri::{State, WebviewWindow};

#[derive(Default)]
pub struct Frames {
    watching: AtomicBool,
    painted: Arc<AtomicU64>,
    seen: AtomicU64,
}

/// True if the repaint asked for last time has happened. Meant to be asked
/// about once a second. Not `async`: GTK is only used from the main thread.
#[tauri::command]
pub fn window_shown(window: WebviewWindow, frames: State<'_, Frames>) -> bool {
    let Ok(gtk) = window.gtk_window() else { return true };
    let Some(clock) = gtk.frame_clock() else { return true };
    let first = !frames.watching.swap(true, Relaxed);
    if first {
        let painted = frames.painted.clone();
        clock.connect_after_paint(move |_| {
            painted.fetch_add(1, Relaxed);
        });
    }
    let painted = frames.painted.load(Relaxed);
    let shown = frames.seen.swap(painted, Relaxed) != painted;
    gtk.queue_draw_area(0, 0, 1, 1);
    first || shown
}
