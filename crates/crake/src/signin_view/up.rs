//! The tunnel coming up (or not) after sign-in, as craked says it: the
//! window shows it's up and goes, or says why it isn't.

use crake_proto::TunnelState;
use gpui_kit::{Context, Entity};

use super::{CONNECTED_SHOWN, Close, SignIn, Stage};
use crate::model::Model;

impl SignIn {
    /// The model changed: this tunnel's state, if the window waits on it.
    pub(super) fn tunnel_changed(&mut self, model: &Entity<Model>, cx: &mut Context<Self>) {
        // OpenVPN, IPsec: craked signs in and connects; it's up (or not)
        // whatever the window shows meanwhile.
        let craked_signs_in = crate::signin::craked_asks(&self.spec.protocol)
            && matches!(
                self.stage,
                Stage::Reaching | Stage::SigningIn | Stage::Browser { .. }
            );
        let holds = self.client_holds_the_vpn();
        if self.stage != Stage::Connecting && !craked_signs_in && !holds {
            return;
        }
        let Some(tunnel) = model
            .read(cx)
            .tunnels
            .iter()
            .find(|t| t.name == self.spec.tunnel)
            .cloned()
        else {
            return;
        };
        if tunnel.state == TunnelState::Connected.as_str() {
            self.now_up(cx);
        } else if tunnel.state == TunnelState::Trouble.as_str() && !holds {
            self.now_in_trouble(craked_signs_in, tunnel.why);
        }
        cx.notify();
    }

    /// A container's client that holds its VPN in the foreground
    /// (openconnect) never ends its command, so the tunnel up is what ends
    /// its sign-in, whatever it asked last. Until 2026-12-06 the window
    /// waited for the command's end, and on the user's Mac asked on over
    /// the VPN's own words. Its trouble meanwhile is the client's to say.
    fn client_holds_the_vpn(&self) -> bool {
        // practices-allow types: the protocol's name as craked's API carries it
        self.spec.protocol == "link"
            && matches!(
                self.stage,
                Stage::Reaching | Stage::SigningIn | Stage::Asking(_)
            )
    }

    /// Up: craked's state takes over from "signing in" now, not when the
    /// window goes (OpenVPN's and IPsec's sign-in ends here; switched off
    /// before then, craked's "off" was drawn as connecting).
    fn now_up(&mut self, cx: &mut Context<Self>) {
        self.stage = Stage::Up;
        if !self.handed_over {
            self.handed_over = true;
            self.signing(false, true, cx);
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CONNECTED_SHOWN).await;
            let _ = this.update(cx, |_, cx| cx.emit(Close));
        })
        .detach();
    }

    /// In trouble once signed in: craked's reason when craked signed in,
    /// else that it didn't stay up.
    // practices-allow types: the reason, as craked's API carries it
    fn now_in_trouble(&mut self, craked_signed_in: bool, why: String) {
        if craked_signed_in {
            let at = self.stage.step();
            self.stage = Stage::Failed { reason: why, at };
            return;
        }
        let display = &self.spec.display;
        self.stage = Stage::Failed {
            reason: format!(
                "{display} accepted the sign-in, but the tunnel didn\u{2019}t stay up."
            ),
            at: 2,
        };
    }
}
