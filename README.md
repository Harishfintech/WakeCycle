# WakeCycle ⏰

**A persistent desktop alarm written in Rust.** Set a time, minimize the app, and let WakeCycle keep trying to wake you up with a different ringtone every few minutes until you press **Stop**.

![Rust](https://img.shields.io/badge/made%20with-Rust-orange?logo=rust)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)

## Features

- **Simple alarm setup** — enter a local time in 24-hour `HH:MM` format.
- **Persistent ringing cycle** — the first alert starts at the scheduled time. If it is not stopped, another alert plays after the selected interval (5 minutes by default).
- **Five rotating ringtones** — Aurora, Pulse, Sunrise, Orbit and Spark are synthesized by the app; no ringtone downloads are needed.
- **Custom repeat interval** — choose 1, 3, 5, 10 or 15 minutes.
- **Stop means stop** — pressing **STOP ALARM** immediately stops playback and disarms the alarm.
- **Background scheduler** — the scheduler runs on its own Rust thread, so minimizing the window does not stop the alarm.
- **No account or network needed** — alarm scheduling and sound generation happen locally.

## How it behaves

1. Set an alarm time and press **Set alarm**.
2. WakeCycle shows the next scheduled time and a countdown.
3. At the scheduled time, one of the five synthesized ringtones plays for about 18 seconds.
4. If you have not pressed **STOP ALARM**, the next ringtone plays after the repeat interval. The ringtone changes on every alert and cycles through all five sounds.
5. This continues until you open/restore the app and press **STOP ALARM**.

The alarm is a **one-shot alarm**. Once stopped, set a new time to arm it again.

## Getting started

### Requirements

- Rust stable toolchain (Cargo is included).
- A working audio output device.
- On Linux, the ALSA development package is required by the audio backend. On Debian/Ubuntu:

  ```bash
  sudo apt update
  sudo apt install build-essential pkg-config libasound2-dev
  ```

### Run from source

```bash
git clone https://github.com/Harishfintech/WakeCycle.git
cd WakeCycle
cargo run --release
```

### Run the tests

```bash
cargo test
```

### Build a release executable

```bash
cargo build --release
```

The executable is written to `target/release/` (`wakecycle.exe` on Windows).

## Important reliability note

WakeCycle is a desktop application, not a firmware-level or operating-system alarm service. **Keep the app running and keep the computer awake.** Minimizing the window is fine because the scheduler runs on a background thread. Closing the app, logging out, shutting down, or suspending/sleeping the computer can prevent an alarm from firing. For a guaranteed wake-from-sleep alarm, the project would need OS-specific power-management and background-service integration.

## Project structure

```text
wakecycle/
├── .github/
│   └── workflows/
│       └── ci.yml
├── src/
│   └── main.rs
├── .gitignore
├── Cargo.toml
├── CONTRIBUTING.md
├── LICENSE
└── README.md
```

## Tech stack

| Part | Technology |
|---|---|
| Language | Rust 2021 |
| Desktop UI | [egui / eframe](https://github.com/emilk/egui) |
| Audio | [rodio](https://github.com/RustAudio/rodio) |
| Local time | [chrono](https://github.com/chronotope/chrono) |
| Background scheduling | Rust threads + standard-library channels |

## Roadmap ideas

- [ ] Multiple named alarms and weekday recurrence
- [ ] Custom audio-file imports
- [ ] System-tray controls and launch-on-login
- [ ] OS-specific wake-from-sleep integration
- [ ] Persist alarm settings between launches

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow.

## License

Released under the [MIT License](LICENSE).
