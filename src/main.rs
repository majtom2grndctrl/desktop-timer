use log::{info, warn};
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use std::cell::RefCell;
use std::io::Cursor;
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();

const DEFAULT_TIMER_MINUTES: u64 = 15;
const DEFAULT_ALERT_MINUTES: u64 = 5;
const DEFAULT_ALERT_REPEATS: u32 = 5;

struct TimerState {
    target_duration: Duration,
    alert_duration: Duration,
    elapsed_accumulated: Duration,
    start_time: Option<Instant>,
    running: bool,
    alerting: bool,
    alert_start_time: Option<Instant>,
    sink: Option<rodio::Sink>,
    _stream: Option<rodio::OutputStream>,
}

impl TimerState {
    fn new() -> Self {
        Self {
            target_duration: Duration::from_secs(DEFAULT_TIMER_MINUTES * 60),
            alert_duration: Duration::from_secs(DEFAULT_ALERT_MINUTES * 60),
            elapsed_accumulated: Duration::ZERO,
            start_time: None,
            running: false,
            alerting: false,
            alert_start_time: None,
            sink: None,
            _stream: None,
        }
    }

    fn remaining(&self) -> Duration {
        let elapsed_current = if self.running {
            if let Some(start) = self.start_time {
                start.elapsed()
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

    fn stop_alert(&mut self) {
        self.alerting = false;
        self.alert_start_time = None;
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self._stream = None;
    }

    fn toggle(&mut self) {
        if self.alerting {
            // Stop alerting
            self.stop_alert();
            return;
        }

        if self.running {
            // Pause
            if let Some(start) = self.start_time {
                self.elapsed_accumulated += start.elapsed();
            }
            self.start_time = None;
            self.running = false;
        } else {
            // Start
            if self.remaining().is_zero() {
                // Restart if finished
                self.elapsed_accumulated = Duration::ZERO;
            }
            self.start_time = Some(Instant::now());
            self.running = true;
        }
    }

    fn reset(&mut self) {
        self.running = false;
        self.start_time = None;
        self.elapsed_accumulated = Duration::ZERO;
        self.stop_alert();
    }
}

fn play_alert_sound(state: &mut TimerState) {
    let stream = match rodio::OutputStreamBuilder::open_default_stream() {
        Ok(output) => output,
        Err(err) => {
            warn!("audio output init failed: {:?}", err);
            return;
        }
    };

    let sink = rodio::Sink::connect_new(stream.mixer());

    let sound_data = include_bytes!("../assets/sounds/825219__fenrir21__formula-1-radio.mp3");
    let mut appended = 0;

    for _ in 0..DEFAULT_ALERT_REPEATS {
        let cursor = Cursor::new(sound_data.as_ref());
        match rodio::Decoder::try_from(cursor) {
            Ok(source) => {
                sink.append(source);
                appended += 1;
            }
            Err(err) => {
                warn!("audio decode failed: {:?}", err);
            }
        }
    }

    if appended == 0 {
        warn!("no alert audio sources appended; skipping playback");
        return;
    }

    state.sink = Some(sink);
    state._stream = Some(stream);
}

fn main() -> Result<(), slint::PlatformError> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("desktop-timer starting");

    let ui = AppWindow::new()?;

    // --- Window Placement Logic ---
    ui.window().with_winit_window(|winit_window| {
        winit_window.set_window_level(slint::winit_030::winit::window::WindowLevel::AlwaysOnTop);

        let monitor = winit_window
            .primary_monitor()
            .or_else(|| winit_window.current_monitor());
        if let Some(monitor) = monitor {
            let screen_size = monitor.size();
            let window_size = winit_window.outer_size();
            let padding = 12;
            let x = screen_size.width as i32 - window_size.width as i32 - padding;
            let y = screen_size.height as i32 - window_size.height as i32 - padding;
            winit_window
                .set_outer_position(slint::winit_030::winit::dpi::PhysicalPosition::new(x, y));
        } else {
            warn!("no monitor detected; skipping initial window placement");
        }
    });

    // --- Initial UI state from constants ---
    ui.set_minutes_tens_display(((DEFAULT_TIMER_MINUTES / 10).to_string()).into());
    ui.set_minutes_ones_display(((DEFAULT_TIMER_MINUTES % 10).to_string()).into());
    ui.set_minutes_is_single_digit(DEFAULT_TIMER_MINUTES < 10);
    ui.set_settings_duration(DEFAULT_TIMER_MINUTES.to_string().into());
    ui.set_settings_alert(DEFAULT_ALERT_MINUTES.to_string().into());

    // --- Timer Logic ---
    let state = Rc::new(RefCell::new(TimerState::new()));
    let timer = slint::Timer::default();

    let ui_handle = ui.as_weak();
    let state_copy = state.clone();

    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(250),
        move || {
            let mut state = state_copy.borrow_mut();
            let remaining = state.remaining();

            // Check audio status
            let is_audio_playing = state.sink.as_ref().map(|s| !s.empty()).unwrap_or(false);

            if state.running && remaining.is_zero() {
                // Time's up!
                state.running = false;
                state.start_time = None;
                state.elapsed_accumulated = state.target_duration;

                // Trigger alert
                state.alerting = true;
                state.alert_start_time = Some(Instant::now());

                play_alert_sound(&mut state);
            }

            if let Some(ui) = ui_handle.upgrade() {
                // Update Shimmer State
                ui.set_alert_active(is_audio_playing);

                // Handle Alert Blink
                let mut display_visible = true;
                if state.alerting {
                    if let Some(start) = state.alert_start_time {
                        let elapsed = start.elapsed();
                        if elapsed > state.alert_duration {
                            state.stop_alert();
                        } else {
                            // Blink 1s on, 1s off
                            if (elapsed.as_secs() % 2) == 1 {
                                display_visible = false;
                            }
                        }
                    }
                }

                let total_millis = remaining.as_millis();
                let total_seconds = total_millis / 1000;
                let minutes = total_seconds / 60;
                let seconds = total_seconds % 60;

                if display_visible {
                    let minutes_tens = (minutes / 10).to_string();
                    let minutes_ones = (minutes % 10).to_string();
                    let is_single = minutes < 10;

                    let seconds_str = format!("{:02}", seconds);
                    let colon_vis = if state.running && !state.alerting {
                        // Flash every 750ms
                        (total_millis / 750) % 2 == 0
                    } else {
                        true
                    };

                    ui.set_minutes_tens_display(minutes_tens.into());
                    ui.set_minutes_ones_display(minutes_ones.into());
                    ui.set_minutes_is_single_digit(is_single);
                    ui.set_seconds_display(seconds_str.into());
                    ui.set_colon_visible(colon_vis);
                } else {
                    ui.set_minutes_tens_display("".into());
                    ui.set_minutes_ones_display("".into());
                    ui.set_minutes_is_single_digit(false);
                    ui.set_seconds_display("".into());
                    ui.set_colon_visible(false);
                }

                if ui.get_timer_running() != state.running {
                    ui.set_timer_running(state.running);
                }
            }
        },
    );

    let state_copy = state.clone();
    ui.on_toggle_timer(move || {
        state_copy.borrow_mut().toggle();
    });

    let state_copy = state.clone();
    ui.on_reset_timer(move || {
        state_copy.borrow_mut().reset();
    });

    let ui_handle = ui.as_weak();
    let state_copy = state.clone();
    ui.on_request_settings_sync(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let state = state_copy.borrow();
            ui.set_settings_duration(slint::SharedString::from(
                (state.target_duration.as_secs() / 60).to_string(),
            ));
            ui.set_settings_alert(slint::SharedString::from(
                (state.alert_duration.as_secs() / 60).to_string(),
            ));
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_request_drag(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.window().with_winit_window(|winit_window| {
                if let Err(err) = winit_window.drag_window() {
                    warn!("drag_window failed: {:?}", err);
                }
            });
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_drag_finished(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.window().with_winit_window(|winit_window| {
                if let Some(monitor) = winit_window.current_monitor() {
                    let screen_size = monitor.size();
                    let window_size = winit_window.outer_size();
                    let window_pos = match winit_window.outer_position() {
                        Ok(position) => position,
                        Err(err) => {
                            warn!("unable to read window position: {:?}", err);
                            slint::winit_030::winit::dpi::PhysicalPosition::new(0, 0)
                        }
                    };

                    let padding = 12;
                    let threshold = 40; // Increased threshold for corner snapping

                    let mut x = window_pos.x;
                    let mut y = window_pos.y;

                    let at_right =
                        (x + window_size.width as i32 + padding - screen_size.width as i32).abs()
                            < threshold;
                    let at_bottom =
                        (y + window_size.height as i32 + padding - screen_size.height as i32).abs()
                            < threshold;
                    let at_left = (x - padding).abs() < threshold;
                    let at_top = (y - padding).abs() < threshold;

                    if at_right && at_bottom {
                        x = screen_size.width as i32 - window_size.width as i32 - padding;
                        y = screen_size.height as i32 - window_size.height as i32 - padding;
                    } else if at_left && at_bottom {
                        x = padding;
                        y = screen_size.height as i32 - window_size.height as i32 - padding;
                    } else if at_right && at_top {
                        x = screen_size.width as i32 - window_size.width as i32 - padding;
                        y = padding;
                    } else if at_left && at_top {
                        x = padding;
                        y = padding;
                    }

                    if x != window_pos.x || y != window_pos.y {
                        winit_window.set_outer_position(
                            slint::winit_030::winit::dpi::PhysicalPosition::new(x, y),
                        );
                    }
                }
            });
        }
    });

    let state_copy = state.clone();
    let ui_handle = ui.as_weak();
    ui.on_update_settings(move |duration_str, alert_str| {
        let duration_mins: u64 = match duration_str.parse() {
            Ok(value) => value,
            Err(err) => {
                warn!("invalid timer duration {:?}: {:?}", duration_str, err);
                DEFAULT_TIMER_MINUTES
            }
        };
        let alert_mins: u64 = match alert_str.parse() {
            Ok(value) => value,
            Err(err) => {
                warn!("invalid alert duration {:?}: {:?}", alert_str, err);
                DEFAULT_ALERT_MINUTES
            }
        };

        let mut state = state_copy.borrow_mut();
        state.target_duration = Duration::from_secs(duration_mins * 60);
        state.alert_duration = Duration::from_secs(alert_mins * 60);
        state.reset();

        if let Some(ui) = ui_handle.upgrade() {
            ui.set_minutes_tens_display(((duration_mins / 10).to_string()).into());
            ui.set_minutes_ones_display(((duration_mins % 10).to_string()).into());
            ui.set_minutes_is_single_digit(duration_mins < 10);
            ui.set_seconds_display("00".into());
            ui.set_colon_visible(true);
            ui.set_timer_running(false);
        }
    });

    ui.run()
}
