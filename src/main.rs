use std::f32::consts::TAU;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, Local, NaiveTime, TimeZone};
use eframe::egui;
use rodio::buffer::SamplesBuffer;
use rodio::source::Source;
use rodio::{OutputStreamBuilder, Sink};

const SAMPLE_RATE: u32 = 44_100;
const ALERT_LENGTH: Duration = Duration::from_secs(18);
const RINGTONE_NAMES: [&str; 5] = ["Aurora", "Pulse", "Sunrise", "Orbit", "Spark"];

// These short, original melodies are synthesized locally. No audio files or
// copyrighted ringtone assets are bundled with the application.
const MELODIES: [&[(f32, u32)]; 5] = [
    &[
        (784.0, 180),
        (0.0, 70),
        (988.0, 180),
        (0.0, 70),
        (1175.0, 260),
        (0.0, 90),
        (988.0, 180),
        (0.0, 70),
        (784.0, 260),
    ],
    &[
        (659.0, 150),
        (0.0, 100),
        (659.0, 150),
        (0.0, 170),
        (784.0, 150),
        (0.0, 100),
        (784.0, 150),
        (0.0, 170),
        (988.0, 320),
    ],
    &[
        (523.0, 180),
        (659.0, 180),
        (784.0, 180),
        (1046.0, 320),
        (0.0, 100),
        (784.0, 180),
        (1046.0, 320),
    ],
    &[
        (880.0, 130),
        (740.0, 130),
        (659.0, 260),
        (0.0, 100),
        (740.0, 130),
        (880.0, 130),
        (988.0, 300),
    ],
    &[
        (1046.0, 120),
        (0.0, 60),
        (1318.0, 120),
        (0.0, 60),
        (1568.0, 260),
        (0.0, 100),
        (1318.0, 120),
        (0.0, 60),
        (1046.0, 260),
    ],
];

#[derive(Clone)]
struct SharedState {
    enabled: bool,
    alarm_active: bool,
    next_alarm_at: Option<i64>,
    next_ring_at: Option<i64>,
    repeat_minutes: u32,
    rings_started: u64,
    current_tone: Option<usize>,
    status: String,
    sound_status: String,
}

impl Default for SharedState {
    fn default() -> Self {
        Self {
            enabled: false,
            alarm_active: false,
            next_alarm_at: None,
            next_ring_at: None,
            repeat_minutes: 5,
            rings_started: 0,
            current_tone: None,
            status: "No alarm is armed.".to_owned(),
            sound_status: "Starting audio engine…".to_owned(),
        }
    }
}

enum AudioCommand {
    PlayTone(usize),
    Stop,
}

struct WakeCycleApp {
    shared: Arc<Mutex<SharedState>>,
    audio_tx: mpsc::Sender<AudioCommand>,
    alarm_input: String,
    repeat_minutes: u32,
    validation_message: Option<String>,
}

impl WakeCycleApp {
    fn new(
        shared: Arc<Mutex<SharedState>>,
        audio_tx: mpsc::Sender<AudioCommand>,
    ) -> Self {
        let suggested_time = (Local::now() + chrono::Duration::minutes(1))
            .format("%H:%M")
            .to_string();

        Self {
            shared,
            audio_tx,
            alarm_input: suggested_time,
            repeat_minutes: 5,
            validation_message: None,
        }
    }

    fn arm_alarm(&mut self) {
        let parsed_time = match NaiveTime::parse_from_str(&self.alarm_input, "%H:%M") {
            Ok(time) => time,
            Err(_) => {
                self.validation_message = Some(
                    "Enter a valid 24-hour time in HH:MM format, such as 07:30 or 18:45."
                        .to_owned(),
                );
                return;
            }
        };

        let now = Local::now();
        let Some(timestamp) = next_alarm_epoch(now, parsed_time) else {
            self.validation_message = Some(
                "That local time could not be scheduled. Try another time.".to_owned(),
            );
            return;
        };

        let mut state = self.shared.lock().unwrap_or_else(|p| p.into_inner());
        state.enabled = true;
        state.alarm_active = false;
        state.next_alarm_at = Some(timestamp);
        state.next_ring_at = None;
        state.repeat_minutes = self.repeat_minutes;
        state.rings_started = 0;
        state.current_tone = None;
        state.status = format!(
            "Alarm armed for {}. It will repeat every {} minute(s) until stopped.",
            format_local_timestamp(timestamp),
            self.repeat_minutes
        );
        self.validation_message = None;
    }

