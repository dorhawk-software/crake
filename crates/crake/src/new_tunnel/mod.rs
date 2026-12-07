//! New tunnel (design/screens/new-tunnel.html): three steps, Server, Sign-in
//! and Routing, then "Add and connect". The same window edits a tunnel added
//! in the app (filled in, "Save").

use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Entity, FocusHandle, FontWeight, Pixels, Stateful, Subscription,
    Task, TestSupportExt, Window, div, px, svg,
};

use crate::Request;
use crate::client::{Certificate, Tunnel};
use crate::detect::Found;
use crate::model::Model;
use crate::theme::{Theme, fonts};

mod view;

mod import;
// A .ovpn profile from an address (ovpn-from-address.html, B).
mod from_address;
// IPsec's key, domains and identity (ipsec-tunnel.html).
mod ipsec;
// How an IPsec gateway proves itself: its key or its certificate
// (ipsec-certificates.html).
mod ipsec_proof;
// Another machine: a container's VPN client (another-machine.html).
mod machine;
mod pages;
mod vm;
mod vm_said;

mod routing;

mod server;

mod sign_in;
// Moving between the steps, and what Add sends.
mod steps;

mod widgets;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_address;
#[cfg(all(test, target_os = "linux"))]
mod tests_ipsec;
#[cfg(test)]
mod tests_machine;

/// Steps 0 to 3: the server, sign-in, routing, the summary.
const LAST_STEP: usize = 3;

/// "Asking the gateway" shows at least this long, so it doesn't flicker;
/// the question itself gets DETECT_TIMEOUT.
const ASKING_AT_LEAST: Duration = Duration::from_millis(900);
const DETECT_TIMEOUT: Duration = Duration::from_secs(12);

// What the steps share, and what the rest of the app uses.
pub use self::server::{beta, beta_tag};
use self::sign_in::CertificateFrom;
use self::widgets::{
    Place, block, checkbox, choice, copy_button, copy_line, field, fold, heading, label, quiet,
    show_copied_until_it_fades,
};

pub const WIDTH: f32 = 720.;

pub const HEIGHT: f32 = 860.;

/// The protocols openconnect speaks (step 1): id, name, sub, code.
const PROTOCOLS: [(&str, &str, &str, &str); 10] = [
    ("auto", "Detect automatically", "", ""),
    (
        "anyconnect",
        "Cisco AnyConnect / ocserv",
        "Most corporate gateways",
        "anyconnect",
    ),
    ("gp", "Palo Alto GlobalProtect", "Portal and gateway", "gp"),
    (
        "pulse",
        "Ivanti Connect Secure (Pulse)",
        "Newer Pulse servers",
        "pulse",
    ),
    (
        "nc",
        "Juniper Network Connect",
        "Older Juniper servers",
        "nc",
    ),
    (
        "fortinet",
        "Fortinet SSL VPN",
        "FortiClient\u{2019}s \u{201c}SSL-VPN\u{201d}",
        "fortinet",
    ),
    ("f5", "F5 BIG-IP", "Access Policy Manager", "f5"),
    ("array", "Array Networks", "AG / vxAG", "array"),
    // Crake runs it itself (CLAUDE.md, 7i); OpenVPN 3's profiles are
    // taken over from its Profile field.
    (
        "openvpn",
        "OpenVPN",
        "A .ovpn profile from your IT team",
        "openvpn",
    ),
    // craked runs it with strongSwan (CLAUDE.md, 7k); shown after Fortinet
    // SSL VPN, the other way into a FortiGate (`server::protocol_list`).
    (
        "ipsec",
        "IPsec (IKEv2)",
        "FortiClient\u{2019}s \u{201c}IPsec VPN\u{201d}, and other IKEv2 gateways",
        "ipsec",
    ),
];

/// Protocols Crake has been used with against a real gateway. Every other
/// one says "Beta" until it has been (CLAUDE.md: Beta protocols).
pub const TRIED: [&str; 3] = ["anyconnect", "openvpn", "openvpn3"];

