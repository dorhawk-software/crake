//! The programs craked starts for a tunnel (openconnect, openvpn): in a
//! Windows job, which ends them with craked however craked ends (issue
//! #34; Linux and macOS: `sys/children.rs`).

use std::path::Path;
use std::sync::OnceLock;

use crake_os::Pid;
use crake_os::windows::job::Job;

/// Open while craked runs: Windows closes it as craked ends.
static JOB: OnceLock<Job> = OnceLock::new();

/// Tie a program just started to this craked.
pub fn note(_state: &Path, pid: Pid) -> std::io::Result<()> {
    let job = match JOB.get() {
        Some(job) => job,
        None => {
            let new = Job::new()?;
            JOB.get_or_init(|| new)
        }
    };
    job.add(pid)
}

/// Nothing outlives its craked here.
pub async fn end_left(_state: &Path) -> usize {
    0
}
