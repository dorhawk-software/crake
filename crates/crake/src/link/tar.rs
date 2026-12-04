//! A tar of one runnable file, the helper's image as `docker import`
//! takes it. The ustar format is written here and only here.

/// A tar's blocks.
const BLOCK: usize = 512;
/// The file's permissions: runnable by anyone.
const RUNNABLE: u32 = 0o755;

// Where each field of a ustar header starts (POSIX.1-2001, pax's "ustar"
// format); numbers are octal text ending in NUL.
const NAME_AT: usize = 0;
const MODE_AT: usize = 100;
const OWNER_AT: usize = 108;
const GROUP_AT: usize = 116;
const SIZE_AT: usize = 124;
const TIME_AT: usize = 136;
/// The checksum, counted as spaces while it's summed; it ends where the
/// file's kind starts.
const SUM_AT: usize = 148;
const KIND_AT: usize = 156;
const MAGIC_AT: usize = 257;
const VERSION_AT: usize = 263;

/// A tar archive, whole.
// practices-allow types: bytes, as the tar format writes them
pub struct Tar(pub Vec<u8>);

impl Tar {
    /// A tar holding one runnable file `name` at its root.
    // practices-allow types: bytes, as the tar format writes them
    pub fn one_file(name: &str, bytes: &[u8]) -> Self {
        let mut tar = header(name, bytes.len());
        tar.extend_from_slice(bytes);
        tar.resize(tar.len().next_multiple_of(BLOCK), 0);
        // The end: two empty blocks.
        tar.resize(tar.len() + 2 * BLOCK, 0);
        Self(tar)
    }
}

// practices-allow types: bytes, as the tar format writes them
fn header(name: &str, size: usize) -> Vec<u8> {
    let mut h = vec![0u8; BLOCK];
    // practices-allow types: bytes, as the tar format writes them
    let mut put = |at: usize, value: &[u8]| h[at..at + value.len()].copy_from_slice(value);
    put(NAME_AT, name.as_bytes());
    put(MODE_AT, format!("{RUNNABLE:07o}\0").as_bytes());
    put(OWNER_AT, b"0000000\0");
    put(GROUP_AT, b"0000000\0");
    put(SIZE_AT, format!("{size:011o}\0").as_bytes());
    put(TIME_AT, b"00000000000\0");
    put(SUM_AT, b"        ");
    put(KIND_AT, b"0");
    put(MAGIC_AT, b"ustar\0");
    put(VERSION_AT, b"00");
    let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
    h[SUM_AT..KIND_AT].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    const NAME: &str = "crake-link";

    #[test]
    fn the_system_tar_reads_the_file_back_runnable() {
        let bytes = b"#!/bin/sh\necho helper\n".repeat(40);
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("helper.tar");
        std::fs::write(&archive, Tar::one_file(NAME, &bytes).0).unwrap();
        let listed = Command::new("tar")
            .arg("-tvf")
            .arg(&archive)
            .output()
            .unwrap();
        let listed = String::from_utf8_lossy(&listed.stdout);
        assert!(listed.contains("-rwxr-xr-x"), "{listed}");
        assert!(listed.contains(&bytes.len().to_string()), "{listed}");
        assert!(listed.trim_end().ends_with(NAME), "{listed}");
        let out = dir.path().join("out");
        std::fs::create_dir(&out).unwrap();
        let unpacked = Command::new("tar")
            .arg("-xf")
            .arg(&archive)
            .arg("-C")
            .arg(&out)
            .status()
            .unwrap();
        assert!(unpacked.success());
        assert_eq!(std::fs::read(out.join(NAME)).unwrap(), bytes);
    }

    #[test]
    fn a_tar_is_whole_blocks() {
        for size in [0, 1, BLOCK, BLOCK + 1] {
            let tar = Tar::one_file(NAME, &vec![7; size]).0;
            assert_eq!(
                tar.len(),
                BLOCK + size.next_multiple_of(BLOCK) + 2 * BLOCK,
                "{size}"
            );
        }
    }
}
