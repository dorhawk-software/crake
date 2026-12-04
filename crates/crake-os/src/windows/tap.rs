//! A tap-windows6 adapter in TUN mode (IP packets, no Ethernet), opened by
//! craked for a tunnel through another machine as openconnect opens its
//! own: the adapter's device file, set to TUN with the adapter's address
//! and network and mask 0.0.0.0 (so the driver answers ARP for every IPv4
//! address, `iphelper.rs`), its media connected; then read and written
//! with overlapped I/O, each call waiting for its own result, so one
//! thread reads while another writes.

use std::io;
use std::net::Ipv4Addr;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::{
    ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::NetworkManagement::IpHelper::ConvertInterfaceLuidToGuid;
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_SYSTEM, FILE_FLAG_OVERLAPPED, OPEN_EXISTING, ReadFile, WriteFile,
};
use windows_sys::Win32::System::IO::{
    CancelIoEx, DeviceIoControl, GetOverlappedResult, OVERLAPPED,
};
use windows_sys::Win32::System::Threading::CreateEventW;
use windows_sys::core::GUID;

/// CTL_CODE's device type for drivers like tap-windows6's.
const FILE_DEVICE_UNKNOWN: u32 = 0x22;
/// Where CTL_CODE puts the device type and the function.
const DEVICE_SHIFT: u32 = 16;
const FUNCTION_SHIFT: u32 = 2;

/// What craked asks of tap-windows6: its TAP_WIN_IOCTL_ functions
/// (`tap-windows.h`), each sent as CTL_CODE makes it, METHOD_BUFFERED and
/// FILE_ANY_ACCESS (0).
#[derive(Clone, Copy)]
enum Control {
    SetMediaStatus = 6,
    ConfigTun = 10,
}

impl Control {
    const fn code(self) -> u32 {
        (FILE_DEVICE_UNKNOWN << DEVICE_SHIFT) | ((self as u32) << FUNCTION_SHIFT)
    }
}

/// The most a control answers (CONFIG_TUN's three addresses, echoed).
const ANSWER_WORDS: usize = 3;

/// A tap-windows6 adapter, open in TUN mode: closed when dropped.
pub struct Tap(OwnedHandle);

/// What one thread waits on for its own calls' results.
pub struct Event(OwnedHandle);

impl Event {
    pub fn new() -> io::Result<Self> {
        // SAFETY: a manual-reset event, unnamed, no security attributes.
        let made = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
        if made.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle, ours alone.
        Ok(Self(unsafe { OwnedHandle::from_raw_handle(made) }))
    }
}

