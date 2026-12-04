//! openconnect's output: each line to the journal, the last kept to
//! explain a failure, and what it says of how packets travel (moved out of
//! tunnels.rs on 2026-12-04, when that file reached its size).

use super::super::chatter::Chatter;
use super::*;

pub(in crate::manager) fn forward_output(child: &mut Child, output: Output) {
    if let Some(out) = child.stdout.take() {
        tokio::spawn(pump(BufReader::new(out), output.clone()));
    }
    if let Some(err) = child.stderr.take() {
        tokio::spawn(pump(BufReader::new(err), output));
    }
}

/// Windows: cscript.exe, which runs the hook's script, greets each time.
fn script_host_banner(line: &str) -> bool {
    line.starts_with("Microsoft (R) Windows Script Host")
        || line.starts_with("Copyright (C) Microsoft Corporation")
}

async fn pump<R: tokio::io::AsyncRead + Unpin>(r: BufReader<R>, o: Output) {
    let mut lines = r.lines();
    let mut chatter = Chatter::default();
    // Once UDP has worked here, a later hiccup isn't a blocked network.
    let mut udp_worked = false;
    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() || script_host_banner(&line) {
            continue;
        }
        for line in chatter.pass(line) {
            heard(line, &o, &mut udp_worked);
        }
    }
    if let Some(line) = chatter.rest() {
        heard(line, &o, &mut udp_worked);
    }
}

/// One line of openconnect's.
fn heard(line: String, o: &Output, udp_worked: &mut bool) {
    tracing::info!(target: "openconnect", tunnel = %o.tunnel, "{line}");
    let worked = crate::networks::udp_worked(&line);
    *udp_worked |= worked;
    let failed = crate::networks::udp_failed(&line);
    if !*udp_worked && failed {
        let _ = o.udp_failed.send(());
    }
    // How packets travel now, for tunnel detail.
    let now = if worked {
        Some(if line.starts_with("ESP") {
            "ESP"
        } else {
            "DTLS"
        })
    } else if failed || line.contains("using HTTPS instead") {
        Some("TLS")
    } else {
        None
    };
    if let Some(how) = now {
        o.transport
            .lock()
            .unwrap()
            .insert(o.tunnel.clone(), how.to_owned());
    }
    *o.last.lock().unwrap() = line;
}
