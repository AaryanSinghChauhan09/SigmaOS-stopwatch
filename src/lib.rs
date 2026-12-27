//! stopwatch — stopwatch timer engine for SigmaOS.
//!
//! Pure state machine over `SystemTime`: start/stop/lap/reset with
//! monotonic-safe elapsed accumulation. Laps record cumulative
//! elapsed marks; per-lap deltas are derived at display time.
//!
//! Inspired by GNOME Clocks' stopwatch; clean-room implementation.
//! Fully testable — all methods take `now` explicitly.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::time::{Duration, SystemTime};

/// Stopwatch state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stopwatch {
    /// Accumulated elapsed while not running (excludes current run).
    base: Duration,
    /// When the current run started, if running.
    running_since: Option<SystemTime>,
    /// Cumulative-elapsed marks at each lap.
    marks: Vec<Duration>,
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self::new()
    }
}

impl Stopwatch {
    /// Fresh stopped stopwatch at zero.
    pub fn new() -> Self {
        Self {
            base: Duration::ZERO,
            running_since: None,
            marks: Vec::new(),
        }
    }

    /// Whether the clock is currently running.
    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }

    /// Current elapsed time at `now` (saturating; immune to clock
    /// going backwards via `duration_since` fallback).
    pub fn elapsed(&self, now: SystemTime) -> Duration {
        self.base
            + self
                .running_since
                .and_then(|t| now.duration_since(t).ok())
                .unwrap_or(Duration::ZERO)
    }

    /// Start the clock. No-op if already running.
    pub fn start(&mut self, now: SystemTime) {
        if self.running_since.is_none() {
            self.running_since = Some(now);
        }
    }

    /// Stop the clock, folding the current run into `base`.
    /// Returns elapsed at stop. No-op if already stopped.
    pub fn stop(&mut self, now: SystemTime) -> Duration {
        if let Some(t) = self.running_since.take() {
            self.base += now.duration_since(t).unwrap_or(Duration::ZERO);
        }
        self.base
    }

    /// Toggle running state; returns true if now running.
    pub fn toggle(&mut self, now: SystemTime) -> bool {
        if self.is_running() {
            self.stop(now);
            false
        } else {
            self.start(now);
            true
        }
    }

    /// Record a lap mark at current elapsed. Returns the lap's own
    /// duration (delta from previous mark or start). Works while
    /// running or stopped; returns `None` for a zero-length first
    /// instant? No — always returns the lap delta.
    pub fn lap(&mut self, now: SystemTime) -> Duration {
        let total = self.elapsed(now);
        let prev = self.marks.last().copied().unwrap_or(Duration::ZERO);
        self.marks.push(total);
        total.saturating_sub(prev)
    }

    /// Lap count.
    pub fn lap_count(&self) -> usize {
        self.marks.len()
    }

    /// All lap deltas in order (oldest first).
    pub fn lap_deltas(&self) -> Vec<Duration> {
        let mut out = Vec::with_capacity(self.marks.len());
        let mut prev = Duration::ZERO;
        for m in &self.marks {
            out.push(m.saturating_sub(prev));
            prev = *m;
        }
        out
    }

    /// Fastest lap delta, if any.
    pub fn best_lap(&self) -> Option<Duration> {
        self.lap_deltas().into_iter().min()
    }

    /// Slowest lap delta, if any.
    pub fn worst_lap(&self) -> Option<Duration> {
        self.lap_deltas().into_iter().max()
    }

    /// Reset to zero, stopped, laps cleared.
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Serialize to the CLI's flat state representation.
    ///
    /// `now` is used to fold a running clock's current segment into
    /// the reported elapsed so callers can persist a stable snapshot.
    pub fn to_fields(&self, now: SystemTime) -> (bool, u64, u64, Vec<u64>) {
        (
            self.is_running(),
            self.elapsed(now).as_millis() as u64,
            epoch_secs(now),
            self.marks.iter().map(|d| d.as_millis() as u64).collect(),
        )
    }

    /// Rebuild from persisted fields.
    ///
    /// `elapsed_ms`/`saved_epoch` describe total elapsed (ms) at the
    /// moment the state file was written; if `running`, the clock
    /// resumes counting from `saved_epoch` so elapsed(now) =
    /// elapsed_ms + (now − saved_epoch).
    pub fn from_fields(running: bool, elapsed_ms: u64, saved_epoch: u64, marks: &[u64]) -> Self {
        let saved_at = SystemTime::UNIX_EPOCH + Duration::from_secs(saved_epoch);
        Self {
            base: Duration::from_millis(elapsed_ms),
            running_since: if running { Some(saved_at) } else { None },
            marks: marks.iter().map(|s| Duration::from_millis(*s)).collect(),
        }
    }
}

