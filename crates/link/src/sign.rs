//! Finds games and computers in the network with multicast DNS, the way printers are found. Most
//! firewalls let it in, also when they block everything else.

use std::{
    collections::BTreeMap,
    iter,
    net::{Ipv4Addr, SocketAddr},
    thread,
    time::{Duration, Instant},
};

use mdns_sd::{IfKind, IfPredicate, ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};
use serde::Serialize;

use crate::{Code, Error, find::is_inside};

const GAME: &str = "_bishoplease._tcp.local.";
const COMPUTER: &str = "_bishoplease-pc._tcp.local.";
const NAME: &str = "name";
/// Of a name, in signs. One record holds 255 bytes.
const LONGEST: usize = 40;
/// To take the sign down.
const GOODBYE: Duration = Duration::from_secs(1);
/// How long computers have to answer.
const SEARCH: Duration = Duration::from_secs(2);

/// Tells the network that something waits here, until it is dropped.
pub struct Sign(ServiceDaemon);

/// Sees the signs of others, until it is dropped.
pub struct Lookout(ServiceDaemon);

/// A game that waits for a player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Waiting {
    pub code: Code,
    /// Empty if the player has not said it.
    pub name: String,
    /// All of them, for `Computer`.
    pub address: String,
}

impl Sign {
    /// Everybody in the network sees the name and the code.
    pub fn for_game(name: &str, code: &Code, port: u16) -> Result<Self, Error> {
        let name: String = name.chars().take(LONGEST).collect();
        Self::show(GAME, &String::from(code.clone()), &[(NAME, name)], port)
    }

    /// Says nothing about the computer. Its phones have to know the code.
    pub fn for_computer(port: u16) -> Result<Self, Error> {
        Self::show(COMPUTER, &String::from(Code::short()?), &[], port)
    }

    /// `id`: different for everybody.
    fn show(kind: &str, id: &str, facts: &[(&str, String)], port: u16) -> Result<Self, Error> {
        let service = ServiceInfo::new(kind, id, &format!("{id}.local."), "", port, facts)?;
        let sign = Self(daemon()?);
        sign.0.register(service.enable_addr_auto())?;
        Ok(sign)
    }
}

impl Drop for Sign {
    fn drop(&mut self) {
        // Without the wait, the app could end before it said goodbye.
        if let Ok(end) = self.0.shutdown() {
            let _ = end.recv_timeout(GOODBYE);
        }
    }
}

impl Lookout {
    /// `on_change` gets all games that wait now, on a thread of its own.
    pub fn start(on_change: impl Fn(Vec<Waiting>) + Send + 'static) -> Result<Self, Error> {
        let daemon = daemon()?;
        let events = daemon.browse(GAME)?;
        thread::spawn(move || {
            let mut games = BTreeMap::new();
            while let Ok(event) = events.recv() {
                match event {
                    ServiceEvent::ServiceResolved(service) => {
                        let Some(game) = read(&service) else { continue };
                        games.insert(service.fullname, game);
                    }
                    ServiceEvent::ServiceRemoved(_, name) => {
                        games.remove(&name);
                    }
                    _ => continue,
                }
                on_change(games.values().cloned().collect());
            }
        });
        Ok(Self(daemon))
    }
}

impl Drop for Lookout {
    fn drop(&mut self) {
        let _ = self.0.shutdown();
    }
}

/// Computers that wait for a phone, as they answer. Asks only once somebody wants to know.
pub(crate) fn computers() -> impl Iterator<Item = SocketAddr> {
    let search = || {
        let lookout = Lookout(daemon().ok()?);
        let events = lookout.0.browse(COMPUTER).ok()?;
        let end = Instant::now() + SEARCH;
        Some(iter::from_fn(move || {
            // Ends with the search.
            let _lookout = &lookout;
            loop {
                if let ServiceEvent::ServiceResolved(service) = events.recv_deadline(end).ok()? {
                    return Some(addresses(&service));
                }
            }
        }))
    };
    iter::once_with(search).flatten().flatten().flatten()
}

/// The likely one is first.
fn addresses(service: &ResolvedService) -> Vec<SocketAddr> {
    let mut found: Vec<Ipv4Addr> = service.get_addresses_v4().into_iter().collect();
    found.sort_by_key(|ip| (!ip.is_private(), *ip));
    found.into_iter().map(|ip| (ip, service.port).into()).collect()
}

fn daemon() -> Result<ServiceDaemon, Error> {
    let daemon = ServiceDaemon::new()?;
    // The listener uses IPv4 only.
    daemon.disable_interface(IfKind::IPv6)?;
    let inside = IfPredicate::new(|network| is_inside(&network.name));
    daemon.disable_interface(IfKind::Predicate(inside))?;
    Ok(daemon)
}

/// Whoever is in the network can write a sign, so only what makes sense is taken.
fn read(service: &ResolvedService) -> Option<Waiting> {
    let code = Code::read_short(service.fullname.split('.').next()?).ok()?;
    let name = service.txt_properties.get_property_val_str(NAME).unwrap_or_default();
    let addresses = addresses(service).into_iter().map(|address| address.to_string());
    Some(Waiting {
        code,
        name: name.chars().filter(|sign| !sign.is_control()).take(LONGEST).collect(),
        address: addresses.collect::<Vec<_>>().join(","),
    })
    .filter(|game| !game.address.is_empty())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn reads_only_signs_that_make_sense() {
        let sign = |code: &str, ip: &str, name: &str| {
            let host = format!("{code}.local.");
            let service = ServiceInfo::new(GAME, code, &host, ip, 17878, &[(NAME, name)][..]);
            read(&service.unwrap().as_resolved_service())
        };
        let game = sign("ABC-DEF", "192.168.1.9,192.168.1.7", "Ann\n").unwrap();
        assert_eq!(game.name, "Ann");
        assert_eq!(game.address, "192.168.1.7:17878,192.168.1.9:17878");
        assert_eq!(sign("ABC-DEF", "192.168.1.7", &"ا".repeat(90)).unwrap().name.len(), 80);
        assert!(sign("printer", "192.168.1.7", "Ann").is_none());
        assert!(sign("ABC-DEF", "", "Ann").is_none());
    }

    #[test]
    #[ignore = "needs a network"]
    fn sees_a_sign_until_it_is_gone() {
        let (tell, told) = mpsc::channel();
        let _lookout = Lookout::start(move |games| tell.send(games).unwrap()).unwrap();
        let code = Code::short().unwrap();
        let sign = Sign::for_game("Ann", &code, 17878).unwrap();
        let wait = |is_there: bool| loop {
            let games = told.recv_timeout(Duration::from_secs(9)).unwrap();
            if games.iter().any(|game| game.code == code && game.name == "Ann") == is_there {
                break;
            }
        };
        wait(true);
        drop(sign);
        wait(false);
    }

    #[test]
    #[ignore = "needs a network"]
    fn finds_a_computer() {
        let _sign = Sign::for_computer(17999).unwrap();
        assert!(computers().any(|address| address.port() == 17999));
    }
}
