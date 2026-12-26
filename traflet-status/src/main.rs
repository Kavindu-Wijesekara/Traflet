//! Prints what Traflet knows right now as one line of JSON, for the panel
//! widget. Always exits successfully; the `collector` field says what is wrong.

use traflet_core::{Core, Paths};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let now_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let status = Core::new(Paths::from_env()).status(&today, now_ms);
    if let Ok(json) = serde_json::to_string(&status) {
        // The reader may have gone away, which is not worth a crash.
        let _ = writeln!(std::io::stdout(), "{json}");
    }
}
