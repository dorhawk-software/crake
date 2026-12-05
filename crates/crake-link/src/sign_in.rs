//! A container's client signing in through a browser (decided K's "tab",
//! design/proposals/another-machine-sign-in.html), the helper's three
//! small parts, each run by Crake for one sign-in only:
//!
//! - named `xdg-open`, first in the client's PATH: the page's address,
//!   written to the client's terminal for Crake's relay ([`open`]);
//! - `--listening`, in the helper's container (the client's network): the
//!   ports listening on 127.0.0.1 there, where the page's answer comes
//!   back to ([`listening`]);
//! - `--carry <port>`: one connection from Crake, on standard input and
//!   output, to that port ([`carry`]).

use std::net::{Ipv4Addr, SocketAddr};

use crake_proto::link::page::{Page, STAND_IN};
use tokio::io::{AsyncRead, AsyncWrite};

/// A TCP port.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Port(pub u16);

/// The name the helper answers to as the client's browser.
pub const AS_BROWSER: &str = STAND_IN;

/// Writes the page's sequence to `terminal` (the client's: `/dev/tty`),
/// or says why it doesn't.
// practices-allow types: the address as the client gave it
pub fn open(address: &str, terminal: &mut impl std::io::Write) -> Result<(), String> {
    let page = Page::read(address).map_err(|refused| refused.said().to_owned())?;
    terminal
        .write_all(page.sequence().as_bytes())
        .and_then(|()| terminal.flush())
        .map_err(|e| format!("Crake couldn\u{2019}t pass the page on: {e}."))
}

/// The state /proc/net/tcp writes for a listening socket (TCP_LISTEN).
const LISTEN: u8 = 0x0A;
/// 127.0.0.1 as /proc/net/tcp writes it on a little-endian machine (the
/// helper is built for x86-64 and ARM64, both little-endian).
const LOOPBACK: u32 = 0x0100_007F;
/// /proc/net/tcp writes its numbers in hexadecimal.
const HEX: u32 = 16;

/// The ports listening on 127.0.0.1, from /proc/net/tcp's text.
// practices-allow types: /proc/net/tcp's own text, read here only
pub fn listening(proc_net_tcp: &str) -> Vec<Port> {
    let mut ports: Vec<Port> = proc_net_tcp
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut fields = line.split_whitespace().skip(1);
            let local = fields.next()?;
            let state = u8::from_str_radix(fields.nth(1)?, HEX).ok()?;
            let (address, port) = local.split_once(':')?;
            let address = u32::from_str_radix(address, HEX).ok()?;
            let port = u16::from_str_radix(port, HEX).ok()?;
            (state == LISTEN && address == LOOPBACK).then_some(Port(port))
        })
        .collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

/// One connection carried between `io` and 127.0.0.1:`port`, until both
/// ends are done.
pub async fn carry(port: Port, mut io: impl AsyncRead + AsyncWrite + Unpin) -> std::io::Result<()> {
    let to = SocketAddr::from((Ipv4Addr::LOCALHOST, port.0));
    let mut there = tokio::net::TcpStream::connect(to).await?;
    tokio::io::copy_bidirectional(&mut io, &mut there).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn the_page_goes_to_the_terminal_and_nothing_else_does() {
        let mut terminal = Vec::new();
        open("https://login.nordbank.example/sso?s=1", &mut terminal).unwrap();
        assert_eq!(
            String::from_utf8(terminal).unwrap(),
            "\u{1b}]7301;page;https://login.nordbank.example/sso?s=1\u{7}"
        );
        let mut terminal = Vec::new();
        assert_eq!(
            open("http://login.nordbank.example/", &mut terminal),
            Err("Crake opens only https pages for a sign-in.".into())
        );
        assert!(terminal.is_empty());
    }

    /// /proc/net/tcp as a container shows it: the client's sign-in
    /// listener on 127.0.0.1:29786 (0x745A), a listener on every address,
    /// another on 127.0.0.1 (0x1F90), and a connection.
    fn proc_net_tcp() -> String {
        "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:745A 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 4242 1 0000000000000000 100 0 0 10 0
   1: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 4243 1 0000000000000000 100 0 0 10 0
   2: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 4244 1 0000000000000000 100 0 0 10 0
   3: 0100007F:745A 0100007F:D431 01 00000000:00000000 00:00000000 00000000     0        0 4245 1 0000000000000000 20 4 30 10 -1
".to_owned()
    }

    #[test]
    fn only_loopback_listeners_are_named() {
        assert_eq!(listening(&proc_net_tcp()), [Port(8080), Port(29786)]);
        assert_eq!(listening(""), []);
    }

    #[tokio::test]
    async fn a_connection_is_carried_both_ways() {
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .unwrap();
        let port = Port(listener.local_addr().unwrap().port());
        tokio::spawn(async move {
            let (mut conn, _) = listener.accept().await.unwrap();
            let mut asked = [0u8; 9];
            conn.read_exact(&mut asked).await.unwrap();
            assert_eq!(&asked, b"GET /?c=1");
            conn.write_all(b"signed in").await.unwrap();
        });
        let (mut crake, helper) = tokio::io::duplex(1024);
        let carried = tokio::spawn(carry(port, helper));
        crake.write_all(b"GET /?c=1").await.unwrap();
        crake.shutdown().await.unwrap();
        let mut answer = String::new();
        crake.read_to_string(&mut answer).await.unwrap();
        assert_eq!(answer, "signed in");
        carried.await.unwrap().unwrap();
    }
}
