//! The proxy this user's programs take, for a report: a proxy, or a file
//! that picks one (PAC), sends a browser's requests somewhere before Crake
//! sees them.

use std::process::{Command, Stdio};
use std::time::Duration;

use crake_proto::report::Part;

/// How long one command may take.
const LIMIT: Duration = Duration::from_secs(5);

/// The system's settings, those that say a proxy.
pub async fn part() -> Part {
    let text = said(&system().await);
    Part::new("Proxy", text.lines().map(str::to_owned))
}

#[cfg(target_os = "macos")]
async fn system() -> String {
    let mut scutil = Command::new("scutil");
    scutil.arg("--proxy");
    run(scutil).await
}

#[cfg(windows)]
async fn system() -> String {
    let mut user = Command::new("reg");
    user.arg("query")
        .arg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings");
    let mut services = Command::new("netsh");
    services.arg("winhttp").arg("show").arg("proxy");
    run(user).await + &run(services).await
}

#[cfg(target_os = "linux")]
async fn system() -> String {
    let mut gnome = Command::new("gsettings");
    gnome.arg("list-recursively").arg("org.gnome.system.proxy");
    let mut text = run(gnome).await;
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config")));
    if let Some(config) = config {
        // KDE's.
        text += &std::fs::read_to_string(config.join("kioslaverc")).unwrap_or_default();
    }
    for (name, value) in std::env::vars_os() {
        let (name, value) = (name.to_string_lossy(), value.to_string_lossy());
        if name.to_lowercase().ends_with("_proxy") {
            text += &format!("\n{name}={value}");
        }
    }
    text
}

/// What a command says; nothing when it isn't there or takes too long.
pub(crate) async fn run(mut command: Command) -> String {
    command.stdin(Stdio::null()).stderr(Stdio::null());
    crate::sys::no_console(&mut command);
    let mut command = tokio::process::Command::from(command);
    command.kill_on_drop(true);
    match tokio::time::timeout(LIMIT, command.output()).await {
        Ok(Ok(out)) => String::from_utf8_lossy(&out.stdout).into_owned(),
        _ => String::new(),
    }
}

/// The lines of `text` that say a proxy.
fn said(text: &str) -> String {
    let mut kept = String::new();
    for line in text.lines().filter(|l| says(l)) {
        kept += line.trim();
        kept.push('\n');
    }
    kept
}

/// It says a proxy: not who signs in to it, nor the hosts it's
/// passed by for.
fn says(text: &str) -> bool {
    let line = text.to_lowercase();
    let has = |word| line.contains(word);
    let said = has("proxy") || has("autoconfigurl") || has("enable : ");
    let left_out = has("user")
        || has("authentication")
        || has("ignore-hosts")
        || has("bypass")
        || has("override")
        || has("noproxy")
        || has("no_proxy");
    said && !left_out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_systems_proxy_is_said_and_never_who_signs_in_to_it() {
        let mac = "<dictionary> {
  ExceptionsList : <array> {
    0 : *.acme.internal
  }
  HTTPEnable : 1
  HTTPProxy : 192.0.2.8
  HTTPUser : jane
  ProxyAutoConfigEnable : 1
}";
        assert_eq!(
            said(mac),
            "HTTPEnable : 1\nHTTPProxy : 192.0.2.8\nProxyAutoConfigEnable : 1\n"
        );
        let windows = r"    ProxyEnable    REG_DWORD    0x1
    ProxyServer    REG_SZ    192.0.2.8:3128
    ProxyOverride    REG_SZ    *.acme.internal
    AutoConfigURL    REG_SZ    http://wpad.example/wpad.dat
    User Agent    REG_SZ    Mozilla
    EnableHttp1_1    REG_DWORD    0x1";
        assert_eq!(
            said(windows),
            "ProxyEnable    REG_DWORD    0x1\n\
             ProxyServer    REG_SZ    192.0.2.8:3128\n\
             AutoConfigURL    REG_SZ    http://wpad.example/wpad.dat\n"
        );
        let linux = "org.gnome.system.proxy mode 'auto'
org.gnome.system.proxy ignore-hosts ['localhost', '10.40.0.0/16']
org.gnome.system.proxy.http authentication-user 'jane'
no_proxy=git.acme.internal
https_proxy=http://192.0.2.8:3128";
        assert_eq!(
            said(linux),
            "org.gnome.system.proxy mode 'auto'\nhttps_proxy=http://192.0.2.8:3128\n"
        );
    }

    #[test]
    fn a_command_that_isnt_there_says_nothing() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let missing = Command::new("crake-no-such-command");
        assert_eq!(runtime.block_on(run(missing)), "");
        // This system's own, whatever it says.
        assert_eq!(runtime.block_on(part()).title, "Proxy");
    }
}
