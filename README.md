# rust-music-player

A terminal-based (TUI) music player written in Rust. Inspired by the look of [ncspot](https://github.com/hrkfdn/ncspot).

## Dependencies

- **[ratatui](https://github.com/ratatui-org/ratatui)** + **[crossterm](https://github.com/crossterm-rs/crossterm)** — terminal UI rendering and input handling
- **[libmpv2](https://github.com/gitglobo/libmpv2-rs)** — audio playback 
- **[rusqlite](https://github.com/rusqlite/rusqlite)** (bundled SQLite) — local library/database storage
- **[slotmap](https://github.com/orlp/slotmap)** — efficient in-memory data structures for library entries
- **log** / **env_logger** — logging
- **thiserror** — error handling

## Requirements

- Rust (2024 edition)
- `mpv` shared library available on your system
  - On Windows, place `libmpv-2.dll` and `mpv.lib` in a `lib/` folder next to the project (see `build.rs`)

## Building

```bash
git clone https://github.com/sunflower-dreams-123/friendly-music-player.git
cd friendly-music-player
cargo build
```

## Running

```bash
cargo run
```

## Status

This project is under development so no releases

## License

MIT
