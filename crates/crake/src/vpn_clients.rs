//! Other VPN clients that run, for a report: two of them on one computer
//! fight over its DNS and routes. The app looks, not craked: any user sees
//! what runs, and craked's AppArmor profile keeps it from other processes.

use crake_proto::report::Part;

/// Those Crake knows, with their programs. openvpn, openconnect and charon
/// aren't among them: Crake runs them itself.
const KNOWN: &str = include_str!("vpn_clients.txt");
/// How much of a program's name Linux keeps.
const LINUX_NAME_LEN: usize = 15;

/// A program's name: no folder, no ".exe", in lower case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    name: String,
}

impl Program {
    /// By its path or name, as the system's list has it.
    pub fn new(text: &str) -> Self {
        let name = text.rsplit_once(['/', '\\']).map_or(text, |(_, n)| n);
        let name = name.trim().to_lowercase();
        let name = name.strip_suffix(".exe").map(str::to_owned).unwrap_or(name);
        Self { name }
    }

    /// It is `known`, as much of it as Linux keeps.
    fn is(&self, known: &Self) -> bool {
        self == known
            || (self.name.len() == LINUX_NAME_LEN && known.name.starts_with(self.name.as_str()))
    }
}

/// A client, and those of its programs that run.
#[derive(Debug, PartialEq, Eq)]
pub struct Client {
    name: &'static str,
    running: Vec<Program>,
}

impl Client {
    /// Of "GlobalProtect: pangps, pangpa", whichever run.
    fn of(text: &'static str, programs: &[Program]) -> Option<Self> {
        let (name, its) = text.split_once(": ")?;
        let running: Vec<Program> = its
            .split(", ")
            .map(Program::new)
            .filter(|known| programs.iter().any(|p| p.is(known)))
            .collect();
        (!running.is_empty()).then_some(Self { name, running })
    }
}

impl std::fmt::Display for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)?;
        for (i, program) in self.running.iter().enumerate() {
            let before = if i == 0 { ": " } else { ", " };
            write!(f, "{before}{}", program.name)?;
        }
        Ok(())
    }
}

pub async fn part() -> Part {
    let clients = running(&programs().await);
    Part::new(
        "Other VPN clients running, of those Crake knows",
        clients.iter().map(ToString::to_string),
    )
}

#[cfg(target_os = "macos")]
async fn programs() -> Vec<Program> {
    let mut ps = std::process::Command::new("ps");
    ps.arg("-axo").arg("comm=");
    let said = crate::proxy::run(ps).await;
    said.lines().map(Program::new).collect()
}

#[cfg(windows)]
async fn programs() -> Vec<Program> {
    let mut tasklist = std::process::Command::new("tasklist");
    tasklist.arg("/fo").arg("csv").arg("/nh");
    let said = crate::proxy::run(tasklist).await;
    // The first column, in quotes.
    said.lines()
        .filter_map(|l| l.strip_prefix('"')?.split_once('"'))
        .map(|(name, _)| Program::new(name))
        .collect()
}

#[cfg(target_os = "linux")]
// async as on the other systems.
async fn programs() -> Vec<Program> {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    processes
        .flatten()
        .filter_map(|p| std::fs::read_to_string(p.path().join("comm")).ok())
        .map(|name| Program::new(&name))
        .collect()
}

/// Those running among the computer's programs.
pub fn running(programs: &[Program]) -> Vec<Client> {
    KNOWN
        .lines()
        .filter_map(|known| Client::of(known, programs))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clients running, a line each, of programs listed a line each.
    fn said(text: &str) -> String {
        let programs: Vec<Program> = text.lines().map(Program::new).collect();
        let mut said = String::new();
        for client in running(&programs) {
            said += &format!("{client}\n");
        }
        said
    }

    #[test]
    fn the_other_vpn_clients_are_found_as_each_system_lists_programs() {
        let mac = "/opt/cisco/secureclient/bin/vpnagentd\n\
            /Applications/Cisco/Cisco Secure Client.app/Contents/MacOS/Cisco Secure Client\n\
            /usr/libexec/logd";
        assert_eq!(
            said(mac),
            "Cisco Secure Client (AnyConnect): vpnagentd, cisco secure client\n"
        );
        assert_eq!(
            said("FortiTray.exe\nPanGPS.exe\nsvchost.exe"),
            "FortiClient: fortitray\nGlobalProtect: pangps\n"
        );
        // Linux keeps 15 characters.
        assert_eq!(
            said("nm-openconnect-\ntailscaled"),
            "NetworkManager's VPN: nm-openconnect-service\nTailscale: tailscaled\n"
        );
    }

    #[test]
    fn crakes_own_programs_arent_another_client() {
        assert_eq!(said("craked\nopenconnect\nopenvpn\ncharon\ncrake"), "");
    }

    #[test]
    fn every_known_client_is_found_by_each_of_its_programs() {
        for known in KNOWN.lines() {
            let (name, its) = known.split_once(": ").expect("a client's line");
            for program in its.split(", ") {
                assert_eq!(said(program), format!("{name}: {program}\n"));
            }
        }
    }
}
