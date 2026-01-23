use std::time::{Duration, Instant};

pub const DEFAULT_TIMER_MINUTES: u64 = 15;
pub const DEFAULT_ALERT_MINUTES: u64 = 5;
pub const DEFAULT_ALERT_REPEATS: u32 = 5;

pub struct TimerState {
    pub target_duration: Duration,
    pub alert_duration: Duration,
    pub alert_repeats: u32,
    pub elapsed_accumulated: Duration,
    pub start_time: Option<Instant>,
    pub running: bool,
    pub alerting: bool,
    pub alert_start_time: Option<Instant>,
}

impl TimerState {
    pub fn new() -> Self {
        Self {
            target_duration: Duration::from_secs(DEFAULT_TIMER_MINUTES * 60),
            alert_duration: Duration::from_secs(DEFAULT_ALERT_MINUTES * 60),
            alert_repeats: DEFAULT_ALERT_REPEATS,
            elapsed_accumulated: Duration::ZERO,
            start_time: None,
            running: false,
            alerting: false,
            alert_start_time: None,
        }
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        let elapsed_current = if self.running {
            if let Some(start) = self.start_time {
                // Prevent panic if 'now' is slightly before 'start' due to system clock quirks, though unlikely with Instant
                if now >= start {
                    now.duration_since(start)
                } else {
                    Duration::ZERO
                }
            } else {
                Duration::ZERO
            }
        } else {
            Duration::ZERO
        };

        let total_elapsed = self.elapsed_accumulated + elapsed_current;
        if total_elapsed >= self.target_duration {
            Duration::ZERO
        } else {
            self.target_duration - total_elapsed
        }
    }

    pub fn stop_alert(&mut self) {
        self.alerting = false;
        self.alert_start_time = None;
    }

    /// Returns true if the timer just finished and should start alerting
    pub fn check_finish(&mut self, now: Instant) -> bool {
        if self.running && self.remaining(now).is_zero() {
            self.running = false;
            self.start_time = None;
            self.elapsed_accumulated = self.target_duration;
            self.alerting = true;
            self.alert_start_time = Some(now);
            true
        } else {
            false
        }
    }

    /// Toggles between Start and Pause.
    /// Returns true if the alert was stopped by this action.
    pub fn toggle(&mut self, now: Instant) -> bool {
        if self.alerting {
            // Stop alerting
            self.stop_alert();
            return true;
        }

        if self.running {
            // Pause
            if let Some(start) = self.start_time {
                if now >= start {
                    self.elapsed_accumulated += now.duration_since(start);
                }
            }
            self.start_time = None;
            self.running = false;
        } else {
            // Start
            if self.remaining(now).is_zero() {
                // Restart if finished
                self.elapsed_accumulated = Duration::ZERO;
            }
            self.start_time = Some(now);
            self.running = true;
        }
        false
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.start_time = None;
        self.elapsed_accumulated = Duration::ZERO;
        self.stop_alert();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let state = TimerState::new();
        assert_eq!(state.target_duration, Duration::from_secs(DEFAULT_TIMER_MINUTES * 60));
        assert_eq!(state.alert_duration, Duration::from_secs(DEFAULT_ALERT_MINUTES * 60));
        assert_eq!(state.alert_repeats, DEFAULT_ALERT_REPEATS);
        assert!(!state.running);
        assert!(!state.alerting);
        assert_eq!(state.elapsed_accumulated, Duration::ZERO);
    }

    #[test]
    fn test_toggle_start_pause() {
        let mut state = TimerState::new();
        let start = Instant::now();
        
        // Start
        state.toggle(start);
        assert!(state.running);
        assert_eq!(state.start_time, Some(start));

        // Advance time by 10 seconds
        let now = start + Duration::from_secs(10);
        
        // Pause
        state.toggle(now);
        assert!(!state.running);
        assert!(state.start_time.is_none());
        assert_eq!(state.elapsed_accumulated, Duration::from_secs(10));
    }

    #[test]
    fn test_reset() {
        let mut state = TimerState::new();
        let start = Instant::now();

        state.toggle(start); // Start
        let now = start + Duration::from_secs(10);
        state.toggle(now); // Pause
        
        assert_eq!(state.elapsed_accumulated, Duration::from_secs(10));

        state.reset();
        assert!(!state.running);
        assert!(state.start_time.is_none());
        assert_eq!(state.elapsed_accumulated, Duration::ZERO);
        assert!(!state.alerting);
    }

    #[test]
    fn test_remaining_calculation() {
        let mut state = TimerState::new();
        state.target_duration = Duration::from_secs(60);
        let start = Instant::now();

        // Initially full duration
        assert_eq!(state.remaining(start), Duration::from_secs(60));

        state.toggle(start); // Start
        
        // 10 seconds later
        let now = start + Duration::from_secs(10);
        assert_eq!(state.remaining(now), Duration::from_secs(50));
        
        state.toggle(now); // Pause
        
        // 20 seconds later (paused for 10s)
        let later = now + Duration::from_secs(10);
        // Should still be 50s because it was paused
        assert_eq!(state.remaining(later), Duration::from_secs(50));
    }

    #[test]
    fn test_restart_after_finish() {
        let mut state = TimerState::new();
        state.target_duration = Duration::from_secs(10);
        let start = Instant::now();
        
        state.toggle(start); // Start
        
        let finish_time = start + Duration::from_secs(10);
        
        // Check finish at exact time
        // remaining is 0
        assert_eq!(state.remaining(finish_time), Duration::ZERO);
        
        // Trigger check_finish
        assert!(state.check_finish(finish_time));
        assert!(state.alerting);
        assert!(!state.running);

        // Simulate user stopping alert
        state.stop_alert();
        assert!(!state.alerting);

        // Now toggle should restart
        let restart_time = finish_time + Duration::from_secs(5);
        state.toggle(restart_time);
        assert!(state.running);
        
        // Should be full duration again
        assert_eq!(state.remaining(restart_time), Duration::from_secs(10));
    }

    #[test]
    fn test_toggle_stops_alert() {
        let mut state = TimerState::new();
        state.alerting = true;
        let now = Instant::now();
        
        let stopped_alert = state.toggle(now);
        assert!(stopped_alert);
        assert!(!state.alerting);
        assert!(!state.running);
    }
}
