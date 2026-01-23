use log::{info, warn};
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

mod audio;
mod timer;
use audio::AudioPlayer;
use timer::{TimerState, DEFAULT_ALERT_MINUTES, DEFAULT_ALERT_REPEATS, DEFAULT_TIMER_MINUTES};

slint::include_modules!();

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
    ui.set_settings_repeats(DEFAULT_ALERT_REPEATS.to_string().into());

    // --- Timer Logic ---
    let state = Rc::new(RefCell::new(TimerState::new()));
    let audio_player = Rc::new(RefCell::new(AudioPlayer::new()));
    let timer = slint::Timer::default();

    let ui_handle = ui.as_weak();
    let state_copy = state.clone();
    let audio_copy = audio_player.clone();

    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(250),
        move || {
            let now = Instant::now();
            let mut state = state_copy.borrow_mut();
            let mut audio = audio_copy.borrow_mut();

            // Check if timer just finished
            if state.check_finish(now) {
                audio.play(state.alert_repeats);
            }

            // Sync audio state
            // If the state is no longer alerting (e.g. timed out), stop audio
            if !state.alerting && audio.is_playing() {
                audio.stop();
            }

            let remaining = state.remaining(now);
            let is_audio_playing = audio.is_playing();

            if let Some(ui) = ui_handle.upgrade() {
                // Update Shimmer State
                ui.set_alert_active(is_audio_playing);

                // Handle Alert Blink and Timeout
                let mut display_visible = true;
                if state.alerting {
                    if let Some(start) = state.alert_start_time {
                        let elapsed = now.duration_since(start);
                        if elapsed > state.alert_duration {
                            state.stop_alert();
                            audio.stop();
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
    let audio_copy = audio_player.clone();
    ui.on_toggle_timer(move || {
        let mut state = state_copy.borrow_mut();
        let stopped_alert = state.toggle(Instant::now());
        if stopped_alert {
            audio_copy.borrow_mut().stop();
        }
    });

    let state_copy = state.clone();
    let audio_copy = audio_player.clone();
    ui.on_reset_timer(move || {
        state_copy.borrow_mut().reset();
        audio_copy.borrow_mut().stop();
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
            ui.set_settings_repeats(slint::SharedString::from(
                state.alert_repeats.to_string(),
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
    let audio_copy = audio_player.clone();
    let ui_handle = ui.as_weak();
    ui.on_update_settings(move |duration_str, alert_str, repeats_str| {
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
        let repeats: u32 = match repeats_str.parse::<u32>() {
            Ok(value) => value.min(60), // Cap at 60 repeats to prevent UI freeze/OOM
            Err(err) => {
                warn!("invalid alert repeats {:?}: {:?}", repeats_str, err);
                DEFAULT_ALERT_REPEATS
            }
        };

        let mut state = state_copy.borrow_mut();
        state.target_duration = Duration::from_secs(duration_mins * 60);
        state.alert_duration = Duration::from_secs(alert_mins * 60);
        state.alert_repeats = repeats;
        state.reset();
        audio_copy.borrow_mut().stop();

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
