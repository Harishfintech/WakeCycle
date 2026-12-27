# Contributing

Thanks for taking an interest in WakeCycle!

## Development setup

1. Install the stable Rust toolchain with `rustup`.
2. Install the platform audio development dependencies. On Debian/Ubuntu, run `sudo apt install build-essential pkg-config libasound2-dev`.
3. Clone the repository and run `cargo check`.

## Before opening a pull request

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

Please keep changes focused, document user-visible behavior, and avoid bundling copyrighted ringtone audio. New built-in ringtones should be original or clearly licensed for redistribution.

For bug reports, include your operating system, Rust version (`rustc --version`), the steps to reproduce, and any terminal output. Do not include private information.
