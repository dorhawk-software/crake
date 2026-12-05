//! "Download and install": this computer's installer fetched with the
//! system's `curl` (as `versions::fetch`), into Crake's cache, and checked
//! against the release's SHA256SUMS. The check proves the file arrived
//! whole, not who made it: the list comes from the same release (the
//! proposal says so; the Mac's Installer checks the signature).

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::step::Bytes;

/// A SHA-256 sum, as SHA256SUMS writes it: 64 lowercase hex digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sum(pub String);

/// How long curl may take to say a file's size, or to fetch the list.
const ASK_SECS: &str = "20";

/// The folder Crake downloads installers to: its own, emptied before each
/// download and when the person says Not now.
pub fn dir() -> Option<PathBuf> {
    if super::How::here() == super::How::Page {
        return None;
    }
    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("Crake").join("updates"))
    } else {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join("Library/Caches/software.dorhawk.Crake/updates"))
    }
}

/// Removes what an earlier download left.
pub fn clear() {
    if let Some(dir) = dir() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn curl() -> Command {
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args(["--silent", "--fail", "--location"]);
    crate::sys::no_console(&mut cmd);
    cmd
}

/// The file's size, as the server says it (the last response's
/// Content-Length, after GitHub's redirect).
pub fn size_of(url: &str) -> Option<Bytes> {
    let out = curl()
        .args(["--head", "--max-time", ASK_SECS, url])
        .output()
        .ok()?;
    out.status.success().then_some(())?;
    length_in(&String::from_utf8_lossy(&out.stdout))
}

/// The last Content-Length among the headers of every response.
fn length_in(headers: &str) -> Option<Bytes> {
    headers
        .lines()
        .filter_map(|l| l.split_once(':'))
        .filter(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
        .filter_map(|(_, value)| value.trim().parse().ok())
        .next_back()
        .map(Bytes)
}

/// Starts fetching `url` into the file `name` in `dir`.
// practices-allow types: the release's file name, as versions::installer gives it
pub fn start(url: &str, dir: &Path, name: &str) -> std::io::Result<Child> {
    std::fs::create_dir_all(dir)?;
    curl()
        .arg("--output")
        .arg(dir.join(name))
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

/// The release's list, as text.
pub fn list(url: &str) -> Option<String> {
    let out = curl().args(["--max-time", ASK_SECS, url]).output().ok()?;
    out.status.success().then_some(())?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The sum SHA256SUMS lists for the file `name` (`sha256sum`'s lines:
/// the sum, a space, a space or `*`, the name).
// practices-allow types: the release's file name, as versions::installer gives it
pub fn listed(list: &str, name: &str) -> Option<Sum> {
    list.lines().find_map(|line| {
        let (sum, file) = line.split_once(' ')?;
        let file = file.trim_start_matches([' ', '*']);
        (file == name).then(|| Sum(sum.to_owned()))
    })
}

/// Whether `file` is the file SHA256SUMS lists as `name`: a file it
/// doesn't list, or one that can't be read, isn't.
// practices-allow types: the release's file name, as versions::installer gives it
pub fn matches(list: &str, name: &str, file: &Path) -> bool {
    let Some(listed) = listed(list, name) else {
        return false;
    };
    sum_of(file).is_ok_and(|sum| sum == listed)
}

/// The file's SHA-256 sum.
pub fn sum_of(file: &Path) -> std::io::Result<Sum> {
    let bytes = std::fs::read(file)?;
    let digest = ring::digest::digest(&ring::digest::SHA256, &bytes);
    Ok(Sum(digest
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_is_the_last_responses() {
        let headers = "HTTP/2 302\r\ncontent-length: 0\r\nlocation: https://x.example/f\r\n\r\n\
                       HTTP/2 200\r\nContent-Length: 37812345\r\n\r\n";
        assert_eq!(length_in(headers), Some(Bytes(37_812_345)));
        assert_eq!(length_in("HTTP/2 200\r\n\r\n"), None);
    }

    #[test]
    fn the_list_names_each_file_once() {
        let list = "1111  crake-setup-0.21.0.exe\n\
                    aaaa *Crake-0.21.0.pkg\n\
                    2222  crake-setup-0.21.0-arm64.exe\n";
        assert_eq!(
            listed(list, "crake-setup-0.21.0.exe"),
            Some(Sum("1111".into()))
        );
        assert_eq!(listed(list, "Crake-0.21.0.pkg"), Some(Sum("aaaa".into())));
        assert_eq!(listed(list, "crake-0.21.0.deb"), None);
    }

    #[test]
    fn only_the_file_the_list_names_is_whole() {
        let dir = std::env::temp_dir().join(format!("crake-whole-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Crake-0.21.0.pkg");
        std::fs::write(&file, b"abc").unwrap();
        // "abc"'s sum (FIPS 180-2), as sha256sum lists it.
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let list = format!("{abc}  Crake-0.21.0.pkg\n");
        assert!(matches(&list, "Crake-0.21.0.pkg", &file));
        std::fs::write(&file, b"abd").unwrap();
        assert!(!matches(&list, "Crake-0.21.0.pkg", &file), "not whole");
        assert!(
            !matches(&list, "crake-setup-0.21.0.exe", &file),
            "not listed"
        );
        assert!(
            !matches(&list, "Crake-0.21.0.pkg", &dir.join("gone")),
            "not there"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_files_sum_is_sha256() {
        let dir = std::env::temp_dir().join(format!("crake-sum-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("f");
        std::fs::write(&file, b"abc").unwrap();
        let sum = sum_of(&file).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // FIPS 180-2's example for "abc".
        assert_eq!(
            sum.0,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
