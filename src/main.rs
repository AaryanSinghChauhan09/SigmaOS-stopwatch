#![forbid(unsafe_code)]

//! sigmaos-stopwatch — stopwatch CLI.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

use sigmaos_stopwatch_lib as sw;

fn usage() -> &'static str {
    "sigmaos-stopwatch — stopwatch with laps\n\
     \n\
     USAGE:\n  \
       sigmaos-stopwatch start | stop | toggle\n  \
       sigmaos-stopwatch lap [--json]\n  \
       sigmaos-stopwatch reset\n  \
       sigmaos-stopwatch status [--json]     (elapsed + state)\n  \
       sigmaos-stopwatch laps [--json]       (lap table, best/worst)\n  \
       sigmaos-stopwatch run                 (live display until Ctrl-C)\n\
     State persists in $SIGMAOS_STOPWATCH_STATE or XDG state dir,\n  \
     so a running clock survives across invocations.\n"
}

fn state_path() -> PathBuf {
    if let Ok(p) = std::env::var("SIGMAOS_STOPWATCH_STATE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".local/state")
        });
    base.join("sigmaos-stopwatch/state.txt")
}

fn now() -> SystemTime {
    SystemTime::now()
}

fn save(s: &sw::Stopwatch) -> Result<(), String> {
    let p = state_path();
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let t = now();
    let (running, elapsed, saved, marks) = s.to_fields(t);
    let laps = marks
        .iter()
        .map(|m| m.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let text = format!(
        "running={}\nelapsed={}\nsaved_epoch={}\nlaps={}\n",
        running as u8, elapsed, saved, laps
    );
    std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
}

fn load() -> Result<sw::Stopwatch, String> {
    let p = state_path();
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(sw::Stopwatch::new()),
        Err(e) => return Err(format!("{}: {e}", p.display())),
    };
    let mut kv = std::collections::HashMap::new();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            kv.insert(k.to_string(), v.to_string());
        }
    }
    let get = |k: &str| -> Result<u64, String> {
        kv.get(k)
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| format!("corrupt state file: missing {k}"))
    };
    let marks: Vec<u64> = kv
        .get("laps")
        .map(|s| {
            if s.is_empty() {
                Vec::new()
            } else {
                s.split(',').filter_map(|x| x.parse().ok()).collect()
            }
        })
        .unwrap_or_default();
    let running = get("running")? == 1;
    Ok(sw::Stopwatch::from_fields(
        running,
        get("elapsed")?,
        get("saved_epoch")?,
        &marks,
    ))
}

fn elapsed_json(s: &sw::Stopwatch, t: SystemTime) -> String {
    let e = s.elapsed(t);
    format!(
        "{{\"running\":{},\"elapsed_ms\":{},\"laps\":{}}}",
        s.is_running() as u8,
        e.as_millis(),
        s.lap_count()
    )
}

fn run() -> Result<ExitCode, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return Err(format!("missing command\n{}", usage()));
    };
    if cmd == "-h" || cmd == "--help" {
        print!("{}", usage());
        return Ok(ExitCode::SUCCESS);
    }
    let json = args.iter().any(|a| a == "--json");

    match cmd.as_str() {
        "start" => {
            let mut s = load()?;
            s.start(now());
            save(&s)?;
            println!("started");
        }
        "stop" => {
            let mut s = load()?;
            let e = s.stop(now());
            save(&s)?;
            println!("stopped at {}", sw::fmt_hms_cs(e));
        }
        "toggle" => {
            let mut s = load()?;
            let running = s.toggle(now());
            save(&s)?;
            println!("{}", if running { "started" } else { "stopped" });
        }
        "lap" => {
            let mut s = load()?;
            let d = s.lap(now());
            save(&s)?;
            if json {
                println!(
                    "{{\"lap\":{},\"delta_ms\":{},\"total_ms\":{}}}",
                    s.lap_count(),
                    d.as_millis(),
                    s.elapsed(now()).as_millis()
                );
            } else {
                println!(
                    "lap {}: {} (total {})",
                    s.lap_count(),
                    sw::fmt_ms_cs(d),
                    sw::fmt_hms_cs(s.elapsed(now()))
                );
            }
        }
        "reset" => {
            let s = sw::Stopwatch::new();
            save(&s)?;
            println!("reset");
        }
        "status" => {
            let s = load()?;
            let t = now();
            if json {
                println!("{}", elapsed_json(&s, t));
            } else {
                println!(
                    "{} {}  ({})",
                    if s.is_running() { "▶" } else { "■" },
                    sw::fmt_hms_cs(s.elapsed(t)),
                    if s.is_running() { "running" } else { "stopped" }
                );
            }
        }
        "laps" => {
            let s = load()?;
            let deltas = s.lap_deltas();
            if json {
                let arr: Vec<String> = deltas
                    .iter()
                    .map(|d| format!("{}", d.as_millis()))
                    .collect();
                println!(
                    "{{\"laps\":[{}],\"best_ms\":{},\"worst_ms\":{}}}",
                    arr.join(","),
                    s.best_lap().map(|d| d.as_millis()).unwrap_or(0),
                    s.worst_lap().map(|d| d.as_millis()).unwrap_or(0)
                );
            } else if deltas.is_empty() {
                println!("no laps");
            } else {
                for (i, d) in deltas.iter().enumerate() {
                    let mark = if s.best_lap() == Some(*d) {
                        " ← best"
                    } else if s.worst_lap() == Some(*d) {
                        " ← worst"
                    } else {
                        ""
                    };
                    println!("{:>3}. {:>10}{}", i + 1, sw::fmt_ms_cs(*d), mark);
                }
            }
        }
        "run" => {
            let mut s = load()?;
            s.start(now());
            save(&s)?;
            loop {
                let t = now();
                print!(
                    "\r{} {}   ",
                    if s.is_running() { "▶" } else { "■" },
                    sw::fmt_hms_cs(s.elapsed(t))
                );
                std::io::stdout().flush().ok();
                std::thread::sleep(Duration::from_millis(100));
                // Reload state each tick so `stop`/`lap`/`reset` from
                // another process take effect live; exit when the
                // reloaded state is no longer running.
                match load() {
                    Ok(fresh) => {
                        if !fresh.is_running() {
                            println!();
                            return Ok(ExitCode::SUCCESS);
                        }
                        s = fresh;
                    }
                    Err(_) => break,
                }
            }
            println!();
        }
        other => return Err(format!("unknown command: {other}\n{}", usage())),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("sigmaos-stopwatch: {e}");
            ExitCode::from(2)
        }
    }
}
