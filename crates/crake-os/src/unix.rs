//! What Linux and macOS do alike: the machine's interfaces, interface
//! names and indexes, signals, a pseudo-terminal.

use std::ffi::{CStr, CString};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::os::fd::AsRawFd;

/// Every IPv4 address on the machine: interface, address, netmask (as a
/// host-order u32).
pub fn interfaces() -> Vec<(String, Ipv4Addr, u32)> {
    let mut found = Vec::new();
    each_address(|name, addr, mask| {
        if i32::from(addr.sa_family) == libc::AF_INET {
            // SAFETY: `each_address` hands over addresses of their family's
            // own length: an AF_INET address is a sockaddr_in.
            let (a, m) = unsafe {
                (
                    &*std::ptr::from_ref(addr).cast::<libc::sockaddr_in>(),
                    &*std::ptr::from_ref(mask).cast::<libc::sockaddr_in>(),
                )
            };
            found.push((
                name.to_owned(),
                Ipv4Addr::from(u32::from_be(a.sin_addr.s_addr)),
                u32::from_be(m.sin_addr.s_addr),
            ));
        }
    });
    found
}

/// Every IPv6 address on the machine: interface, address, prefix length.
pub fn interfaces6() -> Vec<(String, Ipv6Addr, u8)> {
    let mut found = Vec::new();
    each_address(|name, addr, mask| {
        if i32::from(addr.sa_family) == libc::AF_INET6 {
            // SAFETY: as above: an AF_INET6 address is a sockaddr_in6.
            let (a, m) = unsafe {
                (
                    &*std::ptr::from_ref(addr).cast::<libc::sockaddr_in6>(),
                    &*std::ptr::from_ref(mask).cast::<libc::sockaddr_in6>(),
                )
            };
            let prefix = u128::from_be_bytes(m.sin6_addr.s6_addr).leading_ones();
            found.push((
                name.to_owned(),
                Ipv6Addr::from(a.sin6_addr.s6_addr),
                u8::try_from(prefix).unwrap_or(u8::MAX),
            ));
        }
    });
    found
}

/// Each interface address with a netmask, from getifaddrs: its name, the
/// address and the mask, valid for the call.
fn each_address(mut f: impl FnMut(&str, &libc::sockaddr, &libc::sockaddr)) {
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills `head` with a list we own until
    // freeifaddrs; each node, its name and its addresses stay valid until
    // then, and are only read here. An address is as long as its family
    // says (the kernel's own sockaddr for it).
    unsafe {
        if libc::getifaddrs(&mut head) != 0 {
            return;
        }
        let mut p = head;
        while !p.is_null() {
            let ifa = &*p;
            if !ifa.ifa_addr.is_null() && !ifa.ifa_netmask.is_null() && !ifa.ifa_name.is_null() {
                let name = CStr::from_ptr(ifa.ifa_name).to_string_lossy();
                f(&name, &*ifa.ifa_addr, &*ifa.ifa_netmask);
            }
            p = ifa.ifa_next;
        }
        libc::freeifaddrs(head);
    }
}

/// An interface's index by its name, or None.
pub fn index_of(name: &str) -> Option<u32> {
    let name = CString::new(name).ok()?;
    // SAFETY: a valid NUL-terminated string, only read.
    let index = unsafe { libc::if_nametoindex(name.as_ptr()) };
    (index != 0).then_some(index)
}

/// An interface's name by its index, or None.
pub fn name_of(index: u32) -> Option<String> {
    let mut buf = [0 as libc::c_char; libc::IF_NAMESIZE];
    // SAFETY: a buffer of IF_NAMESIZE, as if_indextoname writes at most.
    let p = unsafe { libc::if_indextoname(index, buf.as_mut_ptr()) };
    if p.is_null() {
        return None;
    }
    // SAFETY: if_indextoname wrote a NUL-terminated name into buf.
    let name = unsafe { CStr::from_ptr(buf.as_ptr()) };
    Some(name.to_string_lossy().into_owned())
}