/// Sign-in methods (step 2): id, name, sub.
const METHODS: [(&str, &str, &str); 3] = [
    (
        "browser",
        "In your browser",
        "Single sign-on, passkeys and MFA. Crake opens your browser and waits.",
    ),
    (
        "password",
        "Username and password",
        "Crake asks for a code if the gateway wants one.",
    ),
    // practices-allow types: one of METHODS' rows, whose ids are craked's words over D-Bus
    ("certificate", "Certificate", "From a file or a smart card."),
];

/// Routing modes (step 3): id, name, sub, tag.
const MODES: [(&str, &str, &str, &str); 4] = [
    (
        "learn",
        "Learn as it goes",
        "Only hosts that don\u{2019}t answer directly.",
        "Recommended",
    ),
    (
        "ask",
        "Ask me first",
        "A notification for each new host.",
        "",
    ),
    (
        "list",
        "Only what I list",
        "Names and networks you add, nothing else.",
        "",
    ),
    (
        "full",
        "Everything",
        "Full tunnel. Crake won\u{2019}t learn anything.",
        "",
    ),
];

/// A routing mode's name as step 3 shows it ("learn": "Learn as it goes"),
/// for every place that names a tunnel's mode (the panel's policy line).
pub(crate) fn mode_name(id: &str) -> &'static str {
    MODES
        .iter()
        .find(|(m, ..)| *m == id)
        .map_or(MODES[0].1, |(_, name, ..)| name)
}

#[derive(Clone, Debug, PartialEq)]
enum Detect {
    Idle,
    /// Since when.
    Asking(std::time::Instant),
    Done(Found),
}

pub struct NewTunnel {
    model: Entity<Model>,
    requests: async_channel::Sender<Request>,
    /// Editing this tunnel (its name), or adding one.
    editing: Option<String>,
    step: usize,
    name: Entity<InputState>,
    gateway: Entity<InputState>,
    user: Entity<InputState>,
    list_input: Entity<InputState>,
    /// Another machine's text fields: the ssh host, the client's command.
    machine_fields: machine::Fields,
    /// Demo mode with a machine named: open at the body's end once it has
    /// answered, where its answer is (screenshots beside the proposal's).
    demo_to_end: bool,
    protocol: &'static str,
    detect: Detect,
    detecting: Option<Task<()>>,
    group: Option<String>,
    method: &'static str,
    /// Certificate from.
    cert_source: CertificateFrom,
    /// Editing: the tunnel's certificate is kept in the keyring already.
    cert_kept: bool,
    /// The file chosen, and its bytes (kept in the keyring on Add).
    cert_file: Option<(String, Vec<u8>)>,
    keep_signed_in: bool,
    advanced: bool,
    /// "Choose the protocol yourself": the list opened after the gateway
    /// answered (design/proposals/critique-2026-10-15, 3).
    protocols_open: bool,
    client_version: bool,
    weak_ciphers: bool,
    mode: &'static str,
    list: Vec<String>,
    adding_list: bool,
    /// The gateway's suggestions (editing a tunnel that has connected).
    suggested: Vec<String>,
    send_suggested: bool,
    forget: String,
    open_select: Option<&'static str>,
    /// The open drop-down's list scroll (one is open at a time).
    menu_scroll: gpui_kit::ScrollHandle,
    /// What's missing, said where Continue was pressed.
    problem: Option<String>,
    /// The tallest the window may get (the screen, less some room).
    max_height: f32,
    /// OpenVPN 3 profiles on this computer (loaded when the window opens),
    /// those it keeps locked, and the one chosen.
    profiles: Vec<String>,
    locked: Vec<String>,
    /// Which VPN engines are installed (None until looked; all in demo).
    engines: Option<crate::engines::Engines>,
    profile: Option<String>,
    /// How importing a .ovpn file went, under the Profile field.
    profile_note: Option<import::ProfileNote>,
    /// OpenVPN: the profile chosen (a file's, or a copy of OpenVPN 3's).
    ovpn: Option<import::Chosen>,
    /// A name taken from an imported file, set in the field at the next
    /// frame (which has the window).
    pending_name: Option<String>,
    /// Import .ovpn…'s second way: a profile from an address.
    from_address: from_address::FromAddress,
    /// IPsec's key, domains and the gateway's identity.
    ipsec: ipsec::Ipsec,
    /// Another machine: Docker's containers and the one chosen.
    machines: machine::Machines,
    /// Editing: the tunnel's protocol and gateway as they were.
    editing_protocol: String,
    kept_gateway: String,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

/// Asks the app to close the window.
pub struct Close;

/// openvpn3's profiles on this computer (and those it keeps locked) and
/// the installed engines. Tests get fixed ones (three profiles, globex
/// locked, every engine), never this computer's.
fn look_around() -> (Vec<String>, Vec<String>, crate::engines::Engines) {
    if cfg!(test) {
        let all = crate::engines::Engines::ALL;
        let profiles = vec!["globex".into(), "acme".into(), "initech".into()];
        return (profiles, vec!["globex".into()], all);
    }
    let profiles = crate::ovpn3::profiles();
    let locked = profiles
        .iter()
        .filter(|p| crate::ovpn3::profile::locked(p) == Some(true))
        .cloned()
        .collect();
    (profiles, locked, crate::engines::Engines::find())
}

impl gpui_kit::EventEmitter<Close> for NewTunnel {}

/// The protocol a tunnel kept as `kept` opens on.
// practices-allow types: the tunnel's protocol, as craked's API carries it
fn first_protocol(kept: &str) -> &'static str {
    match kept {
        // practices-allow types: craked's word for another machine, read as it comes
        machine::LINK => machine::LINK,
        // Moving to Crake's own OpenVPN (7i, decided 2026-10-18).
        // practices-allow types: craked's word for OpenVPN 3, read as it comes
        "openvpn3" => "openvpn",
        // A new one's, with none kept yet, is the first: "auto".
        _ => static_of(&PROTOCOLS, kept, |p| p.0),
    }
}