/// Seconds since UNIX epoch (0 on pre-epoch times).
pub fn epoch_secs(t: SystemTime) -> u64 {
    t.duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `HH:MM:SS.cs` formatter (centiseconds).
pub fn fmt_hms_cs(d: Duration) -> String {
    let cs = d.as_millis() / 10;
    let s = cs / 100;
    format!(
        "{:02}:{:02}:{:02}.{:02}",
        s / 3600,
        (s / 60) % 60,
        s % 60,
        cs % 100
    )
}

/// `MM:SS.cs` formatter (no hours).
pub fn fmt_ms_cs(d: Duration) -> String {
    let cs = d.as_millis() / 10;
    let s = cs / 100;
    format!("{:02}:{:02}.{:02}", (s / 60) % 60, s % 60, cs % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000 + secs)
    }

    #[test]
    fn start_stop_accumulates() {
        let mut sw = Stopwatch::new();
        assert_eq!(sw.elapsed(at(0)), Duration::ZERO);
        sw.start(at(10));
        assert!(sw.is_running());
        assert_eq!(sw.elapsed(at(15)), Duration::from_secs(5));
        let stopped = sw.stop(at(20));
        assert_eq!(stopped, Duration::from_secs(10));
        assert!(!sw.is_running());
        // Stopped clock freezes.
        assert_eq!(sw.elapsed(at(100)), Duration::from_secs(10));
    }

    #[test]
    fn restart_adds_to_base() {
        let mut sw = Stopwatch::new();
        sw.start(at(0));
        sw.stop(at(10));
        sw.start(at(20));
        assert_eq!(sw.elapsed(at(25)), Duration::from_secs(15));
        sw.stop(at(30));
        assert_eq!(sw.elapsed(at(999)), Duration::from_secs(20));
    }

    #[test]
    fn double_start_is_noop() {
        let mut sw = Stopwatch::new();
        sw.start(at(0));
        sw.start(at(5)); // ignored
        assert_eq!(sw.elapsed(at(10)), Duration::from_secs(10));
    }

    #[test]
    fn laps_record_deltas() {
        let mut sw = Stopwatch::new();
        sw.start(at(0));
        let l1 = sw.lap(at(10)); // total 10, delta 10
        let l2 = sw.lap(at(25)); // total 25, delta 15
        assert_eq!(l1, Duration::from_secs(10));
        assert_eq!(l2, Duration::from_secs(15));
        assert_eq!(sw.lap_count(), 2);
        assert_eq!(sw.best_lap(), Some(Duration::from_secs(10)));
        assert_eq!(sw.worst_lap(), Some(Duration::from_secs(15)));
    }

    #[test]
    fn lap_while_stopped_uses_frozen_elapsed() {
        let mut sw = Stopwatch::new();
        sw.start(at(0));
        sw.stop(at(10));
        let d = sw.lap(at(999)); // elapsed still 10
        assert_eq!(d, Duration::from_secs(10));
    }

    #[test]
    fn reset_clears_everything() {
        let mut sw = Stopwatch::new();
        sw.start(at(0));
        sw.lap(at(5));
        sw.reset();
        assert!(!sw.is_running());
        assert_eq!(sw.elapsed(at(100)), Duration::ZERO);
        assert_eq!(sw.lap_count(), 0);
    }

    #[test]
    fn clock_rollback_safe() {
        let mut sw = Stopwatch::new();
        sw.start(at(100));
        // now < running_since → duration_since errs → 0 elapsed
        assert_eq!(sw.elapsed(at(50)), Duration::ZERO);
    }

    #[test]
    fn formatters() {
        assert_eq!(fmt_ms_cs(Duration::from_millis(61_250)), "01:01.25");
        assert_eq!(fmt_hms_cs(Duration::from_secs(3723)), "01:02:03.00");
    }

    #[test]
    fn roundtrip_fields() {
        let mut sw = Stopwatch::new();
        sw.base = Duration::from_secs(42);
        sw.marks = vec![Duration::from_millis(10_000), Duration::from_millis(30_000)];
        let t = at(500);
        let (run, elapsed, saved, marks) = sw.to_fields(t);
        assert!(!run);
        assert_eq!(elapsed, 42_000);
        assert_eq!(saved, epoch_secs(t));
        assert_eq!(marks, vec![10_000, 30_000]);
        let sw2 = Stopwatch::from_fields(run, elapsed, saved, &marks);
        assert_eq!(sw2.elapsed(at(600)), Duration::from_secs(42));
        assert_eq!(
            sw2.lap_deltas(),
            vec![Duration::from_secs(10), Duration::from_secs(20)]
        );
    }

    #[test]
    fn running_roundtrip_resumes() {
        let mut sw = Stopwatch::new();
        sw.start(at(100));
        let t = at(110); // 10s in
        let (run, elapsed, saved, marks) = sw.to_fields(t);
        assert!(run);
        assert_eq!(elapsed, 10_000);
        let sw2 = Stopwatch::from_fields(run, elapsed, saved, &marks);
        // 5s after save → 15s total
        assert_eq!(sw2.elapsed(at(115)), Duration::from_secs(15));
        assert!(sw2.is_running());
    }
}
