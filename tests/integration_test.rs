//! Integration tests for sigmaos-stopwatch CLI.

use std::path::PathBuf;
use std::process::Command;

fn state_file(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("sw-state-{}-{}", std::process::id(), tag))
}

fn run(args: &[&str], state: &PathBuf) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_sigmaos-stopwatch"))
        .args(args)
        .env("SIGMAOS_STOPWATCH_STATE", state)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn fresh_status_is_zero() {
    let st = state_file("fresh");
    let _ = std::fs::remove_file(&st);
    let (ok, out, _) = run(&["status"], &st);
    assert!(ok);
    assert!(out.contains("00:00:00.00"), "{out}");
    assert!(out.contains("stopped"), "{out}");
}

#[test]
fn start_then_status_running() {
    let st = state_file("run1");
    let _ = std::fs::remove_file(&st);
    let (ok, _, _) = run(&["start"], &st);
    assert!(ok);
    let (ok, out, _) = run(&["status"], &st);
    assert!(ok);
    assert!(out.contains("running"), "{out}");
    let (ok, out, _) = run(&["stop"], &st);
    assert!(ok);
    assert!(out.contains("stopped at"), "{out}");
    let _ = std::fs::remove_file(&st);
}

#[test]
fn elapsed_persists_across_invocations() {
    let st = state_file("persist");
    let _ = std::fs::remove_file(&st);
    run(&["start"], &st);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    // status in a *new process* must see ~1.1s elapsed
    let (ok, out, _) = run(&["status", "--json"], &st);
    assert!(ok, "{out}");
    let ms: u64 = out
        .split("\"elapsed_ms\":")
        .nth(1)
        .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    assert!(ms >= 1000, "elapsed_ms={ms} out={out}");
    run(&["stop"], &st);
    let _ = std::fs::remove_file(&st);
}

#[test]
fn laps_record_and_report() {
    let st = state_file("laps");
    let _ = std::fs::remove_file(&st);
    run(&["start"], &st);
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (ok, out, _) = run(&["lap"], &st);
    assert!(ok, "{out}");
    assert!(out.contains("lap 1"), "{out}");
    std::thread::sleep(std::time::Duration::from_millis(300));
    run(&["lap"], &st);
    let (ok, out, _) = run(&["laps"], &st);
    assert!(ok);
    assert!(out.contains("1."), "{out}");
    assert!(out.contains("2."), "{out}");
    run(&["stop"], &st);
    let _ = std::fs::remove_file(&st);
}

#[test]
fn laps_json_has_best_worst() {
    let st = state_file("lapsjson");
    let _ = std::fs::remove_file(&st);
    run(&["start"], &st);
    std::thread::sleep(std::time::Duration::from_millis(200));
    run(&["lap"], &st);
    std::thread::sleep(std::time::Duration::from_millis(400));
    run(&["lap"], &st);
    run(&["stop"], &st);
    let (ok, out, _) = run(&["laps", "--json"], &st);
    assert!(ok);
    assert!(out.contains("\"laps\":["), "{out}");
    assert!(out.contains("best_ms"), "{out}");
    assert!(out.contains("worst_ms"), "{out}");
    let _ = std::fs::remove_file(&st);
}

#[test]
fn reset_clears() {
    let st = state_file("reset");
    let _ = std::fs::remove_file(&st);
    run(&["start"], &st);
    std::thread::sleep(std::time::Duration::from_millis(200));
    run(&["lap"], &st);
    let (ok, _, _) = run(&["reset"], &st);
    assert!(ok);
    let (ok, out, _) = run(&["status"], &st);
    assert!(ok);
    assert!(out.contains("00:00:00.00"), "{out}");
    let (ok, out, _) = run(&["laps"], &st);
    assert!(ok);
    assert!(out.contains("no laps"), "{out}");
    let _ = std::fs::remove_file(&st);
}

#[test]
fn toggle_roundtrip() {
    let st = state_file("toggle");
    let _ = std::fs::remove_file(&st);
    let (ok, out, _) = run(&["toggle"], &st);
    assert!(ok);
    assert!(out.contains("started"), "{out}");
    let (ok, out, _) = run(&["toggle"], &st);
    assert!(ok);
    assert!(out.contains("stopped"), "{out}");
    let _ = std::fs::remove_file(&st);
}

#[test]
fn unknown_command_errors() {
    let st = state_file("bad");
    let (ok, _, err) = run(&["teleport"], &st);
    assert!(!ok);
    assert!(err.contains("unknown command"));
}
