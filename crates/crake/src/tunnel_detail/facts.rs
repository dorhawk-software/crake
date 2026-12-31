//! Tunnel detail: the name and state, the facts, and who decides.

use crake_proto::TunnelState;

use super::*;
use crate::model::machine::{self, Waits};

/// Connection state and elapsed time, when known.
pub(super) fn title_row(tunnel: &Tunnel, t: &Theme) -> impl IntoElement {
    let (dot, state) = match machine::waits(tunnel) {
        // A tunnel through another machine says what it waits for, as the
        // panel does (another-machine/prototype.html, the detail).
        Some(Waits::Stopped) => (t.danger, Waits::Stopped.words()),
        Some(waits) => (t.line_strong, waits.words()),
        None => state_words(tunnel, t),
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(17.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(div().size(px(10.)).rounded_full().bg(dot).when(
                    matches!(tunnel.is(), TunnelState::Connecting | TunnelState::Off),
                    |d| d.border_2().border_color(t.muted).bg(t.panel),
                ))
                .child(state),
        )
        .when(
            tunnel.is() == TunnelState::Connected && tunnel.since > 0,
            |d| {
                let secs = jiff::Timestamp::now().as_second().max(0) as u64;
                d.child(
                    div()
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(duration(secs.saturating_sub(tunnel.since))),
                )
            },
        )
}

/// The title row's dot and words for any tunnel.
fn state_words(tunnel: &Tunnel, t: &Theme) -> (gpui_kit::Rgba, &'static str) {
    match tunnel.is() {
        TunnelState::Connected if tunnel.dns_down => {
            (t.danger, "Connected \u{b7} its DNS doesn\u{2019}t answer")
        }
        TunnelState::Connected => (t.accent, "Connected"),
        // As the panel's header: teal is for a tunnel that's up.
        TunnelState::Connecting => (t.line_strong, "Connecting\u{2026}"),
        TunnelState::Trouble => (t.danger, crate::model::trouble_words(tunnel)),
        TunnelState::Off => (t.line_strong, "Switched off"),
    }
}

/// Connection time, address, protocol, and the gateway (an OpenVPN 3
/// tunnel's profile, with "Edit…" unless openvpn3 locked it:
/// design/proposals/edit-ovpn-profile.html, A). A long gateway or profile
/// name is cut with "…" and shown whole on hover (`full_name`).
pub(super) fn facts(
    tunnel: &Tunnel,
    profile_locked: Option<bool>,
    t: &Theme,
    cx: &mut Context<TunnelDetail>,
) -> impl IntoElement {
    let up = tunnel.state == "connected";
    let since = if up && tunnel.since > 0 {
        jiff::Timestamp::from_second(tunnel.since as i64)
            .map(|ts| {
                ts.to_zoned_datetime(jiff::tz::TimeZone::system())
                    .strftime("%H:%M")
                    .to_string()
            })
            .unwrap_or_else(|_| "—".into())
    } else {
        "\u{2014}".to_owned()
    };
    let address = if up && !tunnel.address.is_empty() {
        tunnel.address.clone()
    } else {
        "\u{2014}".to_owned()
    };
    let protocol = match (protocol_name(&tunnel.protocol), tunnel.transport.as_str()) {
        (p, "") => p.to_owned(),
        (p, how) if up => format!("{p} \u{b7} {how}"),
        (p, _) => p.to_owned(),
    };
    let openvpn3 = tunnel.protocol == "openvpn3";
    // Keep profile editing beside the profile name.
    let cell = || div().flex_1().min_w(px(160.));
    let label = |text: &'static str| {
        div()
            .text_size(px(13.))
            .line_height(px(19.))
            .text_color(t.muted)
            .child(text)
    };
    let mono = |text: String| {
        div()
            .font_family(fonts::MONO)
            .text_size(px(13.))
            .truncate()
            .child(text)
    };
    div()
        .py(px(12.))
        .px(px(16.))
        .bg(t.surface)
        .rounded(px(8.))
        .flex()
        .gap(px(12.))
        .child(
            cell()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(label(place_label(tunnel)))
                        .child(div().flex_1())
                        .when(openvpn3 && profile_locked == Some(true), |row| {
                            row.child(label("Locked"))
                        })
                        .when(openvpn3 && profile_locked != Some(true), |row| {
                            let name = tunnel.name.clone();
                            row.child(
                                crate::controls::action("edit-profile", "Edit\u{2026}", t)
                                    .line_height(px(17.))
                                    .keys()
                                    .on_click(cx.listener(move |this, _, _, _| {
                                        this.ask(Request::EditProfile(name.clone()));
                                    }))
                                    .test_support(),
                            )
                        }),
                )
                .child(
                    div()
                        .line_height(px(21.))
                        .child(crate::full_name::host_name(
                            "gateway-name",
                            machine::machine(tunnel)
                                .map_or_else(|| tunnel.gateway.clone(), |m| m.0),
                            GATEWAY_SIZE,
                            t,
                            cx,
                        )),
                ),
        )
        .child(cell().child(label("Protocol")).child(mono(protocol)))
        .child(cell().child(label("Your address")).child(mono(address)))
        .child(cell().child(label("Connected at")).child(mono(since)))
}

