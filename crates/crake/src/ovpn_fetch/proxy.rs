//! The https proxy the system's settings name, passed to curl, which reads
//! only its environment's (`https_proxy`, honoured as it is). A proxy a PAC
//! script picks isn't followed (ovpn-from-address.html, "The fetch").

/// A proxy for curl's `--proxy`, and the hosts that go around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proxy {
    pub url: String,
    // practices-allow types: curl's --noproxy list, as curl takes it
    pub except: Vec<String>,
}

/// The system's https proxy, or None (none, a PAC script, or one curl
/// already takes from its environment).
pub fn system() -> Option<Proxy> {
    if ["https_proxy", "HTTPS_PROXY", "all_proxy", "ALL_PROXY"]
        .iter()
        .any(|v| std::env::var_os(v).is_some_and(|v| !v.is_empty()))
    {
        return None;
    }
    asked()
}

#[cfg(target_os = "macos")]
fn asked() -> Option<Proxy> {
    from_scutil(&said("scutil", &["--proxy"]))
}

#[cfg(windows)]
fn asked() -> Option<Proxy> {
    from_registry(&said(
        "reg",
        &[
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
        ],
    ))
}

#[cfg(target_os = "linux")]
fn asked() -> Option<Proxy> {
    from_gsettings(&said(
        "gsettings",
        &["list-recursively", "org.gnome.system.proxy"],
    ))
    .or_else(|| {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config"))
            })?;
        from_kioslaverc(&std::fs::read_to_string(config.join("kioslaverc")).ok()?)
    })
}

/// What a command prints; nothing when it isn't there.
// practices-allow types: a command line
fn said(program: &str, args: &[&str]) -> String {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).stdin(std::process::Stdio::null());
    crate::sys::no_console(&mut cmd);
    cmd.output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// `http://host:port`, as curl takes a proxy.
// practices-allow types: a host and its port, each as the settings write it
fn url(host: &str, port: Option<&str>) -> String {
    let host = host.trim();
    let host = if host.contains("://") {
        host.to_owned()
    } else {
        format!("http://{host}")
    };
    // practices-allow types: "0", the settings' word for no port
    match port.map(str::trim).filter(|p| !p.is_empty() && *p != "0") {
        Some(port) => format!("{host}:{port}"),
        None => host,
    }
}

/// The hosts that skip the proxy, as curl's `--noproxy` takes them:
/// `*.local` is `.local`; Windows' `<local>` and anything else with a
/// star inside left out.
// practices-allow types: curl's --noproxy list, as curl takes it
fn except<'a>(hosts: impl Iterator<Item = &'a str>) -> Vec<String> {
    hosts
        .map(|h| h.trim().trim_matches(['\'', '"']))
        .map(|h| h.strip_prefix('*').unwrap_or(h))
        .filter(|h| !h.is_empty() && !h.contains(['*', '<']))
        .map(str::to_owned)
        .collect()
}

/// macOS: `scutil --proxy`.
#[cfg(any(target_os = "macos", test))]
pub fn from_scutil(text: &str) -> Option<Proxy> {
    let value = |key: &str| {
        text.lines()
            .filter_map(|l| l.trim().split_once(" : "))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim().to_owned())
    };
    if value("HTTPSEnable").as_deref() != Some("1") {
        return None;
    }
    let host = value("HTTPSProxy")?;
    let mut in_list = false;
    let mut listed = Vec::new();
    for line in text.lines().map(str::trim) {
        // practices-allow types: scutil's own key and closing brace
        if line.starts_with("ExceptionsList") {
            in_list = true;
        // practices-allow types: scutil's own closing brace
        } else if in_list && line == "}" {
            in_list = false;
        } else if in_list && let Some((_, host)) = line.split_once(" : ") {
            listed.push(host);
        }
    }
    Some(Proxy {
        url: url(&host, value("HTTPSPort").as_deref()),
        except: except(listed.into_iter()),
    })
}

/// Windows: `reg query` of the user's Internet Settings.
#[cfg(any(windows, test))]
pub fn from_registry(text: &str) -> Option<Proxy> {
    let value = |name: &str| {
        text.lines().find_map(|l| {
            let mut words = l.split_whitespace();
            (words.next()? == name).then(|| words.skip(1).collect::<Vec<_>>().join(" "))
        })
    };
    if value("ProxyEnable").as_deref() != Some("0x1") {
        return None;
    }
    let server = value("ProxyServer")?;
    // "proxy:8080" for everything, or "http=a:80;https=b:443".
    let https = if server.contains('=') {
        server
            .split(';')
            .find_map(|p| p.trim().strip_prefix("https="))?
            .to_owned()
    } else {
        server
    };
    Some(Proxy {
        url: url(&https, None),
        except: except(value("ProxyOverride").unwrap_or_default().split(';')),
    })
}

/// GNOME: `gsettings list-recursively org.gnome.system.proxy`.
#[cfg(any(target_os = "linux", test))]
pub fn from_gsettings(text: &str) -> Option<Proxy> {
    let value = |schema: &str, key: &str| {
        text.lines().find_map(|l| {
            let rest = l.strip_prefix(schema)?.strip_prefix(' ')?;
            let value = rest.strip_prefix(key)?.strip_prefix(' ')?;
            Some(value.trim().to_owned())
        })
    };
    let schema = "org.gnome.system.proxy";
    if value(schema, "mode").as_deref() != Some("'manual'") {
        return None;
    }
    let https = format!("{schema}.https");
    let host = value(&https, "host")?;
    let host = host.trim_matches('\'');
    if host.is_empty() {
        return None;
    }
    let ignored = value(schema, "ignore-hosts").unwrap_or_default();
    Some(Proxy {
        url: url(host, value(&https, "port").as_deref()),
        except: except(ignored.trim_matches(['[', ']']).split(',')),
    })
}

/// KDE: `kioslaverc`'s [Proxy Settings], set by hand (ProxyType=1).
#[cfg(any(target_os = "linux", test))]
pub fn from_kioslaverc(text: &str) -> Option<Proxy> {
    let value = |key: &str| {
        text.lines()
            .filter_map(|l| l.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim().to_owned())
    };
    if value("ProxyType").as_deref() != Some("1") {
        return None;
    }
    // "http://proxy 8080" or "http://proxy:8080".
    let https = value("httpsProxy").filter(|v| !v.is_empty())?;
    let (host, port) = match https.split_once(' ') {
        Some((host, port)) => (host.to_owned(), Some(port.to_owned())),
        None => (https, None),
    };
    Some(Proxy {
        url: url(&host, port.as_deref()),
        except: except(value("NoProxyFor").unwrap_or_default().split(',')),
    })
}
