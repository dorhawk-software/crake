//! The way back for a container client's sign-in page (K's "tab", part 3,
//! docs/engineering/another-machine.md): the page's answer goes to a port
//! the client listens on at 127.0.0.1 in its container. Crake learns
//! which with the helper it placed there (`stand_in`, `--listening`
//! before the command and once the page opens), listens on the same port
//! here, and carries each connection the browser makes to the client
//! through `docker exec -i <container> …/crake-link --carry <port>`, for
//! that sign-in only.

use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crake_proto::link::page::Port;

use super::place::ContainerName;
use super::stand_in::{DIR, HELPER};

/// How often the listener here looks for a connection or its end.
const LOOK_EVERY: Duration = Duration::from_millis(50);
/// A connection's copying, a piece at a time.
const CHUNK: usize = 16 * 1024;

/// The ports the client's container listens on at 127.0.0.1.
pub fn listening(docker: &dyn Fn() -> Command, container: &ContainerName) -> Vec<Port> {
    let mut asked = docker();
    asked
        .args([
            "exec",
            &container.0,
            &format!("{DIR}/{HELPER}"),
            "--listening",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // Not `output()`: a fake docker a test had just written can be "busy"
    // a moment (`engines::spawn`; CI run 47546478458 heard no ports).
    crate::engines::spawn(&mut asked)
        .and_then(std::process::Child::wait_with_output)
        .ok()
        .filter(|o| o.status.success())
        .map(|o| ports_in(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// The ports `--listening` named, one per line.
// practices-allow types: the helper's own lines, read here only
fn ports_in(listed: &str) -> Vec<Port> {
    listed
        .lines()
        .filter_map(|line| line.parse().ok().map(Port))
        .collect()
}

/// The ports in `now` that weren't in `before`.
pub fn opened(before: &[Port], now: &[Port]) -> Vec<Port> {
    now.iter()
        .filter(|p| !before.contains(p))
        .copied()
        .collect()
}

/// One sign-in's way back: the client's listeners before it ran, and
/// what carries the new one's connections once its page opens. When the
/// sign-in ends, it's dropped: the listeners here close and Crake's
/// copies leave the container (the user, 2026-12-05: "So that the
/// container is clean").
pub struct WayBack {
    docker: std::ffi::OsString,
    container: ContainerName,
    before: Vec<Port>,
    carriers: Vec<Carrier>,
}

impl WayBack {
    /// The client's listeners noted, before its command runs (`docker`:
    /// the program the relay runs docker with).
    pub fn noted(docker: std::ffi::OsString, container: ContainerName) -> Self {
        let before = listening(&|| Command::new(&docker), &container);
        Self {
            docker,
            container,
            before,
            carriers: Vec::new(),
        }
    }

    /// The client opened its page: each port it listens on since is
    /// carried here (none when its sign-in takes no answer that way).
    pub fn open(&mut self) -> Result<(), String> {
        let docker = self.docker.clone();
        let now = listening(&|| Command::new(&docker), &self.container);
        for port in opened(&self.before, &now) {
            let docker = self.docker.clone();
            let carrier = carry(move || Command::new(&docker), self.container.clone(), port)?;
            self.carriers.push(carrier);
        }
        Ok(())
    }
}

impl Drop for WayBack {
    fn drop(&mut self) {
        let _ = Command::new(&self.docker)
            .args(["exec", &self.container.0, "rm", "-rf", DIR])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// The answer's way back, while it's kept: dropped, the listener here
/// closes.
pub struct Carrier {
    stop: Arc<AtomicBool>,
}

impl Drop for Carrier {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Listens on 127.0.0.1:`port` here and carries each connection to the
/// same port in `container`; Err, said to the person, when the port is
/// taken here.
pub fn carry(
    docker: impl Fn() -> Command + Send + 'static,
    container: ContainerName,
    port: Port,
) -> Result<Carrier, String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port.0)).map_err(|e| {
        format!(
            "Port {} is in use on this computer ({e}), so the page\u{2019}s answer can\u{2019}t \
             reach the client in {}. Close what uses it, then try again.",
            port.0, container.0
        )
    })?;
    carry_on(listener, docker, container, port)
}

/// `carry` on a listener already bound to `port` (a test's own: a port
/// checked free and let go could be taken before `carry` bound it).
fn carry_on(
    listener: TcpListener,
    docker: impl Fn() -> Command + Send + 'static,
    container: ContainerName,
    port: Port,
) -> Result<Carrier, String> {
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Crake couldn\u{2019}t listen on port {}: {e}.", port.0))?;
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = Arc::clone(&stop);
    std::thread::Builder::new()
        .name("sign-in answer".into())
        .spawn(move || {
            while !stopped.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((conn, _)) => {
                        let exec = through(docker(), &container, port);
                        std::thread::spawn(move || connect(conn, exec));
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(LOOK_EVERY),
                    Err(_) => return,
                }
            }
        })
        .map_err(|e| format!("Crake couldn\u{2019}t start a thread: {e}."))?;
    Ok(Carrier { stop })
}

/// The docker command that carries one connection into the container.
fn through(mut docker: Command, container: &ContainerName, port: Port) -> Command {
    docker
        .args([
            "exec",
            "-i",
            &container.0,
            &format!("{DIR}/{HELPER}"),
            "--carry",
        ])
        .arg(port.0.to_string());
    docker
}

/// One connection, both ways, until both ends are done.
fn connect(conn: TcpStream, mut exec: Command) {
    let _ = conn.set_nonblocking(false);
    let Ok(mut back) = conn.try_clone() else {
        return;
    };
    let Ok(mut child) = crate::engines::spawn(
        exec.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    ) else {
        return;
    };
    let mut stdin = child.stdin.take().expect("piped");
    let mut stdout = child.stdout.take().expect("piped");
    let mut there = conn;
    let asked = std::thread::spawn(move || {
        copy(&mut there, &mut stdin);
        // stdin dropped: the client's side reads its end.
    });
    copy(&mut stdout, &mut back);
    let _ = back.shutdown(std::net::Shutdown::Write);
    let _ = asked.join();
    let _ = child.wait();
}

/// `from` to `to` until `from` ends or `to` won't take more.
fn copy(from: &mut impl Read, to: &mut impl Write) {
    let mut buf = vec![0u8; CHUNK];
    while let Ok(n @ 1..) = from.read(&mut buf) {
        if to.write_all(&buf[..n]).and_then(|()| to.flush()).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn the_new_listener_is_the_one_carried() {
        let before = ports_in("8080\n");
        let now = ports_in("8080\n29786\n");
        assert_eq!(now, [Port(8080), Port(29786)]);
        assert_eq!(opened(&before, &now), [Port(29786)]);
        assert_eq!(opened(&now, &now), []);
    }

    /// A fake docker: `exec` of the helper lists two ports, and carries a
    /// connection by giving it back with a greeting (`cat`); anything
    /// else it refuses.
    fn fake_docker(dir: &std::path::Path) -> std::path::PathBuf {
        let path = dir.join("docker");
        std::fs::write(
            &path,
            "#!/bin/sh\n\
             case \"$*\" in\n\
             \"exec nordbank-vpn /tmp/crake-sign-in/crake-link --listening\") printf '8080\\n29786\\n' ;;\n\
             \"exec -i nordbank-vpn /tmp/crake-sign-in/crake-link --carry \"*) printf 'carried: '; exec cat ;;\n\
             *) echo \"not this: $*\" >&2; exit 1 ;;\n\
             esac\n",
        )
        .unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn the_container_s_listeners_are_asked_of_the_helper() {
        let dir = tempfile::tempdir().unwrap();
        let docker = fake_docker(dir.path());
        let nordbank = ContainerName("nordbank-vpn".into());
        assert_eq!(
            listening(&|| Command::new(&docker), &nordbank),
            [Port(8080), Port(29786)]
        );
        let elsewhere = ContainerName("globex-vpn".into());
        assert_eq!(listening(&|| Command::new(&docker), &elsewhere), []);
    }

    /// A port free here a moment ago, each test its own, for a test whose
    /// port the client names (WayBack::open binds it itself). Not one the
    /// system hands out (Linux from 32768, macOS and Windows from 49152):
    /// until 2026-12-05 it was, and another test's listener was given the
    /// same port between this one letting it go and `carry` taking it
    /// (CI run 47505412482, "Port 44137 is in use on this computer").
    fn free_port() -> Port {
        use std::sync::atomic::{AtomicU16, Ordering};
        /// Below every system's own range; this process's share of it.
        const FIRST: u16 = 20_000;
        const SHARES: u32 = 500;
        const SHARE: u16 = 20;
        static NEXT: AtomicU16 = AtomicU16::new(0);
        let share = u16::try_from(std::process::id() % SHARES).unwrap() * SHARE;
        // Past one held by something else on this computer.
        (0..SHARE)
            .map(|_| FIRST + share + NEXT.fetch_add(1, Ordering::Relaxed) % SHARE)
            .find(|p| TcpListener::bind((Ipv4Addr::LOCALHOST, *p)).is_ok())
            .map(Port)
            .expect("a free port below the system's own range")
    }

    #[test]
    fn the_browser_s_connection_reaches_the_client_and_back() {
        let dir = tempfile::tempdir().unwrap();
        let docker = fake_docker(dir.path());
        // Bound here and handed over: a port found free and let go was
        // taken by something else before `carry` bound it, twice on
        // 2026-12-05 (CI run 47505412482, then this Mac, port 29360).
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = Port(listener.local_addr().unwrap().port());
        let carrier = carry_on(
            listener,
            move || Command::new(&docker),
            ContainerName("nordbank-vpn".into()),
            port,
        )
        .unwrap();
        for _ in 0..2 {
            let mut browser = TcpStream::connect((Ipv4Addr::LOCALHOST, port.0)).unwrap();
            browser.write_all(b"GET /?code=a1").unwrap();
            browser.shutdown(std::net::Shutdown::Write).unwrap();
            let mut answer = String::new();
            browser.read_to_string(&mut answer).unwrap();
            assert_eq!(answer, "carried: GET /?code=a1");
        }
        drop(carrier);
        // The listener here closes with the sign-in.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while TcpStream::connect((Ipv4Addr::LOCALHOST, port.0)).is_ok() {
            assert!(std::time::Instant::now() < deadline, "still listening");
            std::thread::sleep(LOOK_EVERY);
        }
    }

    #[test]
    fn the_port_the_client_opened_for_its_page_is_carried() {
        let dir = tempfile::tempdir().unwrap();
        let listed = dir.path().join("listening");
        std::fs::write(&listed, "8080\n").unwrap();
        let docker = dir.path().join("docker");
        std::fs::write(
            &docker,
            format!(
                "#!/bin/sh\ncase \"$*\" in\n*--listening) cat '{}' ;;\n*--carry*) printf \
                 'carried: '; exec cat ;;\n*) exit 1 ;;\nesac\n",
                listed.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut way_back = WayBack::noted(
            docker.clone().into_os_string(),
            ContainerName("nordbank-vpn".into()),
        );
        // The client starts listening, then opens its page.
        let port = free_port();
        std::fs::write(&listed, format!("8080\n{}\n", port.0)).unwrap();
        way_back.open().unwrap();
        let mut browser = TcpStream::connect((Ipv4Addr::LOCALHOST, port.0)).unwrap();
        browser.write_all(b"GET /?code=a1").unwrap();
        browser.shutdown(std::net::Shutdown::Write).unwrap();
        let mut answer = String::new();
        browser.read_to_string(&mut answer).unwrap();
        assert_eq!(answer, "carried: GET /?code=a1");
        // 8080 was the client's before: it isn't Crake's to carry.
        assert_eq!(way_back.carriers.len(), 1);
    }

    #[test]
    fn crake_s_copies_leave_the_container_when_the_sign_in_ends() {
        let dir = tempfile::tempdir().unwrap();
        let asked = dir.path().join("asked");
        let docker = dir.path().join("docker");
        std::fs::write(
            &docker,
            format!("#!/bin/sh\necho \"$*\" >> '{}'\n", asked.display()),
        )
        .unwrap();
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
        let way_back = WayBack::noted(
            docker.into_os_string(),
            ContainerName("nordbank-vpn".into()),
        );
        drop(way_back);
        assert_eq!(
            std::fs::read_to_string(&asked).unwrap(),
            "exec nordbank-vpn /tmp/crake-sign-in/crake-link --listening\n\
             exec nordbank-vpn rm -rf /tmp/crake-sign-in\n"
        );
    }

    #[test]
    fn a_port_taken_here_is_said() {
        let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = Port(taken.local_addr().unwrap().port());
        let Err(said) = carry(
            || Command::new("false"),
            ContainerName("nordbank-vpn".into()),
            port,
        ) else {
            panic!("carried on a taken port");
        };
        assert!(
            said.starts_with(&format!("Port {} is in use on this computer", port.0)),
            "{said}"
        );
        assert!(
            said.ends_with("reach the client in nordbank-vpn. Close what uses it, then try again.")
        );
    }
}
