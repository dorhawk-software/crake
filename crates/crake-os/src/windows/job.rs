//! A job object: the processes in it end when its last handle closes,
//! which Windows does as this process ends, killed or not.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SET_QUOTA, PROCESS_TERMINATE};

use crate::Pid;

pub struct Job(OwnedHandle);

impl Job {
    pub fn new() -> io::Result<Self> {
        // SAFETY: no attributes (not inherited) and no name.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle, ours alone: closed when dropped.
        let job = unsafe { OwnedHandle::from_raw_handle(job) };
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = size_of_val(&limits) as u32;
        // SAFETY: the structure this class takes, of the size given, read
        // during the call only.
        let set = unsafe {
            SetInformationJobObject(
                job.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(job))
    }

    /// Put the process `pid` in, with what it starts from now on.
    pub fn add(&self, pid: Pid) -> io::Result<()> {
        // SAFETY: OpenProcess takes plain values.
        let process = unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid.0) };
        if process.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle, ours alone: closed when dropped.
        let process = unsafe { OwnedHandle::from_raw_handle(process) };
        // SAFETY: both handles are open for the call.
        let added =
            unsafe { AssignProcessToJobObject(self.0.as_raw_handle(), process.as_raw_handle()) };
        if added == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Job;

    #[test]
    fn a_process_ends_with_its_job() {
        let mut cmd = std::process::Command::new("ping");
        cmd.args(["-n", "60", "127.0.0.1"])
            .stdout(std::process::Stdio::null());
        let mut child = cmd.spawn().unwrap();
        let job = Job::new().unwrap();
        job.add(crate::Pid(child.id())).unwrap();
        assert!(child.try_wait().unwrap().is_none(), "still runs");
        let began = std::time::Instant::now();
        drop(job);
        child.wait().unwrap();
        assert!(began.elapsed().as_secs() < 20, "ended with the job");
    }
}
