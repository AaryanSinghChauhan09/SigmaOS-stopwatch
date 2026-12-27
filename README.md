# SigmaOS-stopwatch

Stopwatch for SigmaOS — start/stop/lap/reset with centisecond
precision, persisted state, and JSON output. Inspired by GNOME
Clocks' stopwatch; clean-room Rust, zero dependencies.

## Features

- `start` / `stop` / `toggle` — running state persists across CLI
  invocations via a state file (`$SIGMAOS_STOPWATCH_STATE` or XDG
  state dir)
- `lap` — cumulative marks; per-lap deltas derived at display
- `laps` — numbered table with `← best`/`← worst` markers, `--json`
- `status [--json]` — `▶/■` indicator, `HH:MM:SS.cc` elapsed
- `run` — live 100 ms display; reloads state each tick so `stop`/
  `lap`/`reset` from another terminal take effect and exit the loop
- Millisecond-precision persistence (no sub-second loss on save)
- Clock-rollback safe (`duration_since` saturates to zero)

## Usage

```sh
sigmaos-stopwatch start
sigmaos-stopwatch lap        # mark a lap
sigmaos-stopwatch status --json
sigmaos-stopwatch laps
sigmaos-stopwatch run        # live display until stopped elsewhere
sigmaos-stopwatch stop
```

## Known limitations

- Single state file, no locking (one writer at a time)
- `run` exits when state reads stopped — it doesn't capture SIGINT
  itself (Ctrl-C just kills it; state stays running)
- No alarm/notification at a target time

## Development

```sh
cargo build && cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --check
```

MSRV: Rust 1.75. `#![forbid(unsafe_code)]`.
