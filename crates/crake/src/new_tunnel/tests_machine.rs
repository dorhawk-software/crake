//! New tunnel with another machine (another-machine.html, A, C and E): a
//! container chosen from what Docker knows (tests see `machine::sample`,
//! never this computer's Docker), the check's notice, no Everything.

use gpui_kit::test::TestWindowExt;
use gpui_kit::{AnyWindowHandle, AppContext, ScrollDelta, TestAppContext, point, px};

use super::tests::{Opened, open};

/// The step scrolled to its end, where Another machine and the
/// containers are.
fn to_the_end(window: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.scroll("body", ScrollDelta::Pixels(point(px(0.), px(-4000.))), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_container_s_vpn_client_is_a_tunnel(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "container", cx);
    w.click("protocol-link", cx);
    w.click("use-protocol", cx);
    w.type_into(|t| t.name.clone(), "ACME", cx);

    assert_eq!(w.read(cx, |t| t.protocol), "link");
    assert!(w.shown("protocols-more", cx), "the rest of the list folded");

    // Those that can hold a VPN, running or not; the rest when asked.
    assert!(w.shown("machine-acme-vpn", cx));
    assert!(w.shown("machine-nordbank-vpn", cx));
    assert!(!w.shown("machine-postgres", cx));
    to_the_end(w.window, cx);
    w.click("machines-all", cx);
    assert!(w.shown("machine-postgres", cx));
    to_the_end(w.window, cx);
    w.click("machines-all", cx);
    assert!(!w.shown("machine-postgres", cx));

    // None chosen: said where Continue was pressed.
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 1);
    assert_eq!(
        w.read(cx, |t| t.problem.clone()).as_deref(),
        Some("Which container? Choose the one its VPN client runs in.")
    );
    to_the_end(w.window, cx);
    w.click("machine-acme-vpn", cx);
    w.click("next", cx);

    // Step 2 (decided I): the command that connects, refused when no
    // terminal would read it as one line; the check's notice.
    assert_eq!(w.read(cx, |t| t.step), 2);
    assert!(w.shown("machine-check", cx));
    assert!(!w.shown(("method", 0usize), cx), "no sign-in methods");
    // Windows has no terminal to run it on yet: no command asked there
    // (E's "You sign in inside", not-now.md).
    let typed = cfg!(unix);
    if typed {
        a_command_typed(&w, cx);
    }
    w.click("next", cx);

    // Step 3: three modes, no Everything.
    assert_eq!(w.read(cx, |t| t.step), 3);
    assert!(w.shown(("mode", 2usize), cx));
    assert!(!w.shown(("mode", 3usize), cx), "no Everything");
    w.click("next", cx);

    let fields = w.added();
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["display_name"], "ACME");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["protocol"], "link");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["gateway"], "container:acme-vpn");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["mode"], "learn");
    assert_eq!(
        // practices-allow types: the fields, as craked's API carries them
        fields.get("command").map(String::as_str),
        // None is said empty, as craked's API says it (own.rs).
        Some(if typed {
            "acmevpn connect \"ACME Remote\""
        } else {
            ""
        })
    );
}

/// Step 2's command: an unclosed quote refused, then one that reads.
fn a_command_typed(w: &Opened, cx: &mut TestAppContext) {
    w.type_into(
        |t| t.machine_fields.command.clone(),
        "acmevpn \"connect",
        cx,
    );
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 2);
    assert_eq!(
        w.read(cx, |t| t.problem.clone()).as_deref(),
        Some("A quote in the command is never closed.")
    );
    w.retype(
        |t| t.machine_fields.command.clone(),
        " acmevpn connect \"ACME Remote\" ",
        cx,
    );
}

#[gpui_kit::test]
fn everything_chosen_before_is_learning_for_another_machine(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.view.update(cx, |t, _| t.mode = "full");
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "container", cx);
    w.click("protocol-link", cx);
    w.click("use-protocol", cx);

    assert_eq!(w.read(cx, |t| t.mode), "learn");
}

