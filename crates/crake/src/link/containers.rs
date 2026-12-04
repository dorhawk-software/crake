//! The containers New tunnel offers as another machine: the person's own
//! Docker asked, as they would ask it. A container on this computer's own
//! network is never offered (nothing stands between it and this
//! computer), nor Crake's own helpers; one that usually can't hold a VPN
//! (no NET_ADMIN, not privileged, or on another's network) is offered only
//! when asked for.

use std::process::Stdio;

use serde::Deserialize;

use super::place::ContainerName;

/// A container Docker knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub name: ContainerName,
    pub image: Image,
    pub running: bool,
    /// It may change its network: NET_ADMIN, or privileged, on a network
    /// of its own. Most VPN clients need that; a few don't.
    pub can_hold: bool,
}

/// An image, as Docker names it (`forticlient-acme:7.4`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Image(pub String);

/// Why no containers can be listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// docker isn't installed here.
    Missing,
    /// Docker isn't running.
    Off,
    /// Docker doesn't let this account in.
    Denied,
}

/// The containers to offer, running ones first. Blocks: it runs docker.
pub fn look() -> Result<Vec<Found>, Trouble> {
    let ids = asked(&["ps", "-aq", "--no-trunc"])?;
    if ids.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec!["inspect"];
    args.extend(ids.split_whitespace());
    // A container gone between the two asks: inspect says nothing of it.
    Ok(offered(&asked(&args)?))
}

/// What docker printed, or why it couldn't say.
fn asked(
    // practices-allow types: docker's command line, as a process takes it
    args: &[&str],
) -> Result<String, Trouble> {
    let done = super::docker()
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => Trouble::Missing,
            _ => Trouble::Off,
        })?;
    if done.status.success() {
        return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
    }
    Err(trouble(&String::from_utf8_lossy(&done.stderr)))
}

/// Why docker failed, from what it said: a socket it may not open is the
/// account; anything else is Docker not answering.
// practices-allow types: docker's own words, read here only
fn trouble(said: &str) -> Trouble {
    if said.to_lowercase().contains("permission denied") {
        Trouble::Denied
    } else {
        Trouble::Off
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Inspected {
    name: ContainerName,
    config: Config,
    state: State,
    host_config: HostConfig,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Config {
    image: Image,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct State {
    running: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct HostConfig {
    network_mode: Network,
    #[serde(default)]
    privileged: bool,
    #[serde(default)]
    cap_add: Option<Vec<Capability>>,
}

/// A container's network, as `HostConfig.NetworkMode` says it.
#[derive(Deserialize, PartialEq, Eq)]
#[serde(from = "String")]
enum Network {
    /// This computer's own.
    Host,
    /// Another container's (`container:<id>`).
    Another,
    /// None at all.
    Nothing,
    /// One of its own: bridge, default, a network made for it.
    Own,
}

impl From<String> for Network {
    // practices-allow types: Docker's words, read into Network here only
    fn from(mode: String) -> Self {
        match mode.as_str() {
            // practices-allow types: Docker's word for it, read as it comes
            "host" => Self::Host,
            // practices-allow types: Docker's word for it, read as it comes
            "none" => Self::Nothing,
            // practices-allow types: Docker's prefix for it, read as it comes
            _ if mode.starts_with("container:") => Self::Another,
            _ => Self::Own,
        }
    }
}

/// A capability added to a container.
#[derive(Deserialize, PartialEq, Eq)]
#[serde(from = "String")]
enum Capability {
    NetAdmin,
    All,
    Other,
}

impl From<String> for Capability {
    // practices-allow types: Docker's words, read into Capability here only
    fn from(cap: String) -> Self {
        match cap.trim_start_matches("CAP_").to_uppercase().as_str() {
            // practices-allow types: Docker's word for it, read as it comes
            "NET_ADMIN" => Self::NetAdmin,
            // practices-allow types: Docker's word for it, read as it comes
            "ALL" => Self::All,
            _ => Self::Other,
        }
    }
}

/// `docker inspect`'s answer, as the containers to offer.
fn offered(json: &str) -> Vec<Found> {
    let all: Vec<Inspected> = serde_json::from_str(json).unwrap_or_default();
    let mut found: Vec<Found> = all
        .into_iter()
        .filter(|c| c.host_config.network_mode != Network::Host)
        .map(|c| {
            let admin = c.host_config.privileged
                || c.host_config
                    .cap_add
                    .iter()
                    .flatten()
                    .any(|cap| *cap != Capability::Other);
            Found {
                name: ContainerName(c.name.0.trim_start_matches('/').to_owned()),
                image: c.config.image,
                running: c.state.running,
                can_hold: admin && c.host_config.network_mode == Network::Own,
            }
        })
        .filter(|c| !c.name.is_helper())
        .collect();
    found.sort_by(|a, b| {
        b.running
            .cmp(&a.running)
            .then_with(|| a.name.0.cmp(&b.name.0))
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSPECTED: &str = r#"[
        {"Name": "/nordbank-vpn", "Config": {"Image": "nordbank:2"}, "State": {"Running": false},
         "HostConfig": {"NetworkMode": "bridge", "CapAdd": ["NET_ADMIN"]}},
        {"Name": "/acme-vpn", "Config": {"Image": "forticlient-acme:7.4"}, "State": {"Running": true},
         "HostConfig": {"NetworkMode": "default", "CapAdd": ["CAP_NET_ADMIN"]}},
        {"Name": "/postgres", "Config": {"Image": "postgres:17"}, "State": {"Running": true},
         "HostConfig": {"NetworkMode": "bridge", "CapAdd": null}},
        {"Name": "/globex", "Config": {"Image": "globex:1"}, "State": {"Running": true},
         "HostConfig": {"NetworkMode": "globex-net", "Privileged": true}},
        {"Name": "/on-host", "Config": {"Image": "x:1"}, "State": {"Running": true},
         "HostConfig": {"NetworkMode": "host", "Privileged": true}},
        {"Name": "/crake-link-acme-vpn", "Config": {"Image": "crake-link:1"}, "State": {"Running": true},
         "HostConfig": {"NetworkMode": "container:abc"}},
        {"Name": "/beside", "Config": {"Image": "y:1"}, "State": {"Running": true},
         "HostConfig": {"NetworkMode": "container:abc", "CapAdd": ["NET_ADMIN"]}}
    ]"#;

    // practices-allow types: a test's rows, as docker inspect says them above
    fn found(name: &str, image: &str, running: bool, can_hold: bool) -> Found {
        Found {
            name: ContainerName(name.into()),
            image: Image(image.into()),
            running,
            can_hold,
        }
    }

    #[test]
    fn containers_that_can_hold_a_vpn_are_told_apart() {
        assert_eq!(
            offered(INSPECTED),
            [
                found("acme-vpn", "forticlient-acme:7.4", true, true),
                found("beside", "y:1", true, false),
                found("globex", "globex:1", true, true),
                found("postgres", "postgres:17", true, false),
                found("nordbank-vpn", "nordbank:2", false, true),
            ]
        );
        assert!(offered("not json").is_empty());
    }

    #[test]
    fn docker_s_failures_say_which_trouble() {
        assert_eq!(
            trouble(
                "permission denied while trying to connect to the Docker daemon socket at unix:///var/run/docker.sock"
            ),
            Trouble::Denied
        );
        assert_eq!(
            trouble(
                "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?"
            ),
            Trouble::Off
        );
    }
}
