//! New tunnel's steps: Tab between a step's fields, whether a step can be
//! left, the fields Add and Save send, and Next.

use std::collections::HashMap;

use gpui_kit::component::input::InputState;
use gpui_kit::{Context, Entity, Focusable, Window};

use super::sign_in::CertificateFrom;
use super::{Close, Detect, LAST_STEP, NewTunnel};
use crate::Request;

/// Adding or saving while craked is out of reach.
pub(super) const NO_SERVICE: &str = "Crake\u{2019}s service isn\u{2019}t running, so this can\u{2019}t be saved yet. What you entered stays here: try again once it\u{2019}s back.";

impl NewTunnel {
    /// The text fields of the step on screen, in the order Tab goes
    /// through them.
    pub(super) fn tab_order(&self, cx: &Context<Self>) -> Vec<Entity<InputState>> {
        match self.step {
            1 => self.server_fields(cx),
            2 if self.is_link() => vec![self.machine_fields.command.clone()],
            2 => vec![self.user.clone()],
            _ => Vec::new(),
        }
    }

    fn server_fields(&self, cx: &Context<Self>) -> Vec<Entity<InputState>> {
        if self.protocols_open {
            return vec![self.query.clone()];
        }
        if self.from_address.shown {
            return vec![self.from_address.field.clone()];
        }
        let mut fields = Vec::new();
        if self.has_gateway_input() {
            fields.push(self.gateway.clone());
        }
        if self.shows_name(cx) {
            fields.push(self.name.clone());
        }
        if self.protocol == "ipsec" {
            fields.extend(self.ipsec.tab_fields());
        }
        fields
    }

    /// Tab to the step's next text field (`back`: Shift+Tab, the one
    /// before): nothing in GPUI moves the focus on Tab by itself here.
    pub(super) fn tab(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let fields = self.tab_order(cx);
        let Some(at) = fields
            .iter()
            .position(|f| f.read(cx).focus_handle(cx).is_focused(window))
        else {
            return;
        };
        let next = if back {
            (at + fields.len() - 1) % fields.len()
        } else {
            (at + 1) % fields.len()
        };
        fields[next].update(cx, |f, cx| f.focus(window, cx));
        cx.notify();
    }

    /// Step 2's sign-in in a browser, where there's none to open.
    fn browser_missing(&self, step: usize) -> Option<String> {
        let signs_in_there =
            // practices-allow types: New tunnel's sign-in and protocol, craked's words as the window holds them
            step == 2 && self.method == "browser" && self.protocol != "openvpn" && !self.is_link();
        signs_in_there.then(|| self.no_browser()).flatten()
    }

    /// Can step `step` be left? Says what's missing if not.
    pub(super) fn check(&mut self, step: usize, cx: &Context<Self>) -> bool {
        if let Some(why) = self.browser_missing(step) {
            self.problem = Some(why);
            return false;
        }
        if self.address_first() {
            return false;
        }
        let problem = match step {
            1 if self.display_name(cx).is_empty() => Some("Give it a name."),
            1 if self.missing(self.protocol).is_some() => self.missing(self.protocol),
            // A new one needs its profile; an OpenVPN 3 one moving over too.
            1 if self.protocol == "openvpn"
                && self.ovpn.is_none()
                && self.editing_protocol != "openvpn" =>
            {
                Some("Which profile? Import its .ovpn file.")
            }
            1 if self.is_link() => None,
            1 if self.protocol != "openvpn" && self.gateway.read(cx).value().trim().is_empty() => {
                Some("Which gateway? Its name or address, like vpn.example.com.")
            }
            1 if self.has_gateway_input() && self.authority(cx).is_none() => {
                Some(super::gateway::INVALID)
            }
            1 if self.protocol().is_none() => match self.detect {
                Detect::Asking(_) => Some("Still asking the gateway. A moment."),
                _ => Some("Pick the protocol: the gateway didn\u{2019}t say."),
            },
            2 if self.protocol == "ipsec"
                && super::ipsec::needs_password(self.ipsec.method)
                && self.user.read(cx).value().trim().is_empty() =>
            {
                Some("Your username, as your IT team gave it.")
            }
            2 if self.protocol == "ipsec"
                && self.ipsec.method != "password"
                && self.cert_file.is_none()
                && !self.ipsec.cert_kept =>
            {
                Some("Choose the certificate file.")
            }
            2 if self.method == "certificate"
                && self.cert_source == CertificateFrom::File
                && self.cert_file.is_none()
                && !self.cert_kept =>
            {
                Some("Choose the certificate file.")
            }
            _ => None,
        };
        self.problem = problem.map(str::to_owned);
        if problem.is_none() && step == 1 && self.protocol == "ipsec" {
            self.problem = self.ipsec.problem(cx);
        }
        if problem.is_none() && self.is_link() {
            self.problem = self.link_problem(step, cx);
        }
        self.problem.is_none()
    }

