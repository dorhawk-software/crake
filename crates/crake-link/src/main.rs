#![forbid(unsafe_code)]
//! `crake-link --device tun0`, `crake-link --source 172.20.104.252` or
//! `crake-link --source auto` (the address this machine's default route
//! leaves from, as a VPN that makes no device of its own leaves it there:
//! FortiClient in a VM): serves Crake over its standard input and output
//! until Crake ends the link. Run by Crake (`docker run -i …`, `ssh -T …`),
//! not by hand. For a client's browser sign-in it also stands in for
//! `xdg-open`, lists the client's listeners (`--listening`) and carries a
//! connection to one (`--carry <port>`): `crake_link::sign_in`.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::process::ExitCode;

use crake_link::sign_in::{self, Port};
use crake_proto::link::{Device, Via};

/// What this run of the helper does.
#[derive(Debug, PartialEq, Eq)]
enum Mode {
    /// Serve Crake's link, keeping to the VPN this way.
    Serve(Via),
    /// Stand in for the client's browser: pass this page on.
    Open(String),
    /// Say the ports listening on 127.0.0.1.
    Listening,
    /// Carry one connection to 127.0.0.1 at this port.
    Carry(Port),
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_default();
    let done = match mode(&program, args, default_source) {
        Ok(Mode::Serve(via)) => serve(via).await,
        Ok(Mode::Open(address)) => std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/tty")
            .map_err(|e| format!("Crake didn\u{2019}t start this sign-in: no terminal ({e})."))
            .and_then(|mut terminal| sign_in::open(&address, &mut terminal)),
        Ok(Mode::Listening) => std::fs::read_to_string("/proc/net/tcp")
            .map(|text| {
                for Port(port) in sign_in::listening(&text) {
                    println!("{port}");
                }
            })
            .map_err(|e| e.to_string()),
        Ok(Mode::Carry(port)) => {
            let io = tokio::io::join(tokio::io::stdin(), tokio::io::stdout());
            sign_in::carry(port, io).await.map_err(|e| e.to_string())
        }
        Err(why) => Err(why),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// What to do, from the name it was run by and its arguments.
fn mode(
    // practices-allow types: the name the helper was run by, as the system gives it
    program: &str,
    mut args: impl Iterator<Item = String>,
    default_source: impl FnOnce() -> Option<IpAddr>,
) -> Result<Mode, String> {
    if std::path::Path::new(program).file_name() == Some(sign_in::AS_BROWSER.as_ref()) {
        return args
            .next()
            .map(Mode::Open)
            .ok_or_else(|| "Say which page to open.".to_owned());
    }
    let mut args = args.peekable();
    match args.peek().map(String::as_str) {
        // practices-allow types: the command line's own words, read into Mode here only
        Some("--listening") => Ok(Mode::Listening),
        // practices-allow types: the command line's own words, read into Mode here only
        Some("--carry") => args
            .nth(1)
            .and_then(|port| port.parse().ok())
            .map(|port| Mode::Carry(Port(port)))
            .ok_or_else(|| "Say which port to carry to.".to_owned()),
        _ => via(args, default_source).map(Mode::Serve),
    }
}

/// Serves Crake's link over standard input and output.
async fn serve(via: Via) -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("crake-link runs inside Linux: a container or a virtual machine.".into());
    }
    let io = tokio::io::join(tokio::io::stdin(), tokio::io::stdout());
    let vpn = crake_link::hello::watching(via.clone());
    let hello = crake_link::hello::hello(via);
    crake_link::serve(io, hello, vpn, crake_link::NO_ANSWER_AFTER)
        .await
        .map_err(|e| e.to_string())
}

/// The address this machine's default route leaves from: a UDP socket
/// "connected" to a documentation address (nothing is sent) says which
/// one the kernel would use.
fn default_source() -> Option<IpAddr> {
    // literal: TEST-NET-1's first address (RFC 5737), never anyone's
    let somewhere = SocketAddr::from((Ipv4Addr::new(192, 0, 2, 1), 9));
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect(somewhere).ok()?;
    socket.local_addr().ok().map(|a| a.ip())
}

