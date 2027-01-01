//! "Check a host" (the Traffic window): what an app opening this name or
//! address would meet. The DNS servers its question would reach are asked,
//! the host is tried, and each step's outcome goes back to the window.
//! Nothing is learned, routed or logged (`looks`), and the name is kept
//! nowhere (issue #39; design/proposals/why-a-name-fails.html).

mod route;
#[cfg(test)]
mod tests;
mod typed;
mod world;

use crake_proto::check::{
    Because, Check, Domain, Found, Question, Reached, Said, Try, Tunnel, Unasked, Way, When,
};

use self::route::Route;
use self::typed::{Host, Typed};
use self::world::{Net as Real, Path, Servers, World};
use super::*;
use crate::added::Name;
use crate::policy::Learning;

/// How long a server gets for a name only it is asked about.
const ITS_OWN_WAIT: Duration = Duration::from_secs(3);

/// A tunnel that's up, as a check sees it.
#[derive(Debug, Clone)]
struct Up {
    name: String,
    label: Tunnel,
    servers: Servers,
    path: Path,
}

impl Up {
    fn way(&self) -> Way {
        Way::Through(self.label.clone())
    }
}

/// A tunnel a host goes through, or would.
#[derive(Debug, Clone)]
struct Turn {
    up: Up,
    when: When,
}

/// A check under way.
struct Look<'a, W> {
    mgr: &'a Manager,
    world: W,
    port: u16,
    asked: Vec<Question>,
    tried: Vec<Try>,
}

impl Manager {
    /// What an app opening `text` (a name or an address, with a port or
    /// without) would meet.
    pub async fn check_host(&self, text: &str) -> Result<Check> {
        let typed = Typed::read(text, |short| self.whole_name(short))?;
        Ok(self.check_in(Real(Arc::clone(&self.looks)), typed).await)
    }

    /// The whole name you chose for a short one, on a tunnel that's up.
    // practices-allow types: one label, which `added::Name` refuses
    fn whole_name(&self, short: &str) -> Option<Name> {
        let mut up = self.ups().into_iter();
        let store = self.hosts.lock().unwrap();
        let (full, _) = up.find_map(|up| store.tunnels.get(&up.name)?.short.get(short))?;
        Name::new(full)
    }

    async fn check_in(&self, world: impl World, typed: Typed) -> Check {
        let aside = crate::sys::dns_given_back();
        let mut look = Look {
            mgr: self,
            world,
            port: typed.port,
            asked: Vec::new(),
            tried: Vec::new(),
        };
        let (host, because, found) = match &typed.host {
            Host::Address(address) => {
                let found = look.reach(*address, None, None).await;
                (address.to_string(), Because::Address, found)
            }
            Host::Name(name) => {
                let route = self.route_of(name);
                let found = look.name(name, &route, aside).await;
                (name.to_string(), route.because(), found)
            }
        };
        Check {
            host: crake_proto::check::Host(host),
            port: typed.port,
            aside: aside && matches!(because, Because::Anyone | Because::Added(_)),
            because,
            asked: look.asked,
            tried: look.tried,
            found,
        }
    }
}

