//! Handles taken over from another process: craked (the service, as
//! SYSTEM) takes the ends of docker's pipes from the app that started it,
//! the caller D-Bus vouched for, as Unix passes a descriptor.

use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::{DUPLICATE_SAME_ACCESS, DuplicateHandle};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcess, PROCESS_DUP_HANDLE};

/// The handle `handle` of the process `pid`, as one of this process's own.
pub fn take_from(
    // practices-allow types: a process's id, as Windows and D-Bus give it
    pid: u32,
    // practices-allow types: a handle's value in that process, as D-Bus carries it
    handle: u64,
) -> io::Result<OwnedHandle> {
    let theirs = std::ptr::with_exposed_provenance_mut(
        usize::try_from(handle).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?,
    );
    // SAFETY: OpenProcess takes plain values.
    let process = unsafe { OpenProcess(PROCESS_DUP_HANDLE, 0, pid) };
    if process.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: a new handle, ours alone: closed when dropped.
    let process = unsafe { OwnedHandle::from_raw_handle(process) };
    let mut ours = std::ptr::null_mut();
    // SAFETY: `process` is open with PROCESS_DUP_HANDLE; `theirs` is only
    // looked up in it (a wrong one fails); `ours` is written.
    let ok = unsafe {
        DuplicateHandle(
            std::os::windows::io::AsRawHandle::as_raw_handle(&process),
            theirs,
            GetCurrentProcess(),
            &raw mut ours,
            0,
            0,
            DUPLICATE_SAME_ACCESS,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the duplicate is new, ours alone.
    Ok(unsafe { OwnedHandle::from_raw_handle(ours) })
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::os::windows::io::AsRawHandle;

    use super::*;

    #[test]
    fn a_pipe_s_end_taken_over_reads_what_was_written() {
        let (read, mut write) = std::io::pipe().unwrap();
        let handle = read.as_raw_handle().expose_provenance() as u64;
        let mut taken = std::fs::File::from(take_from(std::process::id(), handle).unwrap());
        drop(read);
        write.write_all(b"hi").unwrap();
        drop(write);
        let mut got = String::new();
        taken.read_to_string(&mut got).unwrap();
        assert_eq!(got, "hi");
    }

    #[test]
    fn a_handle_the_process_does_not_have_is_refused() {
        assert!(take_from(std::process::id(), 0xdead_beec).is_err());
    }
}