    fn stop_alarm(&mut self) {
        {
            let mut state = self.shared.lock().unwrap_or_else(|p| p.into_inner());
            state.enabled = false;
            state.alarm_active = false;
            state.next_alarm_at = None;
            state.next_ring_at = None;
            state.current_tone = None;
            state.status = "Alarm stopped. Set a new time when you are ready.".to_owned();
        }
        let _ = self.audio_tx.send(AudioCommand::Stop);
    }
}

impl eframe::App for WakeCycleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_secs(1));

        let now = Local::now();
        let now_timestamp = now.timestamp();
        let snapshot = self
            .shared
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.heading("WakeCycle");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("RUST DESKTOP ALARM").small().weak());
                });
            });
            ui.label("A little harder to sleep through.");

            ui.add_space(18.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new(now.format("%A, %d %B %Y").to_string()).weak());
                ui.add_space(2.0);
                ui.heading(
                    egui::RichText::new(now.format("%I:%M:%S %p").to_string()).size(38.0),
                );
                ui.label("Your local time");
            });

            ui.add_space(16.0);
            ui.heading("Set your alarm");
            ui.label("Use 24-hour time. Example: 06:45 or 21:10.");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("Alarm time");
                ui.add(
                    egui::TextEdit::singleline(&mut self.alarm_input)
                        .desired_width(100.0)
                        .hint_text("HH:MM"),
                );
            });

            egui::ComboBox::from_label("Repeat interval")
                .selected_text(format!("Every {} minutes", self.repeat_minutes))
                .show_ui(ui, |ui| {
                    for minutes in [1, 3, 5, 10, 15] {
                        ui.selectable_value(
                            &mut self.repeat_minutes,
                            minutes,
                            format!("{} minute(s)", minutes),
                        );
                    }
                });

            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "Each alert plays for about 18 seconds. The next alert uses a different ringtone.",
                )
                .small()
                .weak(),
            );

            if let Some(message) = &self.validation_message {
                ui.add_space(6.0);
                ui.colored_label(egui::Color32::LIGHT_RED, message);
            }

            ui.add_space(12.0);
            if snapshot.alarm_active {
                let width = ui.available_width();
                if ui
                    .add_sized(
                        [width, 46.0],
                        egui::Button::new(
                            egui::RichText::new("STOP ALARM")
                                .strong()
                                .size(17.0),
                        )
                        .fill(egui::Color32::from_rgb(170, 48, 55)),
                    )
                    .clicked()
                {
                    self.stop_alarm();
                }
            } else {
                let width = ui.available_width();
                let label = if snapshot.enabled {
                    "Update alarm"
                } else {
                    "Set alarm"
                };
                if ui
                    .add_sized([width, 44.0], egui::Button::new(egui::RichText::new(label).strong()))
                    .clicked()
                {
                    self.arm_alarm();
                }
            }

            ui.add_space(18.0);
            ui.heading("Alarm status");
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if snapshot.alarm_active {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 105, 105),
                        egui::RichText::new("●  ALARM ACTIVE").strong(),
                    );
                    if let Some(tone) = snapshot.current_tone {
                        ui.label(format!(
                            "Last ringtone: {}  •  Alert #{}",
                            RINGTONE_NAMES[tone], snapshot.rings_started
                        ));
                    }
                    if let Some(next_ring) = snapshot.next_ring_at {
                        ui.label(format!(
                            "Next alert in {}",
                            format_countdown(next_ring - now_timestamp)
                        ));
                    }
                } else if snapshot.enabled {
                    ui.colored_label(
                        egui::Color32::from_rgb(115, 205, 155),
                        egui::RichText::new("●  ALARM ARMED").strong(),
                    );
                    if let Some(next_alarm) = snapshot.next_alarm_at {
                        ui.label(format!("Next alarm: {}", format_local_timestamp(next_alarm)));
                        ui.label(format!(
                            "Starts in {}",
                            format_countdown(next_alarm - now_timestamp)
                        ));
                    }
                } else {
                    ui.colored_label(egui::Color32::GRAY, "○  NO ACTIVE ALARM");
                }
                ui.add_space(4.0);
                ui.label(&snapshot.status);
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label("Sound engine:");
                ui.label(&snapshot.sound_status);
            });
            ui.label(
                egui::RichText::new("5 built-in tones rotate automatically: Aurora, Pulse, Sunrise, Orbit and Spark.")
                    .small()
                    .weak(),
            );
            ui.add_space(8.0);
            ui.separator();
            ui.label(
                egui::RichText::new(
                    "Keep WakeCycle running. Minimizing the window is fine; closing the app or putting the computer to sleep can stop alarms.",
                )
                .small()
                .weak(),
            );
        });
    }
}

