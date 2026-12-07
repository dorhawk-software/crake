use super::curl::{args, outcome};
use super::proxy::{Proxy, from_gsettings, from_kioslaverc, from_registry, from_scutil};
use super::*;

const PROFILE: &str = "client\nremote gw.initech.example 1194\n<ca>\nx\n</ca>\n";

fn address(typed: &str) -> Address {
    Address::parse(typed).expect("an address")
}

fn host(name: &str) -> Host {
    Host(name.into())
}

/// curl's output: the body, then the facts --write-out prints.
// practices-allow types: curl's --write-out facts, in the order it prints them
fn printed(body: &str, url: &str, content_type: &str, status: u16) -> Vec<u8> {
    format!("{body}\n@@crake-fetch@@\n{url}\n{content_type}\n{status}\n").into_bytes()
}

#[test]
fn an_address_is_https_and_names_its_server() {
    let a = address("  https://vpn.initech.example/assets/client.ovpn ");
    assert_eq!(a.host, host("vpn.initech.example"));
    assert_eq!(a.whole, "https://vpn.initech.example/assets/client.ovpn");
    assert_eq!(a.file_name(), "client");
    // Someone's name and password, and a port, are never the host shown.
    let a = address("HTTPS://me:secret@vpn.initech.example:8443/c.ovpn?token=abc#x");
    assert_eq!(a.host, host("vpn.initech.example"));
    assert_eq!(a.file_name(), "c");
    assert_eq!(
        address("https://[2001:db8::1]:8443/p.ovpn").host,
        host("[2001:db8::1]")
    );
}

#[test]
fn only_https_is_taken() {
    let said = Address::parse("http://vpn.initech.example/client.ovpn").unwrap_err();
    assert!(said.contains("https addresses only"), "{said}");
    let said = Address::parse("vpn.initech.example/client.ovpn").unwrap_err();
    assert!(said.contains("starting with https://"), "{said}");
    assert_eq!(
        Address::parse("https:///client.ovpn").unwrap_err(),
        "That address names no server."
    );
}

#[test]
fn curl_reads_no_settings_of_its_own_and_takes_https_only() {
    let a = args("https://vpn.initech.example/client.ovpn", None, None);
    assert_eq!(a[0], "-q", "-q must come first, or curl reads .curlrc");
    let pair = |flag: &str| {
        let i = a
            .iter()
            .position(|x| x == flag)
            .unwrap_or_else(|| panic!("{flag} missing: {a:?}"));
        a[i + 1].clone()
    };
    assert_eq!(pair("--proto"), "=https");
    assert_eq!(pair("--proto-redir"), "=https");
    assert_eq!(pair("--max-filesize"), "1048576");
    assert_eq!(pair("--max-redirs"), "5");
    assert_eq!(pair("--max-time"), "20");
    assert_eq!(a.last().unwrap(), "https://vpn.initech.example/client.ovpn");
    // practices-allow types: curl's own flags
    assert!(!a.iter().any(|x| x == "--proxy" || x == "--cacert"));
}

#[test]
fn a_proxy_and_roots_are_passed() {
    let proxy = Proxy {
        url: "http://proxy.initech.example:8080".into(),
        except: vec![".internal".into(), "localhost".into()],
    };
    let a = args(
        "https://x.example/p.ovpn",
        Some(&proxy),
        Some(std::path::Path::new("/r.pem")),
    );
    let joined = a.join(" ");
    assert!(
        joined.contains("--proxy http://proxy.initech.example:8080"),
        "{joined}"
    );
    assert!(joined.contains("--noproxy .internal,localhost"), "{joined}");
    assert!(joined.contains("--cacert /r.pem"), "{joined}");
}

#[test]
fn what_came_back_is_read() {
    let asked = host("vpn.initech.example");
    let out = printed(
        PROFILE,
        "https://files.initech.example/c.ovpn",
        "application/x-openvpn-profile",
        200,
    );
    let answer = outcome(&asked, Some(0), &out).unwrap();
    assert_eq!(answer.body, PROFILE.as_bytes());
    assert!(!answer.html);
    // After a redirect, the server it came from.
    assert_eq!(answer.host, Some(host("files.initech.example")));
    let got = read(&asked, answer).unwrap();
    assert_eq!(got.remote, "gw.initech.example");
    assert_eq!(got.from, host("files.initech.example"));
}

#[test]
fn a_sign_in_page_is_a_web_page() {
    let asked = host("vpn.initech.example");
    let page = printed(
        "<html><body>Sign in</body></html>",
        "https://vpn.initech.example/login",
        "text/html; charset=utf-8",
        200,
    );
    let answer = outcome(&asked, Some(0), &page).unwrap();
    let not = read(&asked, answer).unwrap_err();
    assert_eq!(not, NotTaken::WebPage(asked.clone()));
    assert!(not.browser_helps());
    assert_eq!(
        not.said(),
        "vpn.initech.example sent a web page, not a profile. It may want you to sign in first: get the profile in your browser, then import the file."
    );
    // Called something else, but a page all the same.
    let page = printed(
        "\n  <!DOCTYPE html><html></html>",
        "https://vpn.initech.example/c.ovpn",
        "application/octet-stream",
        200,
    );
    let answer = outcome(&asked, Some(0), &page).unwrap();
    assert_eq!(read(&asked, answer).unwrap_err(), NotTaken::WebPage(asked));
}