/// How to keep to the VPN, from the command line; `auto` is
/// `default_source`'s.
fn via(
    mut args: impl Iterator<Item = String>,
    default_source: impl FnOnce() -> Option<IpAddr>,
) -> Result<Via, String> {
    const USAGE: &str = "Say how to keep to the VPN: --device <its device>, or --source \
                         <its address> or auto.";
    let (Some(how), Some(what), None) = (args.next(), args.next(), args.next()) else {
        return Err(USAGE.into());
    };
    match how.as_str() {
        // practices-allow types: the command line's own words, read into Via here only
        "--device" => Ok(Via::Device { name: Device(what) }),
        // practices-allow types: the command line's own words, read into Via here only
        "--source" if what == "auto" => default_source()
            .map(|address| Via::Source { address })
            .ok_or_else(|| "This machine has no default route to keep to.".to_owned()),
        // practices-allow types: the command line's own words, read into Via here only
        "--source" => what
            .parse()
            .map(|address| Via::Source { address })
            .map_err(|_| format!("{what} isn't an address.")),
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // practices-allow types: a command line is a list of words
    fn args(words: &[&str]) -> impl Iterator<Item = String> {
        words
            .iter()
            .map(|w| (*w).to_owned())
            .collect::<Vec<_>>()
            .into_iter()
    }

    fn none() -> Option<IpAddr> {
        None
    }

    #[test]
    fn auto_is_where_the_default_route_leaves_from() {
        let found = || Some("172.20.104.252".parse().unwrap());
        assert_eq!(
            via(args(&["--source", "auto"]), found),
            Ok(Via::Source {
                address: "172.20.104.252".parse().unwrap()
            })
        );
        assert_eq!(
            via(args(&["--source", "auto"]), none),
            Err("This machine has no default route to keep to.".into())
        );
    }

    #[test]
    fn the_default_route_s_address_is_one_of_this_machine_s() {
        // None where there is no default route (a container with no
        // network); else an address sockets here can bind to.
        if let Some(address) = default_source() {
            assert!(!address.is_unspecified());
            UdpSocket::bind((address, 0)).unwrap();
        }
    }

    #[test]
    fn a_device_or_an_address() {
        assert_eq!(
            via(args(&["--device", "tun0"]), none),
            Ok(Via::Device {
                name: Device("tun0".into())
            })
        );
        assert_eq!(
            via(args(&["--source", "172.20.104.252"]), none),
            Ok(Via::Source {
                address: "172.20.104.252".parse().unwrap()
            })
        );
    }

    #[test]
    fn named_xdg_open_it_stands_in_for_the_browser() {
        assert_eq!(
            mode(
                "/tmp/crake-sign-in/xdg-open",
                args(&["https://login.nordbank.example/"]),
                none
            ),
            Ok(Mode::Open("https://login.nordbank.example/".into()))
        );
        assert_eq!(
            mode("xdg-open", args(&[]), none),
            Err("Say which page to open.".into())
        );
    }

    #[test]
    fn it_lists_listeners_carries_one_or_serves_the_link() {
        let helper = "/crake-link";
        assert_eq!(
            mode(helper, args(&["--listening"]), none),
            Ok(Mode::Listening)
        );
        assert_eq!(
            mode(helper, args(&["--carry", "29786"]), none),
            Ok(Mode::Carry(Port(29786)))
        );
        assert_eq!(
            mode(helper, args(&["--carry", "a"]), none),
            Err("Say which port to carry to.".into())
        );
        assert_eq!(
            mode(helper, args(&["--device", "tun0"]), none),
            Ok(Mode::Serve(Via::Device {
                name: Device("tun0".into())
            }))
        );
    }

    #[test]
    fn anything_else_is_said_so() {
        assert_eq!(
            via(args(&["--source", "nowhere"]), none),
            Err("nowhere isn't an address.".into())
        );
        for wrong in [
            &[][..],
            &["--device"],
            &["--port", "1"],
            &["--device", "a", "b"],
        ] {
            assert_eq!(
                via(args(wrong), none),
                Err(
                    "Say how to keep to the VPN: --device <its device>, or --source <its \
                     address> or auto."
                        .into()
                )
            );
        }
    }
}