fn next_alarm_epoch(now: DateTime<Local>, target_time: NaiveTime) -> Option<i64> {
    // Check today and the next two local dates. Using Local's timezone conversion
    // handles normal timezone offsets and skips nonexistent/ambiguous DST times.
    for day_offset in 0..=2 {
        let date = now.date_naive() + chrono::Duration::days(day_offset);
        let local_datetime = date.and_time(target_time);
        if let Some(candidate) = Local.from_local_datetime(&local_datetime).single() {
            if candidate > now {
                return Some(candidate.timestamp());
            }
        }
    }
    None
}

fn format_local_timestamp(timestamp: i64) -> String {
    Local
        .timestamp_opt(timestamp, 0)
        .single()
        .map(|datetime| datetime.format("%a, %d %b • %I:%M %p").to_string())
        .unwrap_or_else(|| "Unknown time".to_owned())
}

fn format_countdown(seconds: i64) -> String {
    let total = seconds.max(0);
    let hours = total / 3_600;
    let minutes = (total % 3_600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{:02}h {:02}m {:02}s", hours, minutes, seconds)
    } else {
        format!("{:02}m {:02}s", minutes, seconds)
    }
}

fn spawn_scheduler(shared: Arc<Mutex<SharedState>>, audio_tx: mpsc::Sender<AudioCommand>) {
    thread::Builder::new()
        .name("wakecycle-scheduler".to_owned())
        .spawn(move || loop {
            let now = Local::now().timestamp();
            let tone_to_play = {
                let mut state = shared.lock().unwrap_or_else(|p| p.into_inner());

                if state.enabled && !state.alarm_active {
                    if state.next_alarm_at.is_some_and(|due| now >= due) {
                        state.alarm_active = true;
                        state.next_alarm_at = None;
                        state.next_ring_at = None;
                        state.rings_started = 0;
                        state.status = "Time is up! The alarm will keep repeating until you stop it."
                            .to_owned();
                    }
                }

                let ring_is_due = match state.next_ring_at {
                    Some(due) => now >= due,
                    None => true,
                };
                if state.enabled && state.alarm_active && ring_is_due {
                    let tone = (state.rings_started as usize) % RINGTONE_NAMES.len();
                    state.rings_started += 1;
                    state.current_tone = Some(tone);
                    state.next_ring_at =
                        Some(now + i64::from(state.repeat_minutes.max(1)) * 60);
                    state.status = format!(
                        "Alert #{} played with {}. Waiting {} minute(s) before the next ringtone.",
                        state.rings_started,
                        RINGTONE_NAMES[tone],
                        state.repeat_minutes
                    );
                    Some(tone)
                } else {
                    None
                }
            };

            if let Some(tone) = tone_to_play {
                let _ = audio_tx.send(AudioCommand::PlayTone(tone));
            }

            thread::sleep(Duration::from_millis(250));
        })
        .expect("failed to start alarm scheduler thread");
}