impl<W: World> Look<'_, W> {
    /// Asks for `name` the way an app's question goes, then tries the host.
    async fn name(&mut self, name: &Name, route: &Route, aside: bool) -> Found {
        match route {
            Route::Off(domain, tunnel) => {
                Found::Unasked(Unasked::Off(domain.clone(), tunnel.clone()))
            }
            Route::Connecting(domain, tunnel) => {
                Found::Unasked(Unasked::Connecting(domain.clone(), tunnel.clone()))
            }
            Route::Tunnel(up, _) | Route::Everything(up) => self.only(name, Some(up)).await,
            Route::Never | Route::LeftOut(_) => self.only(name, None).await,
            Route::Added(up) => self.added(name, up).await,
            Route::Anyone => self.anyones(name, aside).await,
        }
    }

    /// Only `up`'s DNS is asked, or only the network's.
    async fn only(&mut self, name: &Name, up: Option<&Up>) -> Found {
        match self.ask(name, up, ITS_OWN_WAIT).await {
            Said::Addresses(found) => self.reach_named(name, &found, up).await,
            said => nothing(&said, up.map_or(Way::Direct, Up::way)),
        }
    }

    /// A name you added to `up`: as its DNS knows it, else as the network's.
    async fn added(&mut self, name: &Name, up: &Up) -> Found {
        if let Said::Addresses(found) = self.ask(name, Some(up), TUNNEL_DNS_WAIT).await {
            return self.reach_named(name, &found, Some(up)).await;
        }
        match self.ask(name, None, ITS_OWN_WAIT).await {
            Said::Addresses(found) => self.reach_named(name, &found, Some(up)).await,
            said => nothing(&said, Way::Direct),
        }
    }

    /// A name that is nobody's in particular: the network's DNS is asked,
    /// then the tunnels', as Crake does for an app.
    async fn anyones(&mut self, name: &Name, aside: bool) -> Found {
        let listed = self.mgr.lists(name);
        match self.ask(name, None, ITS_OWN_WAIT).await {
            Said::Addresses(public) => self.public(name, &public, aside).await,
            Said::NoSuchName if aside && !listed => self.unknown(Found::Unasked(Unasked::Aside)),
            Said::NoSuchName => self.rescued(name).await,
            Said::Silent if listed => self.rescued(name).await,
            said => nothing(&said, Way::Direct),
        }
    }

    /// The network's answer stands, unless a tunnel has one of its own.
    async fn public(&mut self, name: &Name, public: &[IpAddr], aside: bool) -> Found {
        let inside = if aside {
            Vec::new()
        } else {
            self.mgr.insiders(name)
        };
        if let Some(found) = self.split(name, public, inside).await {
            return found;
        }
        self.reach_named(name, public, None).await
    }

    /// The network doesn't know the name: `unasked` while a tunnel might.
    fn unknown(&self, unasked: Found) -> Found {
        if self.mgr.ups().is_empty() {
            Found::NoSuchName
        } else {
            unasked
        }
    }

    /// A name the network doesn't know: each tunnel's DNS, in try order
    /// (`Manager::rescue_answer`).
    async fn rescued(&mut self, name: &Name) -> Found {
        if !self.mgr.asks_tunnels(name.as_str()) {
            return self.unknown(Found::Unasked(Unasked::Setting));
        }
        let mut silent = None;
        for up in self.mgr.rescuers(name) {
            match self.ask(name, Some(&up), RESCUE_WAIT).await {
                Said::Addresses(found) if self.mgr.takes_any(&up.name, name, &found) => {
                    return self.reach_named(name, &found, Some(&up)).await;
                }
                Said::Silent => silent = silent.or(Some(up.way())),
                _ => {}
            }
        }
        silent.map_or(Found::NoSuchName, Found::DnsSilent)
    }

    /// A public name under a tunnel's organisation (one of `inside`) may
    /// have an address of its own there, which goes through the tunnel when
    /// only the tunnel reaches it (`Manager::split_horizon`).
    async fn split(&mut self, name: &Name, public: &[IpAddr], inside: Vec<Up>) -> Option<Found> {
        for up in inside {
            let Said::Addresses(mut own) = self.ask(name, Some(&up), TUNNEL_DNS_WAIT).await else {
                continue;
            };
            let learning = self.mgr.learning(&up.name);
            own.retain(|a| !public.contains(a) && learning.allows(Some(name.as_str()), *a));
            if own.is_empty() || self.answers_anyone(&own).await {
                continue;
            }
            let found = self.reach_named(name, &own, Some(&up)).await;
            if matches!(found, Found::Goes(..)) {
                return Some(found);
            }
        }
        None
    }

    /// A public address of the tunnel's own answer that answers directly
    /// too needs no tunnel.
    async fn answers_anyone(&mut self, own: &[IpAddr]) -> bool {
        let Some(public) = own.iter().find(|a| !dns::is_private(**a)) else {
            return false;
        };
        if self.mgr.goes_now(*public).is_some() {
            return false;
        }
        self.attempt(*public, None, DIRECT_WAIT).await == Reached::Answers
    }

    async fn reach_named(&mut self, name: &Name, found: &[IpAddr], from: Option<&Up>) -> Found {
        // An app tries them in this order too; each way is tried once.
        let address = found[0];
        let next = from.and_then(|up| self.mgr.would_take(up, name, address));
        self.reach(address, Some(name), next).await
    }

    /// Tries `address` the way it goes now; or the way it would go (`next`);
    /// or directly, then through the tunnels, as Crake does for a host that
    /// doesn't answer.
    async fn reach(&mut self, address: IpAddr, name: Option<&Name>, next: Option<Turn>) -> Found {
        if let Some(Turn { up, when }) = self.mgr.goes_now(address).or(next) {
            let reached = self.attempt(address, Some(&up), PROBE_TIMEOUT).await;
            return outcome(reached, up.way(), when);
        }
        let wait = self.mgr.probe_wait();
        if self.attempt(address, None, wait).await == Reached::Answers {
            return Found::Goes(Way::Direct, When::Now);
        }
        for Turn { up, when } in self.mgr.may_learn(address, name) {
            if self.attempt(address, Some(&up), PROBE_TIMEOUT).await == Reached::Answers {
                return Found::Goes(up.way(), when);
            }
        }
        Found::Quiet(Way::Direct)
    }

    async fn ask(&mut self, name: &Name, up: Option<&Up>, wait: Duration) -> Said {
        let servers = up.map_or_else(|| self.mgr.networks_servers(), |up| up.servers.clone());
        let heard = self.world.ask(&servers, name, wait).await;
        self.asked.push(Question {
            whose: up.map_or(Way::Direct, Up::way),
            servers: servers.addresses,
            said: heard.value.clone(),
            took: heard.took,
        });
        heard.value
    }

    async fn attempt(&mut self, address: IpAddr, up: Option<&Up>, wait: Duration) -> Reached {
        let path = up.map_or(Path::AsApps, |up| up.path);
        let to = SocketAddr::new(address, self.port);
        let met = self.world.reach(to, path, wait).await;
        self.tried.push(Try {
            way: up.map_or(Way::Direct, Up::way),
            address,
            reached: met.value,
            took: met.took,
        });
        met.value
    }
}

/// No address, and what that comes to.
fn nothing(said: &Said, way: Way) -> Found {
    match said {
        Said::Silent => Found::DnsSilent(way),
        Said::Refused => Found::DnsRefused(way),
        Said::NoSuchName => Found::NoSuchName,
        Said::NoAddress | Said::Addresses(_) => Found::NoAddress,
    }
}

fn outcome(reached: Reached, way: Way, when: When) -> Found {
    if reached == Reached::Answers {
        Found::Goes(way, when)
    } else {
        Found::Quiet(way)
    }
}
