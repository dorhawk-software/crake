//! Where a link tunnel's helper runs, and how docker starts it there.

use crake_proto::link::Device;

/// The VPN's device inside when the gateway names none: openconnect's and
/// OpenVPN's first.
const FIRST_TUN: &str = "tun0";

/// Where a link tunnel's helper runs, as its gateway names it.
#[derive(Debug, PartialEq, Eq)]
pub enum Place {
    Container(Container),
    Ssh(Ssh),
}

/// Beside the VPN client's container `name`, in its network, keeping to
/// the VPN's `device` there (`container:<name>[/<device>]`).
#[derive(Debug, PartialEq, Eq)]
pub struct Container {
    pub name: ContainerName,
    pub device: Device,
}

/// A container's name, as docker takes it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct ContainerName(pub String);

/// What Crake names its own helper's container: after the client's, so
/// one says whose it is (`crake-link-acme-vpn`).
const HELPER: &str = "crake-link-";

impl ContainerName {
    /// The helper's container beside this one.
    pub fn helper(&self) -> Self {
        Self(format!("{HELPER}{}", self.0))
    }

    /// One of Crake's own helpers.
    pub fn is_helper(&self) -> bool {
        self.0.starts_with(HELPER)
    }
}

/// On the machine ssh reaches as `host`, keeping to the VPN's `device`
/// there, or with none named to the address its default route leaves
/// from (`ssh:<host>[/<device>]`).
#[derive(Debug, PartialEq, Eq)]
pub struct Ssh {
    pub host: Host,
    pub device: Option<Device>,
}

/// A machine as the person's ssh knows it: an alias from their ssh
/// config, a name or `user@name`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host(pub String);

impl Place {
    /// The place `gateway` names, or why it names none.
    // practices-allow types: the tunnel's gateway as craked's API carries it
    pub fn read(gateway: &str) -> Result<Self, String> {
        container(gateway).or_else(|| ssh(gateway)).ok_or_else(|| {
            format!(
                "Crake doesn\u{2019}t know where \u{201c}{gateway}\u{201d} is: a tunnel \
                 through another machine names a container (container:<name>, or \
                 container:<name>/<its VPN device> when that isn\u{2019}t tun0) or a \
                 machine ssh reaches (ssh:<host>, or ssh:<host>/<its VPN device>)."
            )
        })
    }
}

// practices-allow types: the tunnel's gateway as craked's API carries it
fn container(gateway: &str) -> Option<Place> {
    let rest = gateway.strip_prefix("container:")?;
    let (name, device) = rest.split_once('/').unwrap_or((rest, FIRST_TUN));
    (usable(name) && !device.is_empty()).then(|| {
        Place::Container(Container {
            name: ContainerName(name.to_owned()),
            device: Device(device.to_owned()),
        })
    })
}

// practices-allow types: the tunnel's gateway as craked's API carries it
fn ssh(gateway: &str) -> Option<Place> {
    let rest = gateway.strip_prefix("ssh:")?;
    let (host, device) = rest
        .split_once('/')
        .map_or((rest, None), |(host, device)| (host, Some(device)));
    (usable(host) && device.is_none_or(|d| !d.is_empty())).then(|| {
        Place::Ssh(Ssh {
            host: Host(host.to_owned()),
            device: device.map(|d| Device(d.to_owned())),
        })
    })
}

/// A name neither empty nor taken for an option (`-o…`).
fn usable(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('-')
}

/// The helper's image: one per version of Crake, so both ends agree.
pub fn image() -> String {
    format!("crake-link:{}", env!("CARGO_PKG_VERSION"))
}

/// The helper's container: in the client's network and nothing more (no
/// capabilities, not root, nothing written, no new privileges), removed
/// when it ends, keeping to the VPN's device; its stdin and stdout are
/// the link.
pub fn docker_args(
    place: &Container,
    // practices-allow types: an image reference, as docker takes it
    image: &str,
    // practices-allow types: a command line, as a process takes it
) -> Vec<String> {
    let Container { name, device } = place;
    [
        "run",
        "-i",
        "--rm",
        "--name",
        &name.helper().0,
        "--network",
        &format!("container:{}", name.0),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_is_named_after_container_colon() {
        assert_eq!(
            Place::read("container:acme-vpn"),
            Ok(Place::Container(Container {
                name: ContainerName("acme-vpn".into()),
                device: Device("tun0".into())
            }))
        );
        assert_eq!(
            Place::read("container:acme-vpn/ppp0"),
            Ok(Place::Container(Container {
                name: ContainerName("acme-vpn".into()),
                device: Device("ppp0".into())
            }))
        );
        for not in [
            "container:",
            "container:/tun0",
            "container:acme-vpn/",
            "acme-vpn",
            "vpn.acme.example",
            "ssh:",
            "ssh:/tun0",
            "ssh:acme-vm/",
            "ssh:-oProxyCommand=evil",
            "container:-v",
        ] {
            let said = Place::read(not).unwrap_err();
            assert!(said.contains("names a container"), "{not}: {said}");
        }
    }

    #[test]
    fn a_machine_is_named_after_ssh_colon() {
        assert_eq!(
            Place::read("ssh:acme-vm"),
            Ok(Place::Ssh(Ssh {
                host: Host("acme-vm".into()),
                device: None
            }))
        );
        assert_eq!(
            Place::read("ssh:me@acme-vm/tun0"),
            Ok(Place::Ssh(Ssh {
                host: Host("me@acme-vm".into()),
                device: Some(Device("tun0".into()))
            }))
        );
    }

    #[test]
    fn the_helper_runs_in_the_clients_network_with_nothing_more() {
        let place = Container {
            name: ContainerName("acme-vpn".into()),
            device: Device("tun1".into()),
        };
        let args = docker_args(&place, "crake-link:1.0.0");
        assert_eq!(
            args[..5],
            ["run", "-i", "--rm", "--name", "crake-link-acme-vpn"]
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
