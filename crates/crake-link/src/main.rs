#![forbid(unsafe_code)]
//! `crake-link --device tun0` or `crake-link --source 172.20.104.252`:
//! serves Crake over its standard input and output until Crake ends the
//! link. Run by Crake (`docker run -i …`, `ssh -T …`), not by hand.

use std::process::ExitCode;

use crake_proto::link::{Device, Via};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let via = match via(std::env::args().skip(1)) {
        Ok(via) => via,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::FAILURE;
        }
    };
    if !cfg!(target_os = "linux") {
        eprintln!("crake-link runs inside Linux: a container or a virtual machine.");
        return ExitCode::FAILURE;
    }
    let io = tokio::io::join(tokio::io::stdin(), tokio::io::stdout());
    let hello = crake_link::hello::discover(via);
    match crake_link::serve(io, hello, crake_link::NO_ANSWER_AFTER).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// How to keep to the VPN, from the command line.
fn via(mut args: impl Iterator<Item = String>) -> Result<Via, String> {
    const USAGE: &str =
        "Say how to keep to the VPN: --device <its device> or --source <its address>.";
    let (Some(how), Some(what), None) = (args.next(), args.next(), args.next()) else {
        return Err(USAGE.into());
    };
    match how.as_str() {
        // practices-allow types: the command line's own words, read into Via here only
        "--device" => Ok(Via::Device { name: Device(what) }),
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

    #[test]
    fn a_device_or_an_address() {
        assert_eq!(
            via(args(&["--device", "tun0"])),
            Ok(Via::Device {
                name: Device("tun0".into())
            })
        );
        assert_eq!(
            via(args(&["--source", "172.20.104.252"])),
            Ok(Via::Source {
                address: "172.20.104.252".parse().unwrap()
            })
        );
    }

    #[test]
    fn anything_else_is_said_so() {
        assert_eq!(
            via(args(&["--source", "nowhere"])),
            Err("nowhere isn't an address.".into())
        );
        for wrong in [
            &[][..],
            &["--device"],
            &["--port", "1"],
            &["--device", "a", "b"],
        ] {
            assert_eq!(
                via(args(wrong)),
                Err(
                    "Say how to keep to the VPN: --device <its device> or --source <its address>."
                        .into()
                )
            );
        }
    }
}