#[test]
fn a_profile_that_names_a_file_is_refused_by_that_file() {
    let asked = host("vpn.initech.example");
    let out = printed(
        "client\nremote gw.initech.example\nca ca.crt\n",
        "https://vpn.initech.example/c.ovpn",
        "",
        200,
    );
    let not = read(&asked, outcome(&asked, Some(0), &out).unwrap()).unwrap_err();
    assert_eq!(not, NotTaken::NeedsFile("ca.crt".into()));
    assert_eq!(
        not.said(),
        "The profile needs ca.crt, a file Crake can\u{2019}t get from an address. Get both in your browser, then import the file."
    );
}

#[test]
fn a_profile_craked_wont_run_says_why() {
    let asked = host("vpn.initech.example");
    let out = printed(
        "client\nremote gw.initech.example\n<ca>\nx\n</ca>\nplugin /usr/lib/x.so\n",
        "https://vpn.initech.example/c.ovpn",
        "",
        200,
    );
    let NotTaken::Said(said) = read(&asked, outcome(&asked, Some(0), &out).unwrap()).unwrap_err()
    else {
        panic!("a refusal said in words");
    };
    assert!(
        said.contains("the profile from vpn.initech.example"),
        "{said}"
    );
}

#[test]
fn curls_failures_are_said() {
    let asked = host("vpn.initech.example");
    let at = |code: i32, status: u16| {
        outcome(
            &asked,
            Some(code),
            &printed("", "https://vpn.initech.example/c.ovpn", "", status),
        )
        .unwrap_err()
    };
    assert_eq!(at(22, 403), NotTaken::TurnedDown(asked.clone()));
    assert_eq!(at(22, 401), NotTaken::TurnedDown(asked.clone()));
    assert_eq!(at(60, 0), NotTaken::Untrusted(asked.clone()));
    assert_eq!(at(51, 0), NotTaken::Untrusted(asked.clone()));
    let said = |n: NotTaken| n.said();
    assert!(said(at(22, 404)).contains("answered 404"));
    assert!(said(at(63, 0)).contains("more than 1 MB"));
    assert!(said(at(1, 0)).contains("isn\u{2019}t https"));
    assert!(said(at(6, 0)).contains("can\u{2019}t find vpn.initech.example"));
    assert!(said(at(28, 0)).contains("within 20 seconds"));
    assert!(said(at(99, 0)).contains("curl ended with 99"));
    assert!(
        said(at(60, 0)).contains("doesn\u{2019}t trust vpn.initech.example\u{2019}s certificate")
    );
    // Killed before it ended.
    assert!(said(outcome(&asked, None, b"").unwrap_err()).contains("stopped"));
    // More than Crake reads, even where curl's limit didn't hold.
    let big = vec![b'#'; LARGEST + 1];
    assert!(said(outcome(&asked, Some(0), &big).unwrap_err()).contains("more than 1 MB"));
}

#[test]
fn macos_proxy() {
    let on = "<dictionary> {\n  ExceptionsList : <array> {\n    0 : *.local\n    1 : 169.254/16\n    2 : *.internal\n  }\n  HTTPEnable : 0\n  HTTPSEnable : 1\n  HTTPSPort : 3128\n  HTTPSProxy : proxy.initech.example\n}\n";
    assert_eq!(
        from_scutil(on),
        Some(Proxy {
            url: "http://proxy.initech.example:3128".into(),
            except: vec![".local".into(), "169.254/16".into(), ".internal".into()],
        })
    );
    assert_eq!(from_scutil("<dictionary> {\n  HTTPSEnable : 0\n}\n"), None);
    // A PAC script isn't followed.
    assert_eq!(
        from_scutil("<dictionary> {\n  ProxyAutoConfigEnable : 1\n}\n"),
        None
    );
}

#[test]
fn windows_proxy() {
    let one = "\nHKEY_CURRENT_USER\\Software\\...\n    ProxyEnable    REG_DWORD    0x1\n    ProxyServer    REG_SZ    proxy.initech.example:8080\n    ProxyOverride    REG_SZ    *.internal;<local>\n";
    assert_eq!(
        from_registry(one),
        Some(Proxy {
            url: "http://proxy.initech.example:8080".into(),
            except: vec![".internal".into()],
        })
    );
    let per = "    ProxyEnable    REG_DWORD    0x1\n    ProxyServer    REG_SZ    http=a.example:80;https=b.example:443\n";
    assert_eq!(from_registry(per).unwrap().url, "http://b.example:443");
    assert_eq!(
        from_registry("    ProxyEnable    REG_DWORD    0x0\n    ProxyServer    REG_SZ    p:1\n"),
        None
    );
}

#[test]
fn gnome_and_kde_proxies() {
    let gnome = "org.gnome.system.proxy autoconfig-url ''\norg.gnome.system.proxy ignore-hosts ['localhost', '*.internal']\norg.gnome.system.proxy mode 'manual'\norg.gnome.system.proxy.https host 'proxy.initech.example'\norg.gnome.system.proxy.https port 3128\n";
    assert_eq!(
        from_gsettings(gnome),
        Some(Proxy {
            url: "http://proxy.initech.example:3128".into(),
            except: vec!["localhost".into(), ".internal".into()],
        })
    );
    assert_eq!(from_gsettings(&gnome.replace("'manual'", "'auto'")), None);
    let kde = "[Proxy Settings]\nNoProxyFor=.internal,localhost\nProxyType=1\nhttpsProxy=http://proxy.initech.example 3128\n";
    assert_eq!(
        from_kioslaverc(kde),
        Some(Proxy {
            url: "http://proxy.initech.example:3128".into(),
            except: vec![".internal".into(), "localhost".into()],
        })
    );
    assert_eq!(
        from_kioslaverc(&kde.replace("ProxyType=1", "ProxyType=2")),
        None
    );
}