    pub(super) fn fields(&self, cx: &Context<Self>) -> HashMap<String, String> {
        let mut f = HashMap::new();
        f.insert("display_name".into(), self.display_name(cx));
        // OpenVPN: the gateway its profile names, and the profile (craked
        // keeps it); changed only when one was chosen.
        let gateway = match (&self.ovpn, self.protocol) {
            (_, super::machine::LINK) => self.machines.gateway(),
            (Some(o), "openvpn") => o.remote.clone(),
            (None, "openvpn") => self.kept_gateway.clone(),
            _ => self.authority(cx).expect("step one checked the gateway"),
        };
        f.insert("gateway".into(), gateway);
        if let (Some(o), "openvpn") = (&self.ovpn, self.protocol) {
            f.insert("profile".into(), o.text.clone());
        }
        f.insert(
            "protocol".into(),
            self.protocol()
                .expect("step 1 isn\u{2019}t left without a protocol")
                .into(),
        );
        let group = match self.protocol {
            "openvpn" => String::new(),
            _ => self.group.clone().unwrap_or_default(),
        };
        f.insert("group".into(), group);
        // IPsec signs in with a username and password (EAP), its secrets
        // apart (`ipsec::Ipsec::fields`).
        let method = if self.protocol == "ipsec" {
            self.ipsec.method
        } else {
            self.method
        };
        f.insert("sign_in".into(), method.into());
        // practices-allow types: protocol token in craked’s tunnel fields
        if self.protocol == "ipsec" {
            self.ipsec.fields(&mut f, cx);
        }
        f.insert("user".into(), self.user.read(cx).value().trim().to_owned());
        let certificate = match (method, self.cert_source) {
            // IPsec's is a file, kept in the keyring (no smart card yet).
            ("certificate" | "certificate-password", _) if self.protocol == "ipsec" => {
                "keyring".to_owned()
            }
            ("certificate", CertificateFrom::SmartCard) => "pkcs11:".to_owned(),
            // A chosen file is kept in the keyring (7e).
            ("certificate", _) => "keyring".to_owned(),
            _ => String::new(),
        };
        f.insert("certificate".into(), certificate);
        f.insert("mode".into(), self.mode.into());
        f.insert("list".into(), self.list.join("\n"));
        f.insert("forget_after_days".into(), self.forget.clone());
        f.insert("weak_ciphers".into(), self.weak_ciphers.to_string());
        f.insert("client_version".into(), self.client_version.to_string());
        f.insert("keep_signed_in".into(), self.keep_signed_in.to_string());
        self.command_field(&mut f, cx);
        f
    }

    pub(super) fn next(&mut self, cx: &mut Context<Self>) {
        if !self.check(self.step, cx) {
            cx.notify();
            return;
        }
        if self.step < LAST_STEP {
            self.step += 1;
            cx.notify();
            return;
        }
        // Without craked the request would wait unseen and the window close
        // on nothing (a colleague's Windows, where an antivirus had kept it
        // from starting, 2026-10-26): it stays, and says why.
        if self.model.read(cx).reachable == Some(false) {
            self.problem = Some(NO_SERVICE.into());
            cx.notify();
            return;
        }
        let fields = self.fields(cx);
        let certificate = self.cert_file.as_ref().map(|(_, b)| b.clone());
        match &self.editing {
            Some(name) => {
                let _ = self.requests.send_blocking(Request::UpdateTunnel(
                    name.clone(),
                    fields,
                    certificate,
                ));
                if self.send_suggested {
                    let _ = self
                        .requests
                        .send_blocking(Request::Pin(name.clone(), self.suggested.clone()));
                }
            }
            None => {
                let _ = self
                    .requests
                    .send_blocking(Request::AddTunnel(fields, certificate));
            }
        }
        cx.emit(Close);
    }

    pub(super) fn choose_certificate(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let read = std::fs::read(&path);
            let _ = this.update(cx, |this, cx| {
                match read {
                    Ok(bytes) => {
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        this.cert_file = Some((name, bytes));
                        this.problem = None;
                    }
                    Err(e) => this.problem = Some(format!("Couldn\u{2019}t read that file: {e}")),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