fn spawn_audio_worker(
    receiver: mpsc::Receiver<AudioCommand>,
    shared: Arc<Mutex<SharedState>>,
) {
    thread::Builder::new()
        .name("wakecycle-audio".to_owned())
        .spawn(move || {
            let stream = match OutputStreamBuilder::open_default_stream() {
                Ok(stream) => stream,
                Err(error) => {
                    let mut state = shared.lock().unwrap_or_else(|p| p.into_inner());
                    state.sound_status = format!("Audio unavailable: {}", error);
                    return;
                }
            };

            {
                let mut state = shared.lock().unwrap_or_else(|p| p.into_inner());
                state.sound_status = "Ready".to_owned();
            }

            let mut active_sink: Option<Sink> = None;
            while let Ok(command) = receiver.recv() {
                match command {
                    AudioCommand::PlayTone(index) => {
                        if let Some(sink) = active_sink.take() {
                            sink.stop();
                        }

                        let sink = Sink::connect_new(stream.mixer());
                        sink.set_volume(0.32);
                        let samples = ringtone_samples(index);
                        let source = SamplesBuffer::new(1, SAMPLE_RATE, samples)
                            .repeat_infinite()
                            .take_duration(ALERT_LENGTH);
                        sink.append(source);
                        active_sink = Some(sink);
                    }
                    AudioCommand::Stop => {
                        if let Some(sink) = active_sink.take() {
                            sink.stop();
                        }
                    }
                }
            }
        })
        .expect("failed to start audio worker thread");
}

fn ringtone_samples(index: usize) -> Vec<f32> {
    let melody = MELODIES[index % MELODIES.len()];
    let mut samples = Vec::new();

    for &(frequency, duration_ms) in melody {
        let sample_count = (u64::from(SAMPLE_RATE) * u64::from(duration_ms) / 1_000) as usize;
        let fade_length = (sample_count as f32 * 0.08).max(1.0);

        for sample_index in 0..sample_count {
            let envelope_in = (sample_index as f32 / fade_length).min(1.0);
            let envelope_out = ((sample_count - sample_index) as f32 / fade_length).min(1.0);
            let envelope = envelope_in.min(envelope_out);
            let value = if frequency > 0.0 {
                let time = sample_index as f32 / SAMPLE_RATE as f32;
                (TAU * frequency * time).sin() * 0.22 * envelope
            } else {
                0.0
            };
            samples.push(value);
        }

        // A short gap between notes makes each melody easier to distinguish.
        let silence_samples = (SAMPLE_RATE / 25) as usize;
        samples.resize(samples.len() + silence_samples, 0.0);
    }

    samples
}

fn main() -> eframe::Result {
    let shared = Arc::new(Mutex::new(SharedState::default()));
    let (audio_tx, audio_rx) = mpsc::channel();

    spawn_audio_worker(audio_rx, Arc::clone(&shared));
    spawn_scheduler(Arc::clone(&shared), audio_tx.clone());

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([520.0, 720.0])
            .with_min_inner_size([420.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "WakeCycle — Persistent Alarm",
        native_options,
        Box::new(move |creation_context| {
            creation_context
                .egui_ctx
                .set_visuals(egui::Visuals::dark());
            Ok(Box::new(WakeCycleApp::new(
                Arc::clone(&shared),
                audio_tx.clone(),
            )))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_ringtones_generate_audio_samples() {
        for ringtone_index in 0..RINGTONE_NAMES.len() {
            let samples = ringtone_samples(ringtone_index);
            assert!(!samples.is_empty());
            assert!(samples.iter().all(|sample| sample.is_finite()));
        }
    }

    #[test]
    fn ringtone_indices_wrap_around() {
        assert_eq!(ringtone_samples(0), ringtone_samples(RINGTONE_NAMES.len()));
    }

    #[test]
    fn countdown_never_displays_negative_values() {
        assert_eq!(format_countdown(-10), "00m 00s");
    }
}