/// Another machine, then "A virtual machine": the hosts of the ssh
/// settings (tests see `vm::sample_hosts`), one on this computer's
/// networks first; picked, it's asked at once, and the tunnel names it
/// once it answered (design/proposals/another-machine-vm.html, Q).
#[gpui_kit::test]
fn a_virtual_machine_over_ssh_is_a_tunnel(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "container", cx);
    w.click("protocol-link", cx);
    w.click("use-protocol", cx);
    w.type_into(|t| t.name.clone(), "ACME", cx);

    to_the_end(w.window, cx);
    w.click("machine-vm", cx);
    assert!(
        w.shown("ssh-host-acme-box", cx),
        "the host on a network here"
    );
    assert!(w.shown("ssh-hosts-more", cx), "the rest folded");
    assert!(!w.shown("ssh-host-build-01", cx));

    // Nothing picked: nothing asked, and Continue says so.
    w.click("next", cx);
    assert_eq!(
        w.read(cx, |t| t.problem.clone()).as_deref(),
        Some("Which machine? Pick the one its VPN client runs in.")
    );
    to_the_end(w.window, cx);
    w.click("ssh-host-acme-box", cx);
    assert!(w.shown("ssh-answer", cx));
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 2);
    assert!(w.shown("machine-check", cx));
    w.click("next", cx);
    w.click("next", cx);
    let fields = w.added();
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["gateway"], "ssh:acme-box");
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["protocol"], "link");
    assert!(
        // practices-allow types: the fields, as craked's API carries them
        !fields.contains_key("command"),
        "a virtual machine signs in there (E): craked refuses a command"
    );
}

/// A machine ssh can't sign in to holds step 1, says why with the command
/// that helps, and is asked again on Ask again.
#[gpui_kit::test]
fn a_machine_that_turns_ssh_away_holds_step_one(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "container", cx);
    w.click("protocol-link", cx);
    w.click("use-protocol", cx);
    w.type_into(|t| t.name.clone(), "ACME", cx);

    to_the_end(w.window, cx);
    w.click("machine-vm", cx);
    to_the_end(w.window, cx);
    w.click("ssh-hosts-more", cx);
    to_the_end(w.window, cx);
    w.click("ssh-host-build-01", cx);
    assert!(w.shown("ssh-answer", cx));
    to_the_end(w.window, cx);
    // Windows' ssh has no ssh-copy-id: no command to copy there.
    if cfg!(windows) {
        assert!(!w.shown("ssh-copy", cx), "no ssh-copy-id on Windows");
    } else {
        w.click("ssh-copy", cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|c| c.text()).as_deref(),
            Some("ssh-copy-id build-01")
        );
    }
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 1);
    assert_eq!(
        w.read(cx, |t| t.problem.clone()).as_deref(),
        Some("Crake needs build-01 to answer first.")
    );
    to_the_end(w.window, cx);
    w.click("ssh-ask-again", cx);
    assert!(w.shown("ssh-answer", cx), "asked again, and said again");
    assert_eq!(w.read(cx, |t| t.machines.vm.answered().cloned()), None);
}

/// Another name or address: the field opens, and what is typed is asked
/// when Enter is pressed.
#[gpui_kit::test]
fn a_name_typed_in_is_asked_on_enter(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    w.click("protocols-more", cx);
    w.type_into(|t| t.query.clone(), "container", cx);
    w.click("protocol-link", cx);
    w.click("use-protocol", cx);

    to_the_end(w.window, cx);
    w.click("machine-vm", cx);
    to_the_end(w.window, cx);
    w.click("ssh-host-other", cx);
    w.type_into(|t| t.machine_fields.ssh_host.clone(), "mac-mini", cx);
    assert!(!w.shown("ssh-answer", cx), "not asked while typing");
    cx.simulate_keystrokes(w.window, "enter");
    cx.run_until_parked();
    assert!(w.shown("ssh-answer", cx));
    assert_eq!(
        w.read(cx, |t| t.machines.vm.answered().cloned()),
        None,
        "macOS isn't a machine Crake's helper runs on"
    );
}

/// What each refusal offers to copy: the known host's name with its port
/// off 22, and no command where there's nothing to run.
#[test]
fn each_refusal_offers_the_command_that_helps() {
    use super::vm_said::Needs;
    use crate::link::ssh_look::{Address, Said};
    let words = |needs| {
        super::vm_said::refused_words("acme-box", &Address("[192.0.2.11]:2222".into()), needs)
            .copy_text
    };
    assert_eq!(
        words(Needs::Changed).as_deref(),
        Some("ssh-keygen -R [192.0.2.11]:2222")
    );
    assert_eq!(words(Needs::Unknown).as_deref(), Some("ssh acme-box"));
    assert_eq!(
        words(Needs::Closed).as_deref(),
        Some("sudo apt install openssh-server")
    );
    let said = Said("Permission denied (publickey).".into());
    let key = words(Needs::Key(&said));
    if cfg!(windows) {
        assert_eq!(key, None, "Windows' ssh has no ssh-copy-id");
    } else {
        assert_eq!(key.as_deref(), Some("ssh-copy-id acme-box"));
    }
}

