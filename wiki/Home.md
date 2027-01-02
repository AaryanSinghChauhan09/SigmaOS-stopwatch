# SigmaOS-stopwatch

Stopwatch — start/stop/lap/reset with persisted state and JSON output

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-stopwatch`, `stopwatch`
- **Depends on:** none declared
- **Test evidence:** `18 tests (10 unit + 8 CLI); live-verified cross-process persistence + laps; clippy -D warnings clean`
- **Next milestone:** SIGINT handling in run, lap CSV export, named stopwatches

## Overview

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

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-stopwatch)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
