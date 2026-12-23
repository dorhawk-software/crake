//! D2 accepts a bare authority or a pasted HTTPS origin. Detection and
//! saving use the same authority; never send URL credentials or a path.
use super::*;

pub(super) const INVALID: &str = "Enter a host name or address, without a path or sign-in details.";

fn authority(input_text: &str) -> Option<String> {
    let value = input_text.trim();
    let bare = match value.split_once("://") {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("https") => rest,
        Some(_) => return None,
        None => value,
    };
    let bare = bare.strip_suffix('/').unwrap_or(bare);
    if forbidden(bare) {
        return None;
    }
    let parsed = url::Url::parse(&format!("https://{bare}")).ok()?;
    let host = parsed.host_str()?;
    Some(match parsed.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    })
}
fn forbidden(host_name: &str) -> bool {
    host_name.contains(['/', '\\', '@', '?', '#', '%'])
        || host_name
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
        || host_name.ends_with(':')
}

fn suggestion(host_name: &str) -> String {
    let address = host_name;
    if address.starts_with('[') || address.starts_with(|c: char| c.is_ascii_digit()) {
        return address.to_owned();
    }
    let mut parts = address
        // practices-allow types: DNS labels of a validated gateway authority
        .split(':')
        .next()
        .expect("split has a first part")
        .split('.');
    let first = parts.next().expect("split has a first label");
    let word = match (first, parts.next(), parts.next()) {
        ("gw" | "vpn" | "gateway" | "remote" | "access" | "offline", Some(company), Some(_)) => {
            company
        }
        _ => first,
    };
    import::title_case(word)
}

impl NewTunnel {
    pub(super) fn name_edited(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        // InputState::set_value (the suggestion) emits no Change.
        if matches!(event, InputEvent::Change) {
            self.custom_name = true;
        }
    }

    pub(super) fn gateway_edited(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, InputEvent::Change) {
            self.suggest_name(window, cx);
            self.gateway_changed(cx);
        }
    }

    pub(super) fn authority(&self, cx: &Context<Self>) -> Option<String> {
        let value = self.gateway.read(cx).value();
        // Keep existing configurations with an engine-specific URL intact.
        if value.as_ref() == self.kept_gateway && !value.is_empty() {
            return Some(self.kept_gateway.clone());
        }
        authority(&value)
    }

    pub(super) fn suggest_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.custom_name {
            return;
        }
        let name = self
            .authority(cx)
            .map_or_else(String::new, |a| suggestion(&a));
        self.name.update(cx, |f, cx| f.set_value(name, window, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_gateway_origin() {
        for bad in [
            "http://vpn.example",
            "vpn.example/x",
            "a@b",
            "vpn.example?q",
            "a#b",
            "vpn.example:65536",
            "a\\b",
            "a b",
        ] {
            assert_eq!(authority(bad), None, "{bad}");
        }
        let check = |value, host, name| {
            assert_eq!(authority(value).as_deref(), Some(host));
            assert_eq!(suggestion(host), name);
        };

        check(" HTTPS://GW.Acme.example/ ", "gw.acme.example", "Acme");
        check("vpn.example", "vpn.example", "Vpn");
        check("192.0.2.1:8443", "192.0.2.1:8443", "192.0.2.1:8443");
        check("[2001:db8::1]", "[2001:db8::1]", "[2001:db8::1]");
    }
}
