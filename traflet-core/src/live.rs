//! Reads the collector's live feed and turns it into speeds.

use std::collections::BTreeMap;

/// Older than this, the feed is from a collector that has stopped.
const STALE_MS: u64 = 10_000;
/// "Right now" averages over this long, so the list does not flicker.
const NOW_MS: u64 = 10_000;

use crate::Point;

#[derive(Debug, PartialEq)]
pub struct Feed {
    /// Oldest first.
    pub points: Vec<Point>,
    /// App key, down and up in bytes per second, fastest first.
    pub apps: Vec<(String, f64, f64)>,
}

/// One reading: when, how long it covers, and bytes by app key.
pub struct Reading {
    pub at_ms: u64,
    pub dur_ms: u64,
    pub apps: Vec<(String, u64, u64)>,
}

/// Readings taken after `since_ms`, oldest first.
pub fn readings(text: &str, since_ms: u64) -> Vec<Reading> {
    let mut found: BTreeMap<u64, Reading> = BTreeMap::new();
    for line in text.lines() {
        let Some((at, dur, app, rx, tx)) = fields(line) else { continue };
        if at <= since_ms {
            continue;
        }
        let reading = found.entry(at).or_insert_with(|| Reading { at_ms: at, dur_ms: dur, apps: Vec::new() });
        if !app.is_empty() {
            reading.apps.push((app.to_string(), rx, tx));
        }
    }
    found.into_values().collect()
}

/// `None` when there is nothing recent. Damaged lines are skipped.
pub fn parse(text: &str, now_ms: u64) -> Option<Feed> {
    // Reading time to (duration, down bytes, up bytes).
    let mut ticks: BTreeMap<u64, (u64, u64, u64)> = BTreeMap::new();
    let mut recent: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    let mut recent_ms: BTreeMap<u64, u64> = BTreeMap::new();
    for line in text.lines() {
        let Some((at, dur, app, rx, tx)) = fields(line) else { continue };
        let tick = ticks.entry(at).or_insert((dur, 0, 0));
        tick.1 += rx;
        tick.2 += tx;
        if now_ms.saturating_sub(at) <= NOW_MS {
            recent_ms.insert(at, dur);
            if !app.is_empty() {
                let sum = recent.entry(app).or_default();
                sum.0 += rx;
                sum.1 += tx;
            }
        }
    }
    let newest = *ticks.keys().next_back()?;
    if now_ms.saturating_sub(newest) > STALE_MS {
        return None;
    }
    let per_second = |bytes: u64, ms: u64| bytes as f64 * 1000.0 / ms.max(1) as f64;
    let points = ticks
        .iter()
        .map(|(&at, &(dur, rx, tx))| Point {
            age_ms: now_ms.saturating_sub(at),
            down: per_second(rx, dur),
            up: per_second(tx, dur),
        })
        .collect();
    let window: u64 = recent_ms.values().sum();
    let mut apps: Vec<_> = recent
        .into_iter()
        .map(|(app, (rx, tx))| (app.to_string(), per_second(rx, window), per_second(tx, window)))
        .collect();
    apps.sort_by(|a, b| (b.1 + b.2).total_cmp(&(a.1 + a.2)));
    Some(Feed { points, apps })
}

fn fields(line: &str) -> Option<(u64, u64, &str, u64, u64)> {
    let mut parts = line.split('\t');
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "80000\t2000\told\t40000\t0\n\
                        96000\t2000\t\t0\t0\n\
                        garbage\n\
                        98000\t2000\tff\t2000\t200\n\
                        98000\t2000\tcode\t6000\t0\n";

    #[test]
    fn readings_become_speeds_and_recent_apps_are_ranked() {
        let feed = parse(TEXT, 99_000).unwrap();
        assert_eq!(feed.points, [
            Point { age_ms: 19_000, down: 20_000.0, up: 0.0 },
            Point { age_ms: 3_000, down: 0.0, up: 0.0 },
            Point { age_ms: 1_000, down: 4_000.0, up: 100.0 },
        ]);
        // Over the last two readings (4 s); "old" is too long ago.
        assert_eq!(feed.apps, [("code".to_string(), 1500.0, 0.0), ("ff".to_string(), 500.0, 50.0)]);
    }

    #[test]
    fn a_stopped_collector_gives_nothing() {
        assert_eq!(parse(TEXT, 120_000), None);
        assert_eq!(parse("", 0), None);
    }
}
