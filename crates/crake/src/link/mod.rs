//! A tunnel through another machine, the app's side
//! (docs/engineering/another-machine.md). craked can't run docker (its
//! service keeps it from Docker's socket), so the app starts the helper,
//! as the person, and hands craked one end of the helper's stdin and
//! stdout (`OpenLink`); craked reads and writes it itself.

#[cfg(unix)]
mod image;
#[cfg(unix)]
mod start;
#[cfg(unix)]
mod tar;
#[cfg(unix)]
pub use start::{off, on};

/// Windows: its loopback port can't carry the stream to craked (slice 6
/// of docs/engineering/another-machine.md); switching on says so.
#[cfg(not(unix))]
pub fn on(_: &crate::client::Tunnel, cx: &mut gpui_kit::App) {
    let model = cx.global::<crate::Shell>().model.clone();
    model.update(cx, |m, cx| {
        m.failed = Some((
            "Tunnels through another machine aren\u{2019}t built for this system yet.".into(),
            std::time::Instant::now(),
        ));
        cx.notify();
    });
}

/// Windows: no helper was started, so none is stopped.
#[cfg(not(unix))]
pub fn off(_: &str, _: &mut gpui_kit::App) {}

#[cfg(unix)]
#[cfg(unix)]
use crake_proto::link::Device;

/// The prefix of a link tunnel's gateway that names a container.
const CONTAINER: &str = "container:";
/// The VPN's device inside when the gateway names none: openconnect's and
/// OpenVPN's first.
const FIRST_TUN: &str = "tun0";

#[cfg(unix)]
/// Where a link tunnel's helper runs, as its gateway names it.
#[derive(Debug, PartialEq, Eq)]
pub enum Place {
    /// Beside the VPN client's container `name`, in its network, keeping
    /// to the VPN's `device` there (`container:<name>[/<device>]`).
    Container { name: String, device: Device },
}

#[cfg(unix)]
impl Place {
    /// The place `gateway` names, or why it names none.
    // practices-allow types: the tunnel's gateway as craked's API carries it
    pub fn read(gateway: &str) -> Result<Self, String> {
        let (name, device) = gateway
            .strip_prefix(CONTAINER)
            .map(|rest| rest.split_once('/').unwrap_or((rest, FIRST_TUN)))
            .unwrap_or_default();
        (!name.is_empty() && !device.is_empty())
            .then(|| Self::Container {
                name: name.to_owned(),
                device: Device(device.to_owned()),
            })
            .ok_or_else(|| {
                format!(
                    "Crake doesn\u{2019}t know where \u{201c}{gateway}\u{201d} is: a tunnel \
                     through another machine names a container (container:<name>, \
                     or container:<name>/<its VPN device> when that isn\u{2019}t tun0)."
                )
            })
    }
}

#[cfg(unix)]
/// The helper's image: one per version of Crake, so both ends agree.
pub fn image() -> String {
    format!("crake-link:{}", env!("CARGO_PKG_VERSION"))
}

#[cfg(unix)]
/// The helper's container: in the client's network and nothing more (no
/// capabilities, not root, nothing written, no new privileges), removed
/// when it ends, keeping to the VPN's device; its stdin and stdout are
/// the link.
pub fn docker_args(
    // practices-allow types: a tunnel's name, as craked names it
    tunnel: &str,
    place: &Place,
    // practices-allow types: an image reference, as docker takes it
    image: &str,
    // practices-allow types: a command line, as a process takes it
) -> Vec<String> {
    let Place::Container { name, device } = place;
    [
        "run",
        "-i",
        "--rm",
        "--name",
        &format!("crake-link-{tunnel}"),
        "--network",
        &format!("container:{name}"),
        "--cap-drop",
        "ALL",
        "--user",
        "65534:65534",
        "--read-only",
        "--security-opt",
        "no-new-privileges",
        image,
        "--device",
        &device.0,
    ]
    .map(str::to_owned)
    .to_vec()
}

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_is_named_after_container_colon() {
        assert_eq!(
            Place::read("container:acme-vpn"),
            Ok(Place::Container {
                name: "acme-vpn".into(),
                device: Device("tun0".into())
            })
        );
        assert_eq!(
            Place::read("container:acme-vpn/ppp0"),
            Ok(Place::Container {
                name: "acme-vpn".into(),
                device: Device("ppp0".into())
            })
        );
        for not in [
            "container:",
            "container:/tun0",
            "container:acme-vpn/",
            "acme-vpn",
            "vpn.acme.example",
        ] {
            let said = Place::read(not).unwrap_err();
            assert!(said.contains("names a container"), "{not}: {said}");
        }
    }

    #[test]
    fn the_helper_runs_in_the_clients_network_with_nothing_more() {
        let place = Place::Container {
            name: "acme-vpn".into(),
            device: Device("tun1".into()),
        };
        let args = docker_args("acme", &place, "crake-link:1.0.0");
        assert_eq!(
            args[..5],
            ["run", "-i", "--rm", "--name", "crake-link-acme"]
        );
        let joined = args.join(" ");
        for part in [
            "--network container:acme-vpn",
            "--cap-drop ALL",
            "--user 65534:65534",
            "--read-only",
            "--security-opt no-new-privileges",
        ] {
            assert!(joined.contains(part), "{part} in {joined}");
        }
        assert!(
            joined.ends_with(" crake-link:1.0.0 --device tun1"),
            "{joined}"
        );
    }
}
