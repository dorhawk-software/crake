//! A craked that's killed leaves its openconnect running; the next one
//! ends it (issue #34). This test's own program plays the first craked, in
//! a process of its own, and is killed.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use crake_proto::TunnelState;
use craked::hook_server;
use craked::manager::Manager;
use tokio::process::Command;

#[path = "common/manager.rs"]
mod manager;
#[path = "common/script.rs"]
mod script;
use manager::{setup, wait_for};

/// Set for the process that plays the craked to be killed: its folder.
const PLAY: &str = "CRAKE_TEST_KILLED_CRAKED";
const WAIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(50);

/// Writes down its id once up, and that it logged off when asked to end.
const FAKE: &str = r#"#!/bin/sh
TUNDEV=crake-acme; [ "$(uname)" = Darwin ] && TUNDEV=utun9
export TUNDEV INTERNAL_IP4_ADDRESS=10.40.1.7 INTERNAL_IP4_NETMASK=255.255.255.0
trap 'echo off >> "$CRAKE_TEST_CALLS"; exit 0' TERM
reason=connect "$CRAKE_TEST_HOOK" || exit 1
echo $$ > "$CRAKE_TEST_CALLS.new"; mv "$CRAKE_TEST_CALLS.new" "$CRAKE_TEST_CALLS"
while :; do sleep 0.1; done
"#;

/// The craked to be killed: only when `PLAY` says so.
#[tokio::test]
async fn plays_the_craked_that_is_killed() {
    let Some(dir) = std::env::var_os(PLAY).map(PathBuf::from) else {
        return;
    };
    let cfg = setup(&dir, FAKE);
    let socket = cfg.hook_socket.clone();
    let mgr = Manager::new(cfg).unwrap();
    let _srv = hook_server::serve(mgr.clone(), &socket).unwrap();
    mgr.connect("acme").unwrap();
    wait_for(&mgr, "acme", TunnelState::Connected).await;
    tokio::time::sleep(WAIT * 2).await;
}

async fn said(calls: &Path, enough: usize) -> String {
    let deadline = tokio::time::Instant::now() + WAIT;
    loop {
        let text = std::fs::read_to_string(calls).unwrap_or_default();
        if text.lines().count() >= enough {
            return text;
        }
        assert!(tokio::time::Instant::now() < deadline, "only {text:?}");
        tokio::time::sleep(POLL).await;
    }
}

#[tokio::test]
async fn the_next_craked_ends_what_a_killed_one_left() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "plays_the_craked_that_is_killed"])
        .env(PLAY, dir.path())
        .stdout(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let calls = dir.path().join("calls");
    let pid = said(&calls, 1).await;
    first.kill().await.unwrap();
    // Nothing ended it with its craked, or this would show nothing.
    tokio::time::sleep(POLL * 10).await;
    assert!(runs(pid.trim()).await, "openconnect ended by itself");

    let mgr = Manager::new(setup(dir.path(), FAKE)).unwrap();
    mgr.init().await.unwrap();
    let text = said(&calls, 2).await;
    assert!(text.ends_with("off\n"), "logged off: {text:?}");
    assert!(!runs(pid.trim()).await);
}

async fn runs(pid: &str) -> bool {
    let mut ps = Command::new("ps");
    let out = ps.args(["-o", "stat=", "-p", pid]).output().await.unwrap();
    let stat = String::from_utf8_lossy(&out.stdout);
    !stat.trim().is_empty() && !stat.contains('Z')
}
