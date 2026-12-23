//! Search vocabulary and illustrations from new-tunnel-d.html, in display order.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Protocol {
    AnyConnect = 1,
    GlobalProtect = 2,
    Pulse = 3,
    Juniper = 4,
    Fortinet = 5,
    F5 = 6,
    Array = 7,
    OpenVpn = 8,
    Ipsec = 9,
    Machine = 10,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scene {
    Gateway,
    Profile,
    Machine,
    Proof,
}
impl Scene {
    pub fn asset(self) -> &'static str {
        match self {
            Self::Gateway => "gateway",
            Self::Profile => "profile",
            Self::Machine => "machine",
            Self::Proof => "proof",
        }
    }
}

pub(super) struct Family {
    pub protocol: Protocol,
    // practices-allow types: exact token in craked’s tunnel fields
    pub wire: &'static str,
    pub name: &'static str,
    pub alias_label: &'static str,
    pub example_label: &'static str,
    pub need_label: &'static str,
    pub scene: Scene,
    pub action_label: &'static str,
}

pub(super) const FAMILIES: &[Family] = &[
    Family {
        protocol: Protocol::AnyConnect,
        wire: "anyconnect",
        name: "Cisco AnyConnect / ocserv",
        alias_label: "Cisco Secure Client",
        example_label: "Cisco Secure Client, AnyConnect or ocserv.",
        need_label: "A gateway address. You may also need to choose a sign-in group.",
        scene: Scene::Gateway,
        action_label: "Use AnyConnect",
    },
    Family {
        protocol: Protocol::OpenVpn,
        wire: "openvpn",
        name: "OpenVPN",
        alias_label: ".ovpn file",
        example_label: "OpenVPN Connect or a file ending in .ovpn.",
        need_label: "An OpenVPN profile. Import the file or use the address your IT team sent.",
        scene: Scene::Profile,
        action_label: "Use OpenVPN",
    },
    Family {
        protocol: Protocol::GlobalProtect,
        wire: "gp",
        name: "Palo Alto GlobalProtect",
        alias_label: "GlobalProtect portal",
        example_label: "GlobalProtect or Palo Alto Networks.",
        need_label: "The portal address your IT team gave you.",
        scene: Scene::Gateway,
        action_label: "Use GlobalProtect",
    },
    Family {
        protocol: Protocol::Pulse,
        wire: "pulse",
        name: "Ivanti Connect Secure (Pulse)",
        alias_label: "Pulse Secure",
        example_label: "Ivanti Secure Access Client or Pulse Secure.",
        need_label: "Your organisation’s Connect Secure gateway address.",
        scene: Scene::Gateway,
        action_label: "Use Ivanti",
    },
    Family {
        protocol: Protocol::Juniper,
        wire: "nc",
        name: "Juniper Network Connect",
        alias_label: "",
        example_label: "Juniper Network Connect.",
        need_label: "The gateway address for an older Juniper server. For Pulse Secure, choose Ivanti.",
        scene: Scene::Gateway,
        action_label: "Use Juniper",
    },
    Family {
        protocol: Protocol::Fortinet,
        wire: "fortinet",
        name: "Fortinet SSL VPN",
        alias_label: "FortiClient · SSL-VPN",
        example_label: "FortiClient with SSL-VPN selected.",
        need_label: "The remote gateway from FortiClient. If it says IPsec VPN, choose IPsec instead.",
        scene: Scene::Gateway,
        action_label: "Use Fortinet",
    },
    Family {
        protocol: Protocol::Ipsec,
        wire: "ipsec",
        name: "IPsec (IKEv2)",
        alias_label: "FortiClient · IPsec VPN",
        example_label: "IKEv2 or FortiClient with IPsec VPN selected.",
        need_label: "The gateway address and how to verify its identity. Available on Linux.",
        scene: Scene::Proof,
        action_label: "Use IPsec",
    },
    Family {
        protocol: Protocol::F5,
        wire: "f5",
        name: "F5 BIG-IP",
        alias_label: "F5 Access",
        example_label: "F5 Access or BIG-IP Edge Client.",
        need_label: "The address of the BIG-IP Access Policy Manager gateway.",
        scene: Scene::Gateway,
        action_label: "Use F5",
    },
    Family {
        protocol: Protocol::Array,
        wire: "array",
        name: "Array Networks",
        alias_label: "AG / vxAG",
        example_label: "Array Networks AG or vxAG.",
        need_label: "The address of the Array Networks gateway.",
        scene: Scene::Gateway,
        action_label: "Use Array",
    },
    Family {
        protocol: Protocol::Machine,
        wire: super::machine::LINK,
        name: "Another machine",
        alias_label: "Container or virtual machine",
        example_label: "A VPN client in a container or virtual machine.",
        need_label: "The container name or the SSH address of the machine running the client.",
        scene: Scene::Machine,
        action_label: "Use another machine",
    },
];
impl Family {
    pub fn matches(&self, query: &str) -> bool {
        let words = [
            self.name,
            self.alias_label,
            self.example_label,
            self.scene.asset(),
            self.wire,
        ]
        .join(" ")
        .to_lowercase();
        query
            .split_whitespace()
            .all(|word| words.contains(&word.to_lowercase()))
    }
    pub fn row_id(&self) -> gpui_kit::ElementId {
        if self.protocol == Protocol::Machine {
            "protocol-link".into()
        } else {
            ("protocol", self.protocol as usize).into()
        }
    }
}
