# Developing umbr

## What you need

- Rust with the `stable-x86_64-pc-windows-gnu` toolchain (`rust-toolchain.toml` selects it).
- Git on your `PATH`.
- For the desktop app: `cargo install tauri-cli`, and the WebView2 runtime.
- For checking models: Node and Java 17 or newer.

## Build and test

```powershell
cd rust
cargo build --release
cargo test --release --workspace
```

The library `umbr-repomap` is also built and tested on Linux and macOS in CI.

## Layout

| Path | Contents |
|---|---|
| `rust/src` | the terminal app |
| `rust/crates/umbr-repomap` | maps, architecture pages, rules and models |
| `rust/plugin` | the Claude Code plugin that umbr loads |
| `gui` | the desktop app (Tauri) |
| `docs/architecture` | pages and process diagrams that umbr keeps about itself |