/// A tunnel through a machine ssh reaches, edited: the machine picked,
/// asked again when the window looks.
#[test]
fn an_ssh_tunnel_edited_has_its_machine_picked() {
    let machines = super::machine::Machines::of("ssh:acme-box");
    assert!(machines.vm.on);
    assert_eq!(
        machines.vm.picked,
        Some(super::vm::Pick::Host(crate::link::Host("acme-box".into())))
    );
}

/// The journeys' detour through a virtual machine (journey_kit) leaves
/// New tunnel where they go on: the protocols open, AnyConnect at hand.
#[gpui_kit::test]
fn the_journeys_detour_leaves_the_protocols_open(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let w = open(cx);
    crate::journey_kit::a_virtual_machine_on_the_way(cx, w.window);
    assert_eq!(
        w.read(cx, |t| t.machines.vm.answered().map(|h| h.0.clone())),
        Some("acme-box".to_owned())
    );
    w.choose(super::tests::ANYCONNECT, cx);
    assert_eq!(w.read(cx, |t| t.protocol), "anyconnect");
}

/// Edit gives a container's command back in step 2, and saves it as
/// changed (decided I).
#[gpui_kit::test]
fn a_container_s_command_comes_back_on_edit(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let mut nordbank = crate::client::Tunnel {
        name: "nordbank".into(),
        display: "Nordbank".into(),
        gateway: "container:nordbank-vpn".into(),
        protocol: "link".into(),
        ..Default::default()
    };
    nordbank
        .own
        .insert("display_name".into(), "Nordbank".into());
    nordbank.own.insert("protocol".into(), "link".into());
    nordbank
        .own
        .insert("gateway".into(), "container:nordbank-vpn".into());
    nordbank
        .own
        .insert("command".into(), "nbvpn connect".into());
    let w = super::tests::open_editing(cx, Some(nordbank));
    assert_eq!(
        w.read(cx, |t| t.machine_fields.command.clone())
            .read_with(cx, |f, _| f.value().to_string()),
        "nbvpn connect"
    );
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 2);
    // Windows has no field for it yet (machine_sign_in): kept as it was.
    let want = if cfg!(unix) {
        w.retype(
            |t| t.machine_fields.command.clone(),
            "nbvpn connect --quiet",
            cx,
        );
        "nbvpn connect --quiet"
    } else {
        "nbvpn connect"
    };
    w.click("next", cx);
    w.click("next", cx);
    let fields = w.saved();
    // practices-allow types: the fields, as craked's API carries them
    assert_eq!(fields["command"], want);
}

// Unix only: Windows has no client's command yet, so no list either
// (machine_sign_in; not-now.md).
#[cfg(unix)]
#[gpui_kit::test]
fn edit_lists_the_hosts_a_container_s_pages_opened_on_with_forget(cx: &mut TestAppContext) {
    use crate::prefs::{PageHost, PageHosts, Prefs, TunnelName};
    cx.executor().allow_parking();
    let mut prefs = Prefs {
        scratch: true,
        ..Default::default()
    };
    prefs.pages.insert(
        TunnelName("nordbank".into()),
        PageHosts(vec![
            PageHost("login.nordbank.example".into()),
            PageHost("sso.nordbank.example".into()),
        ]),
    );
    let mut nordbank = crate::client::Tunnel {
        name: "nordbank".into(),
        display: "Nordbank".into(),
        gateway: "container:nordbank-vpn".into(),
        protocol: "link".into(),
        ..Default::default()
    };
    nordbank
        .own
        .insert("display_name".into(), "Nordbank".into());
    nordbank.own.insert("protocol".into(), "link".into());
    nordbank
        .own
        .insert("gateway".into(), "container:nordbank-vpn".into());
    let w = super::tests::open_editing(cx, Some(nordbank));
    cx.update(|cx| cx.set_global(prefs));
    w.click("next", cx);
    assert_eq!(w.read(cx, |t| t.step), 2);
    assert!(w.shown(("forget-page", 1usize), cx), "both hosts listed");
    w.click(("forget-page", 0usize), cx);
    cx.update(|cx| {
        let pages = &cx.global::<Prefs>().pages;
        assert_eq!(
            pages[&TunnelName("nordbank".into())],
            PageHosts(vec![PageHost("sso.nordbank.example".into())])
        );
    });
    // The last one forgotten: nothing is listed, nothing kept.
    w.click(("forget-page", 0usize), cx);
    assert!(!w.shown(("forget-page", 0usize), cx));
    cx.update(|cx| assert!(cx.global::<Prefs>().pages.is_empty()));
}
