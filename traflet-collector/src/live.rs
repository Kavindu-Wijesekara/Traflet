//! The last few minutes of traffic, for the window's live graph. Kept in a
//! small file under /run (memory), rewritten on every reading.

use crate::account::Delta;
use std::collections::VecDeque;

/// Five minutes of 2-second readings.
const KEEP: usize = 150;

#[derive(Default)]
pub struct Live {
    ticks: VecDeque<String>,
}

impl Live {
    /// Adds one reading taken at `at_ms` (Unix time) covering `dur_ms`.
    pub fn push(&mut self, at_ms: u64, dur_ms: u64, deltas: &[Delta]) {
        let line = |app: &str, rx, tx| format!("{at_ms}\t{dur_ms}\t{app}\t{rx}\t{tx}\n");
        let tick = if deltas.is_empty() {
            line("", 0, 0)
        } else {
            // Program names are arbitrary, so keep separators out of them.
            deltas.iter().map(|d| line(&d.app.replace(['\t', '\n'], " "), d.rx, d.tx)).collect()
        };
        self.ticks.push_back(tick);
        if self.ticks.len() > KEEP {
            self.ticks.pop_front();
        }
    }

    /// One tab-separated line per app and reading: time, duration, app, down,
    /// up. A reading with no traffic has one line with an empty app.
    pub fn render(&self) -> String {
        self.ticks.iter().map(String::as_str).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn delta(app: &str, rx: u64, tx: u64) -> Delta {
        Delta { app: app.into(), rx, tx, origin: Default::default() }
    }

    #[test]
    fn idle_and_busy_readings_are_both_listed() {
        let mut live = Live::default();
        live.push(1000, 2000, &[]);
        live.push(3000, 2000, &[delta("a\tb", 5, 1), delta("c", 2, 0)]);
        assert_eq!(live.render(), "1000\t2000\t\t0\t0\n3000\t2000\ta b\t5\t1\n3000\t2000\tc\t2\t0\n");
    }

    #[test]
    fn only_the_last_150_readings_are_kept() {
        let mut live = Live::default();
        for n in 0..151 {
            live.push(n, 2000, &[]);
        }
        assert_eq!(live.render().lines().count(), 150);
        assert!(live.render().starts_with("1\t"));
    }
}