/// What the last fact names: the gateway, an OpenVPN 3 tunnel's profile,
/// or the machine a tunnel goes through (another-machine/detail).
pub(super) fn place_label(tunnel: &Tunnel) -> &'static str {
    // practices-allow types: craked's word for the protocol, as client.rs keeps it
    if tunnel.protocol == "openvpn3" {
        return "Profile";
    }
    machine::place_word(tunnel).unwrap_or("Gateway")
}

/// The gateway's or profile's name (px), as the other monospace facts.
const GATEWAY_SIZE: f32 = 13.;

/// Who decides what goes through, in plain words; for a tunnel through
/// another machine, also who the company's check sees
/// (another-machine/detail).
pub(super) fn policy(tunnel: &Tunnel, t: &Theme) -> AnyElement {
    match machine::machine(tunnel) {
        Some(through) if !tunnel.managed => {
            // practices-allow types: the tunnel's own settings, as craked's API carries them
            let mode = tunnel.own.get("mode").map(String::as_str);
            checked_there(mode, &through, t).into_any_element()
        }
        _ => any_policy(tunnel, t).into_any_element(),
    }
}

/// Your profile's mode, and that the company's check sees the machine.
fn checked_there(
    // practices-allow types: the tunnel's own settings, as craked's API carries them
    mode: Option<&str>,
    through: &crake_proto::link::Machine,
    t: &Theme,
) -> impl IntoElement {
    let mode = match mode {
        // practices-allow types: New tunnel's word for the mode, as craked keeps it
        Some("ask") => "asking before each host",
        // practices-allow types: New tunnel's word for the mode, as craked keeps it
        Some("list") => "sending only what you list",
        _ => "learning as it goes",
    };
    let checked = format!(
        "The company\u{2019}s check sees {}, not this computer.",
        through.0
    );
    div()
        .flex()
        .gap(px(10.))
        .items_start()
        .py(px(16.))
        .child(
            svg()
                .path("crake/person.svg")
                .size(px(20.))
                .flex_none()
                .mt(px(1.))
                .text_color(t.ink),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child(format!("Your profile, {mode}.")),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(t.muted)
                        .child(crate::said::said(&checked).about(&through.0)),
                ),
        )
}

