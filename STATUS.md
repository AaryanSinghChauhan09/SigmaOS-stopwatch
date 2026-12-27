# STATUS — SigmaOS-stopwatch

**Maturity:** Beta
**Language:** Rust (zero external dependencies)

## Implemented

- `Stopwatch` engine: `start`/`stop`/`toggle`/`lap`/`reset`/
  `elapsed`/`is_running`; cumulative lap marks → derived deltas,
  `best_lap`/`worst_lap`, `lap_deltas`
- `to_fields`/`from_fields` persistence: millisecond elapsed +
  save-epoch + running flag → running clock **resumes correctly**
  across processes (elapsed(now) = saved_ms + now − saved_epoch)
- `fmt_hms_cs`/`fmt_ms_cs` centisecond formatters, `epoch_secs`
- CLI: `start`/`stop`/`toggle`/`lap`/`reset`/`status`/`laps`/`run`;
  `--json` on status/lap/laps; `$SIGMAOS_STOPWATCH_STATE` override
- `run` reloads state each 100 ms tick — live control from other
  terminals, exits when stopped
- 18 tests (10 unit + 8 CLI incl. cross-process persistence and
  lap tables), clippy `-D warnings` clean, fmt clean
- Live-verified: start→lap→lap→laps→status(json)→stop cycle with
  correct deltas and state file contents

## Known limitations

- No file locking; Ctrl-C during `run` leaves clock running
  (by design — state is the source of truth)
- Lap marks at millisecond granularity

## Test evidence

`cargo test` — 18 passed.

## Next milestones

- SIGINT handling in `run`, optional sound/haptic on lap
- Export laps CSV, multiple named stopwatches