/// Send `signal` to the process `pid` (openconnect's: SIGHUP keeps its
/// session, SIGTERM logs off).
pub fn signal(pid: u32, signal: libc::c_int) -> std::io::Result<()> {
    let pid = libc::pid_t::try_from(pid)
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    // SAFETY: kill(2) takes plain integers and touches no memory of ours.
    if unsafe { libc::kill(pid, signal) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// A socket option's plain integer value: u32 or c_int, nothing else.
pub trait OptionValue: Copy + private::Sealed {}
impl OptionValue for u32 {}
impl OptionValue for libc::c_int {}
mod private {
    pub trait Sealed {}
    impl Sealed for u32 {}
    impl Sealed for libc::c_int {}
}

/// setsockopt with a plain integer value (SO_MARK, IP_BOUND_IF, …).
pub fn set_option<T: OptionValue>(
    sock: &impl AsRawFd,
    level: libc::c_int,
    name: libc::c_int,
    value: T,
) -> std::io::Result<()> {
    // SAFETY: setsockopt reads `size_of::<T>()` bytes from `value`, a
    // plain integer that lives for the call.
    let r = unsafe {
        libc::setsockopt(
            sock.as_raw_fd(),
            level,
            name,
            std::ptr::from_ref(&value).cast(),
            socklen::<T>(),
        )
    };
    if r == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// A type's size as a socklen_t.
pub(crate) fn socklen<T>() -> libc::socklen_t {
    libc::socklen_t::try_from(size_of::<T>()).unwrap_or(libc::socklen_t::MAX)
}

/// What owns its descriptor for as long as it lives: open, and the same
/// one, until dropped. Only such things may be watched (`watch`), which
/// is tokio's `AsyncFd::register` contract.
pub trait OwnsFd: std::os::fd::AsRawFd {}

impl OwnsFd for std::os::fd::OwnedFd {}
// A File closes its descriptor only when dropped (a tun device's, for one).
impl OwnsFd for std::fs::File {}

/// tokio watching `inner` for readiness.
pub fn watch<T: OwnsFd>(inner: T) -> std::io::Result<tokio::io::unix::AsyncFd<T>> {
    // SAFETY: `OwnsFd`: the descriptor is valid, open and the same for
    // as long as the AsyncFd owns `inner`.
    unsafe { tokio::io::unix::AsyncFd::register(inner) }.map_err(std::io::Error::from)
}

/// A pseudo-terminal: the end the app reads and writes (`master`), and
/// the terminal a program runs on, which takes it for a person's.
pub struct Pty {
    pub master: std::os::fd::OwnedFd,
    pub terminal: std::os::fd::OwnedFd,
}

/// A new pseudo-terminal's size: a terminal's usual columns and rows.
const COLUMNS: u16 = 80;
const ROWS: u16 = 24;

/// A new pseudo-terminal, both ends closed in programs started from here
/// (the terminal is given to one as its stdin, stdout and stderr).
pub fn open_pty() -> std::io::Result<Pty> {
    use std::os::fd::FromRawFd;
    let (mut master, mut terminal): (libc::c_int, libc::c_int) = (-1, -1);
    let mut size = libc::winsize {
        ws_row: ROWS,
        ws_col: COLUMNS,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: openpty writes a descriptor into each of the two integers,
    // reads `size`, and takes null for the name and the settings.
    let r = unsafe {
        libc::openpty(
            &raw mut master,
            &raw mut terminal,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut size,
        )
    };
    if r != 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: openpty succeeded: both are open, and nothing else owns them.
    let (master, terminal) = unsafe {
        (
            std::os::fd::OwnedFd::from_raw_fd(master),
            std::os::fd::OwnedFd::from_raw_fd(terminal),
        )
    };
    closed_on_exec(&master)?;
    closed_on_exec(&terminal)?;
    Ok(Pty { master, terminal })
}

/// `fd` closed in programs started from here.
fn closed_on_exec(fd: &impl AsRawFd) -> std::io::Result<()> {
    // SAFETY: fcntl with F_SETFD and an integer touches no memory of ours.
    if unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_program_writes_on_the_terminal_comes_out_of_the_master() {
        use std::io::{Read, Write};
        let pty = open_pty().unwrap();
        let mut terminal = std::fs::File::from(pty.terminal);
        terminal.write_all(b"Password: ").unwrap();
        let mut master = std::fs::File::from(pty.master);
        let mut got = [0u8; 16];
        let n = master.read(&mut got).unwrap();
        assert_eq!(&got[..n], b"Password: ");
        // SAFETY (the test's own check): F_GETFD reads the flags.
        let flags = unsafe { libc::fcntl(master.as_raw_fd(), libc::F_GETFD) };
        assert_eq!(flags & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
    }

    #[test]
    fn loopback_is_there_both_ways() {
        let lo = interfaces()
            .into_iter()
            .find(|(_, a, _)| a.is_loopback())
            .expect("an IPv4 loopback address");
        let index = index_of(&lo.0).expect("its index");
        assert_eq!(name_of(index).as_deref(), Some(lo.0.as_str()));
        assert_eq!(index_of("no-such-interface"), None);
        assert_eq!(name_of(u32::MAX), None);
    }

    #[test]
    fn signalling_nobody_says_so() {
        assert!(signal(u32::MAX, libc::SIGTERM).is_err());
    }

    #[test]
    fn a_watched_descriptor_says_when_it_can_be_read() {
        use std::io::Write;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let (read, mut write) = std::io::pipe().unwrap();
            let watched = watch(std::os::fd::OwnedFd::from(read)).unwrap();
            write.write_all(b"x").unwrap();
            let ready =
                tokio::time::timeout(std::time::Duration::from_secs(5), watched.readable()).await;
            assert!(ready.is_ok(), "never readable");
        });
    }

    #[test]
    fn an_option_is_set_or_the_system_says_why_not() {
        let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        set_option(&sock, libc::SOL_SOCKET, libc::SO_REUSEADDR, 1).unwrap();
        let unknown = set_option(&sock, libc::SOL_SOCKET, -1, 1).unwrap_err();
        assert!(unknown.raw_os_error().is_some(), "{unknown}");
    }

    #[test]
    fn a_signal_reaches_a_process_and_never_a_pid_out_of_range() {
        // Signal 0 only asks whether the process is there.
        signal(std::process::id(), 0).unwrap();
        let out_of_range = signal(u32::MAX, 0).unwrap_err();
        assert_eq!(out_of_range.kind(), std::io::ErrorKind::InvalidInput);
    }
}