impl Tap {
    /// The adapter named `name` (made with tapctl, `root\tap0901`), in TUN mode
    /// with `address`.
    pub fn open(name: &str, address: Ipv4Addr) -> io::Result<Self> {
        let luid = crate::windows::iphelper::luid(name)?;
        // SAFETY: an all-zero GUID is valid; Windows writes it.
        let mut guid: GUID = unsafe { std::mem::zeroed() };
        // SAFETY: the LUID read, the GUID written, both ours for the call.
        let err = unsafe { ConvertInterfaceLuidToGuid(&raw const luid, &raw mut guid) };
        if err != 0 {
            return Err(io::Error::from_raw_os_error(err as i32));
        }
        // practices-allow types: a wide string, as Windows takes it
        let path: Vec<u16> = format!(r"\\.\Global\{}.tap", braced(&guid))
            .encode_utf16()
            .chain([0])
            .collect();
        // SAFETY: a NUL-terminated path; no security attributes or template.
        let opened = unsafe {
            CreateFileW(
                path.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_SYSTEM | FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if opened == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle, ours alone.
        let tap = Self(unsafe { OwnedHandle::from_raw_handle(opened) });
        let event = Event::new()?;
        // Its address, then network and mask 0.0.0.0, in network order.
        let tun = [u32::from_ne_bytes(address.octets()), 0, 0];
        tap.control(&event, Control::ConfigTun, &tun)?;
        tap.control(&event, Control::SetMediaStatus, &[1])?;
        Ok(tap)
    }

    /// The next packet into `buf`: its length. Waits for one.
    pub fn read(&self, event: &Event, buf: &mut [u8]) -> io::Result<usize> {
        let len = buf.len() as u32;
        self.wait(event, |handle, overlapped| {
            // SAFETY: `buf` holds `len` bytes and outlives the call, which
            // `wait` waits for.
            unsafe {
                ReadFile(
                    handle,
                    buf.as_mut_ptr(),
                    len,
                    std::ptr::null_mut(),
                    overlapped,
                )
            }
        })
    }

    /// `packet` to the adapter: what it took.
    // practices-allow types: bytes, as the driver reads them
    pub fn write(&self, event: &Event, packet: &[u8]) -> io::Result<usize> {
        let len = packet.len() as u32;
        self.wait(event, |handle, overlapped| {
            // SAFETY: `packet` holds `len` bytes and outlives the call, which
            // `wait` waits for.
            unsafe {
                WriteFile(
                    handle,
                    packet.as_ptr(),
                    len,
                    std::ptr::null_mut(),
                    overlapped,
                )
            }
        })
    }

    /// Every call waiting on the adapter ends now, failed.
    pub fn cancel(&self) {
        // SAFETY: our handle; no OVERLAPPED: every call of this process on it.
        unsafe { CancelIoEx(self.0.as_raw_handle(), std::ptr::null()) };
    }

    fn control(
        &self,
        event: &Event,
        asked: Control,
        // practices-allow types: the driver's input, words as it reads them
        input: &[u32],
    ) -> io::Result<usize> {
        let code = asked.code();
        let len = size_of_val(input) as u32;
        // Room for what a control answers; craked's ask for nothing back.
        let mut output = [0u32; ANSWER_WORDS];
        let room = size_of_val(&output) as u32;
        self.wait(event, |handle, overlapped| {
            // SAFETY: `input` and `output` hold the sizes given and outlive
            // the call, which `wait` waits for.
            unsafe {
                DeviceIoControl(
                    handle,
                    code,
                    input.as_ptr().cast(),
                    len,
                    output.as_mut_ptr().cast(),
                    room,
                    std::ptr::null_mut(),
                    overlapped,
                )
            }
        })
    }

    /// `start` begun with an OVERLAPPED of `event`'s, then its result.
    fn wait(
        &self,
        event: &Event,
        start: impl FnOnce(HANDLE, *mut OVERLAPPED) -> i32,
    ) -> io::Result<usize> {
        let handle = self.0.as_raw_handle();
        // SAFETY: an all-zero OVERLAPPED is valid (offset 0).
        let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
        overlapped.hEvent = event.0.as_raw_handle();
        if start(handle, &raw mut overlapped) == 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() != i32::try_from(ERROR_IO_PENDING).ok() {
                return Err(e);
            }
        }
        let mut done = 0u32;
        // SAFETY: `overlapped` stays here until the call is over: this
        // waits for it (bWait).
        if unsafe { GetOverlappedResult(handle, &raw const overlapped, &raw mut done, 1) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(done as usize)
    }
}

/// A GUID as the device's path writes it: {XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}.
fn braced(guid: &GUID) -> String {
    let [a, b, c, d, e, f, g, h] = guid.data4;
    format!(
        "{{{:08X}-{:04X}-{:04X}-{a:02X}{b:02X}-{c:02X}{d:02X}{e:02X}{f:02X}{g:02X}{h:02X}}}",
        guid.data1, guid.data2, guid.data3
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guid_reads_as_the_device_path_writes_it() {
        let guid = GUID {
            data1: 0x1234_abcd,
            data2: 0x0a0b,
            data3: 0xc0de,
            data4: [1, 2, 3, 4, 5, 6, 0xfe, 0xff],
        };
        assert_eq!(braced(&guid), "{1234ABCD-0A0B-C0DE-0102-03040506FEFF}");
    }

    #[test]
    fn tap_windows6_s_control_codes() {
        assert_eq!(Control::SetMediaStatus.code(), 0x0022_0018);
        assert_eq!(Control::ConfigTun.code(), 0x0022_0028);
    }
}