fn static_of<const N: usize, T>(
    table: &[T; N],
    id: &str,
    key: impl Fn(&T) -> &'static str,
) -> &'static str {
    table
        .iter()
        .map(&key)
        .find(|k| *k == id)
        .unwrap_or(key(&table[0]))
}

impl NewTunnel {
    /// The name, gateway and username fields (journey tests).
    #[cfg(test)]
    pub(crate) fn fields_for_tests(
        &self,
    ) -> (Entity<InputState>, Entity<InputState>, Entity<InputState>) {
        (self.name.clone(), self.gateway.clone(), self.user.clone())
    }

    /// Import a .ovpn file as the file picker would give it, and the
    /// gateway it names then (the Linux journey: the picker is the
    /// platform's).
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn import_for_tests(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        self.import_ovpn(path, cx);
    }

    /// The profile's address field (the Linux journey types into it).
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn address_field_for_tests(&self) -> Entity<InputState> {
        self.from_address.field.clone()
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn imported_for_tests(&self) -> Option<String> {
        self.ovpn.as_ref().map(|o| o.remote.clone())
    }

    /// Enter in the list's field: what was typed joins the list.
    fn list_entered(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let InputEvent::PressEnter { .. } = event else {
            return;
        };
        let item = input.read(cx).value().trim().to_owned();
        if !item.is_empty() && !self.list.contains(&item) {
            self.list.push(item);
        }
        input.update(cx, |f, cx| f.set_value("", window, cx));
        self.adding_list = false;
        cx.notify();
    }

    pub fn new(
        model: Entity<Model>,
        requests: async_channel::Sender<Request>,
        editing: Option<Tunnel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let own = editing.as_ref().map(|t| t.own.clone()).unwrap_or_default();
        let field = |k: &str| own.get(k).cloned().unwrap_or_default();
        let input = |value: String,
                     placeholder: &'static str,
                     window: &mut Window,
                     cx: &mut Context<Self>| {
            cx.new(|cx| {
                let mut s = InputState::new(window, cx).placeholder(placeholder);
                s.set_value(value, window, cx);
                s
            })
        };
        let name = input(field("display_name"), "Nordbank", window, cx);
        let gateway = input(field("gateway"), "vpn.example.com", window, cx);
        let user = input(field("user"), "your.name", window, cx);
        let mut ipsec = ipsec::Ipsec::new(
            &field("domains"),
            ipsec::Kept {
                key: field("protocol") == "ipsec" && field("gateway_proof") != "certificate",
                certificate: field("gateway_proof") == "certificate",
                ca: field("gateway_ca") == "kept",
                sign_in: static_of(&ipsec::METHODS, &field("sign_in"), |m| m.0),
            },
            window,
            cx,
        );
        let machine_fields = machine::Fields::new(field("command"), window, cx);
        let list_input = input(
            String::new(),
            "**.example.internal or 10.0.0.0/16",
            window,
            cx,
        );
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.subscribe_in(&gateway, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.gateway_changed(cx);
                }
            }),
            cx.subscribe_in(&list_input, window, Self::list_entered),
            cx.observe_window_appearance(window, |_, _, cx| {
                Theme::current(cx).sync_components(cx);
                cx.notify();
            }),
        ];
        let focus = cx.focus_handle();
        name.update(cx, |f, cx| f.focus(window, cx));
        let forget = match field("forget_after_days").as_str() {
            "" => model.read(cx).setting("forget_after_days").to_owned(),
            other => other.to_owned(),
        };
        let suggested = editing
            .as_ref()
            .map(|t| t.split_include.clone())
            .unwrap_or_default();
        let certificate = editing.as_ref().and_then(Tunnel::certificate);
        // CRAKE_SHOW=newtunnel[:<step>[:<protocol>]] in demo mode
        // (development): filled in as new-tunnel.html, on that step.
        let shown = std::env::var("CRAKE_SHOW")
            .ok()
            .filter(|v| v.starts_with("newtunnel"));
        let demo = std::env::var_os("CRAKE_DEMO").is_some() && shown.is_some();
        if demo {
            name.update(cx, |f, cx| f.set_value("Nordbank", window, cx));
            gateway.update(cx, |f, cx| f.set_value("gw.nordbank.example", window, cx));
            user.update(cx, |f, cx| f.set_value("jane.novak", window, cx));
        }
        let step = shown
            .as_deref()
            .and_then(|v| v.strip_prefix("newtunnel:"))
            .and_then(|s| s.split(':').next()?.parse().ok())
            .unwrap_or(1)
            .min(LAST_STEP);
        let shown_protocol = shown
            .as_deref()
            .and_then(|v| v.split(':').nth(2))
            .filter(|_| demo)
            .map(|p| {
                // practices-allow types: CRAKE_SHOW's word for the protocol, as craked's
                if p == machine::LINK {
                    machine::LINK
                } else {
                    static_of(&PROTOCOLS, p, |p| p.0)
                }
            });
        let demo_cert =
            ipsec_proof::demo(shown.as_deref().filter(|_| demo), &mut ipsec, window, cx);
        let variant = ipsec_proof::variant(shown.as_deref().filter(|_| demo));
        // openvpn3's profiles and the installed engines, without holding the
        // window up.
        cx.spawn(async move |this, cx| {
            let (found, locked, engines) = cx
                .background_executor()
                .spawn(async { look_around() })
                .await;
            let _ = this.update(cx, |this: &mut Self, cx| {
                this.profiles = found;
                this.locked = locked;
                // An OpenVPN 3 tunnel edited: its profile, taken over.
                if this.protocol == "openvpn"
                    && this.ovpn.is_none()
                    && let Some(profile) = this.profile.clone()
                {
                    this.take_over(profile, cx);
                }
                let engines = *this.engines.get_or_insert(engines);
                // Another machine edited, or shown: its containers.
                if this.is_link() {
                    this.look_for_machines(cx);
                    if this.machines.vm.on {
                        this.read_ssh_hosts(cx);
                    }
                }
                // A new tunnel where the browser can't sign in starts on the
                // password instead (Ubuntu 22.04's openconnect).
                if this.editing.is_none() && this.method == "browser" && !engines.browser {
                    this.method = "password";
                }
                cx.notify();
            });
        })
        .detach();
        Self {
            model,
            requests,
            editing: editing.as_ref().map(|t| t.name.clone()),
            step,
            name,
            gateway,
            user,
            list_input,
            machine_fields,
            demo_to_end: demo && shown.as_deref().is_some_and(|v| v.contains(":link:ssh:")),
            protocol: shown_protocol.unwrap_or_else(|| first_protocol(&field("protocol"))),
            detect: if demo {
                Detect::Done(Found::AnyConnect {
                    groups: vec!["Employees".into(), "Contractors".into()],
                    // new-tunnel.html: "valid until March 2027".
                    expires: "2027-03-31T12:00:00Z".parse().ok(),
                })
            } else {
                Detect::Idle
            },
            detecting: None,
            group: if demo {
                Some("Employees".into())
            } else {
                Some(field("group")).filter(|g| !g.is_empty())
            },
            method: static_of(&METHODS, variant.unwrap_or(&field("sign_in")), |m| m.0),
            cert_source: match certificate {
                Some(Certificate::SmartCard) => CertificateFrom::SmartCard,
                Some(Certificate::Kept | Certificate::File) | None => CertificateFrom::File,
            },
            cert_kept: certificate == Some(Certificate::Kept),
            cert_file: demo_cert,
            keep_signed_in: field("keep_signed_in") != "false",
            advanced: false,
            protocols_open: variant == Some("open"),
            client_version: field("client_version") == "true",
            weak_ciphers: field("weak_ciphers") == "true",
            mode: static_of(&MODES, variant.unwrap_or(&field("mode")), |m| m.0),
            list: field("list")
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(str::to_owned)
                .collect(),
            adding_list: false,
            suggested,
            send_suggested: false,
            forget,
            open_select: crate::controls::opened(),
            menu_scroll: gpui_kit::ScrollHandle::new(),
            problem: None,
            max_height: crate::place::max_window_height(),
            profiles: Vec::new(),
            locked: Vec::new(),
            engines: demo.then_some(crate::engines::Engines::ALL),
            profile: (field("protocol") == "openvpn3")
                .then(|| field("gateway"))
                .filter(|g| !g.is_empty()),
            profile_note: (demo && shown_protocol == Some("openvpn")).then(|| {
                import::ProfileNote::Imported("From initech.ovpn. Crake keeps its own copy, which only its service can read, so you can delete the file.".into())
            }),
            ovpn: (demo && shown_protocol == Some("openvpn")).then(|| import::Chosen {
                text: String::new(),
                remote: "vpn.initech.example".into(),
                from_file: true,
            }),
            pending_name: (demo && shown_protocol == Some("openvpn")).then(|| "Initech".into()),
            from_address: from_address::FromAddress::new(shown.as_deref().filter(|_| demo), window, cx),
            editing_protocol: field("protocol"),
            kept_gateway: field("gateway"),
            ipsec,
            machines: machine::Machines::of(&if shown_protocol == Some(machine::LINK) {
                machine::shown(shown.as_deref())
            } else {
                field("gateway")
            }),
            focus,
            _subscriptions: subscriptions,
        }
    }

    /// "Detect automatically": ask the gateway, a moment after typing stops.
    fn gateway_changed(&mut self, cx: &mut Context<Self>) {
        let gateway = self.gateway.read(cx).value().trim().to_owned();
        self.group = None;
        if gateway.is_empty() {
            self.detect = Detect::Idle;
            self.detecting = None;
            cx.notify();
            return;
        }
        self.detect = Detect::Asking(std::time::Instant::now());
        self.detecting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ASKING_AT_LEAST).await;
            let found = cx
                .background_executor()
                .spawn(async move { crate::detect::gateway(&gateway, DETECT_TIMEOUT) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Found::AnyConnect { groups, .. } = &found
                    && this.group.is_none()
                {
                    this.group = groups.first().cloned();
                }
                this.detect = Detect::Done(found);
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn display_name(&self, cx: &Context<Self>) -> String {
        self.name.read(cx).value().trim().to_owned()
    }

    /// The protocol to use: chosen, or detected.
    fn protocol(&self) -> Option<&'static str> {
        match (self.protocol, &self.detect) {
            ("auto", Detect::Done(Found::AnyConnect { .. })) => Some("anyconnect"),
            ("auto", _) => None,
            (p, _) => Some(p),
        }
    }

    fn groups(&self) -> Vec<String> {
        match &self.detect {
            Detect::Done(Found::AnyConnect { groups, .. }) => groups.clone(),
            _ => self.group.iter().cloned().collect(),
        }
    }

    /// The engine `protocol` needs isn't installed: what to do about it.
    fn missing(&self, protocol: &str) -> Option<&'static str> {
        self.engines.and_then(|e| e.missing(protocol))
    }

    /// Why the browser can't sign in here, if it can't.
    fn no_browser(&self) -> Option<String> {
        self.engines.and_then(|e| e.no_browser())
    }
}
