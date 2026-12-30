use std::io;
use std::os::fd::AsRawFd;

/// Keep a real TCP socket in SYN_SENT without transmitting a SYN. Only
/// the test owns this fd; closing it never resumes the deferred connect.
pub fn deferred_loopback(socket: &impl AsRawFd, port: std::num::NonZeroU16) -> io::Result<()> {
    let dest = libc::sockaddr_in {
        sin_len: size_of::<libc::sockaddr_in>() as u8,
        sin_family: libc::AF_INET as _,
        sin_port: port.get().to_be(),
        sin_addr: libc::in_addr {
            s_addr: u32::from_ne_bytes(std::net::Ipv4Addr::LOCALHOST.octets()),
        },
        sin_zero: Default::default(),
    };
    let endpoints = libc::sa_endpoints_t {
        sae_srcif: 0,
        sae_srcaddr: std::ptr::null(),
        sae_srcaddrlen: 0,
        sae_dstaddr: (&raw const dest).cast(),
        sae_dstaddrlen: dest.sin_len.into(),
    };
    // SAFETY: both structures live through connectx, with the exact IPv4
    // length. No initial data or optional output buffers are supplied.
    let result = unsafe {
        libc::connectx(
            socket.as_raw_fd(),
            &raw const endpoints,
            0,
            libc::CONNECT_RESUME_ON_READ_WRITE,
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