/// Who decides what goes through any other tunnel.
fn any_policy(tunnel: &Tunnel, t: &Theme) -> impl IntoElement {
    let display = &tunnel.display;
    let mono = |text: &str| {
        div()
            .font_family(fonts::MONO)
            .text_size(px(13.))
            .child(text.to_owned())
    };
    let mut line = div().flex().flex_wrap();
    let mode = tunnel
        .own
        .get("mode")
        .map(String::as_str)
        .unwrap_or("learn");
    let listed: Vec<String> = if tunnel.managed {
        tunnel.learn.clone()
    } else {
        tunnel
            .own
            .get("list")
            .map(|l| l.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    };
    let words = |line: Div, text: String| line.child(text.replace(' ', "\u{a0}"));
    let patterns = |mut line: Div, items: &[String]| {
        for (i, item) in items.iter().enumerate() {
            line = line.child(mono(item));
            let sep = match items.len() - i {
                1 => ".",
                2 => "\u{a0}and\u{a0}",
                _ => ",\u{a0}",
            };
            line = line.child(sep);
        }
        line
    };
    let sub = if tunnel.full_tunnel {
        let who = if tunnel.managed {
            format!(
                "{} sends everything through {display}.",
                organisation(tunnel)
            )
        } else {
            format!("Everything goes through {display}.")
        };
        line = words(line, who);
        format!("Except your local network. Crake doesn\u{2019}t learn anything for {display}.")
    } else if tunnel.managed && !listed.is_empty() {
        line = words(line, format!("{display} allows "));
        line = patterns(line, &listed);
        line = words(line, " Everything else stays direct.".into());
        String::new()
    } else if mode == "list" && !listed.is_empty() {
        line = words(line, format!("Only these go through {display}: "));
        line = patterns(line, &listed);
        "Anything else stays direct, even if it doesn\u{2019}t answer.".to_owned()
    } else if mode == "ask" {
        line = words(
            line,
            format!("Crake asks before sending a host through {display}."),
        );
        "A notification for each new host. You can pin, forget and add hosts.".to_owned()
    } else {
        line = words(line, format!("Crake learns what needs {display}."));
        format!(
            "A host goes through {display} when it only answers through {display}, or when only {display}\u{2019}s DNS knows its name. You can pin, forget and add hosts."
        )
    };
    div()
        .flex()
        .gap(px(10.))
        .items_start()
        .mt(px(12.))
        .child(
            svg()
                .path("crake/detail-shield.svg")
                .size(px(20.))
                .flex_none()
                .mb(px(1.))
                .text_color(t.ink),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(line)
                .when(!sub.is_empty(), |d| {
                    d.child(div().text_size(px(13.)).text_color(t.muted).child(sub))
                }),
        )
}

pub(super) fn organisation(tunnel: &Tunnel) -> String {
    if tunnel.organisation.is_empty() {
        "IT".to_owned()
    } else {
        tunnel.organisation.clone()
    }
}

pub fn protocol_name(protocol: &str) -> &str {
    match protocol {
        "anyconnect" => "AnyConnect",
        "gp" => "GlobalProtect",
        "pulse" => "Ivanti Connect Secure",
        "nc" => "Network Connect",
        "fortinet" => "Fortinet SSL VPN",
        "f5" => "F5 BIG-IP",
        "array" => "Array Networks",
        "openvpn3" => "OpenVPN 3",
        "openvpn" => "OpenVPN",
        "ipsec" => "IPsec (IKEv2)",
        // practices-allow types: craked's word for the protocol, as the others here
        "link" => "Its own VPN client",
        other => other,
    }
}

/// "4 h 53 min", "12 min", "2 days 3 h".
pub(super) fn duration(secs: u64) -> String {
    let (d, h, m) = (
        secs / crate::units::SECS_PER_DAY,
        secs % crate::units::SECS_PER_DAY / crate::units::SECS_PER_HOUR,
        secs % crate::units::SECS_PER_HOUR / crate::units::SECS_PER_MINUTE,
    );
    match (d, h) {
        (0, 0) => format!("{} min", m.max(1)),
        (0, _) => format!("{h} h {m} min"),
        (1, _) => format!("1 day {h} h"),
        _ => format!("{d} days {h} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tunnel_detail::hosts::learned_how;

    #[test]
    fn a_tunnel_through_a_container_names_its_client_and_the_container() {
        let acme = Tunnel {
            protocol: "link".into(),
            gateway: "container:acme-vpn/tun1".into(),
            ..Default::default()
        };
        assert_eq!(protocol_name(&acme.protocol), "Its own VPN client");
        assert_eq!(place_label(&acme), "Container");
        let openvpn3 = Tunnel {
            protocol: "openvpn3".into(),
            ..Default::default()
        };
        assert_eq!(place_label(&openvpn3), "Profile");
        assert_eq!(place_label(&Tunnel::default()), "Gateway");
    }

    #[test]
    fn durations_read_like_the_design() {
        assert_eq!(duration(4 * 3600 + 53 * 60 + 10), "4 h 53 min");
        assert_eq!(duration(20), "1 min");
        assert_eq!(duration(12 * 60), "12 min");
        assert_eq!(duration(86_400 + 3 * 3600), "1 day 3 h");
    }

    #[test]
    fn learned_hosts_say_when_and_why() {
        let now = jiff::Timestamp::now().as_second() as u64;
        let r = HostRow {
            target: "10.62.0.18".into(),
            kind: crate::model::RowKind::Learned,
            learned: Some((now, "probe".into())),
            ..Default::default()
        };
        assert!(learned_how(&r).starts_with("Learned at "));
        assert!(learned_how(&r).ends_with("\u{b7} no answer directly"));
        let old = HostRow { learned: None, ..r };
        assert_eq!(learned_how(&old), "Learned earlier");
    }
}
