//! A139 (Launcher 3.0, Servers): the server list before the list service exists (P2.6). Servers come from the
//! player's favourites and recent servers, plus every server that answers on the local network (a broadcast of
//! the status query on the game port). Each is asked for its status ([`revived_proto::info`]) and timed, in a
//! background thread; the window reads the results. Quick Join picks the best match.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, ToSocketAddrs, UdpSocket};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub use revived_proto::info::{lobby, ServerInfo};

/// Where a listed server came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Favourite,
    Recent,
    Network,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub addr: SocketAddr,
    /// What the player typed (a name or an address), for joining and favourites.
    pub host: String,
    pub port: u16,
    pub source: Source,
    /// The server's answer, `None` until it answers (or if it never does: offline or older than 0.0.79).
    pub info: Option<ServerInfo>,
    pub ping_ms: Option<u32>,
    pub ping_low: Option<u32>,
    pub ping_high: Option<u32>,
}

/// One round of queries: every target once, plus a broadcast on `port` to each local network, answers collected
/// for `wait`. Runs on the caller's thread (the GUI runs it in a background thread).
pub fn query_round(targets: &[(String, u16, Source)], broadcast_port: Option<u16>, wait: Duration) -> Vec<Listed> {
    let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
        return Vec::new();
    };
    let _ = sock.set_broadcast(true);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(50)));
    let mut sent: BTreeMap<u32, (SocketAddr, Instant)> = BTreeMap::new();
    let mut out: Vec<Listed> = Vec::new();
    let mut nonce = (std::process::id() << 16) ^ (Instant::now().elapsed().subsec_nanos() & 0xffff);
    for (host, port, source) in targets {
        let Some(addr) = (host.as_str(), *port).to_socket_addrs().ok().and_then(|mut a| a.find(|a| a.is_ipv4())) else {
            continue;
        };
        if out.iter().any(|l| l.addr == addr) {
            continue;
        }
        nonce = nonce.wrapping_add(1);
        let _ = sock.send_to(&revived_proto::info::query(nonce), addr);
        sent.insert(nonce, (addr, Instant::now()));
        out.push(Listed { addr, host: host.clone(), port: *port, source: *source, info: None, ping_ms: None, ping_low: None, ping_high: None });
    }
    let mut broadcast_nonces: BTreeMap<u32, Instant> = BTreeMap::new();
    if let Some(port) = broadcast_port {
        for b in broadcast_addresses() {
            nonce = nonce.wrapping_add(1);
            let _ = sock.send_to(&revived_proto::info::query(nonce), SocketAddrV4::new(b, port));
            broadcast_nonces.insert(nonce, Instant::now());
        }
    }
    let end = Instant::now() + wait;
    let mut buf = [0u8; 2048];
    while Instant::now() < end {
        let Ok((n, from)) = sock.recv_from(&mut buf) else {
            continue;
        };
        let Some((got, info)) = ServerInfo::parse(&buf[..n]) else {
            continue;
        };
        let ms = |t: Instant| t.elapsed().as_millis().min(9999) as u32;
        if let Some((addr, t)) = sent.get(&got).copied() {
            if let Some(l) = out.iter_mut().find(|l| l.addr == addr) {
                l.ping_ms = Some(ms(t));
                l.info = Some(info);
            }
        } else if let Some(t) = broadcast_nonces.get(&got).copied() {
            match out.iter_mut().find(|l| l.addr == from) {
                Some(l) if l.info.is_none() => {
                    l.ping_ms = Some(ms(t));
                    l.info = Some(info);
                }
                Some(_) => {}
                None => out.push(Listed {
                    addr: from,
                    host: from.ip().to_string(),
                    port: from.port(),
                    source: Source::Network,
                    info: Some(info),
                    ping_ms: Some(ms(t)),
                    ping_low: None,
                    ping_high: None,
                }),
            }
        }
    }
    out
}

/// The broadcast address of each IPv4 network this PC is on (VPN adapters included), and 255.255.255.255.
pub fn broadcast_addresses() -> Vec<Ipv4Addr> {
    let mut v = vec![Ipv4Addr::BROADCAST];
    if let Ok(ifs) = if_addrs::get_if_addrs() {
        for i in ifs {
            if let if_addrs::IfAddr::V4(a) = i.addr {
                if a.ip.is_loopback() {
                    continue;
                }
                let b = a.broadcast.unwrap_or_else(|| Ipv4Addr::from(u32::from(a.ip) | !u32::from(a.netmask)));
                if !v.contains(&b) {
                    v.push(b);
                }
            }
        }
    }
    v
}

/// The list the window shows, kept across rounds: lowest and highest ping seen, servers that stopped answering
/// kept (greyed) while they are favourites or recent.
#[derive(Default)]
pub struct ServerList {
    pub entries: Vec<Listed>,
    pub updated: Option<Instant>,
    rx: Option<mpsc::Receiver<Vec<Listed>>>,
}

impl ServerList {
    pub fn busy(&self) -> bool {
        self.rx.is_some()
    }

    /// Starts a round in the background (no-op while one runs).
    pub fn refresh(&mut self, targets: Vec<(String, u16, Source)>, broadcast_port: Option<u16>) {
        if self.rx.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(query_round(&targets, broadcast_port, Duration::from_millis(900)));
        });
    }

    /// Takes a finished round in. True if the list changed.
    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.rx else { return false };
        match rx.try_recv() {
            Ok(round) => {
                self.rx = None;
                self.merge(round);
                self.updated = Some(Instant::now());
                true
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.rx = None;
                false
            }
        }
    }

    pub fn merge(&mut self, round: Vec<Listed>) {
        let old = std::mem::take(&mut self.entries);
        for mut l in round {
            if let Some(o) = old.iter().find(|o| o.addr == l.addr) {
                l.ping_low = min_opt(o.ping_low, l.ping_ms).or(o.ping_low);
                l.ping_high = max_opt(o.ping_high, l.ping_ms).or(o.ping_high);
                if l.info.is_none() && l.source == Source::Network {
                    continue; // a network server that stopped answering
                }
            } else {
                l.ping_low = l.ping_ms;
                l.ping_high = l.ping_ms;
            }
            self.entries.push(l);
        }
        self.entries
            .sort_by(|a, b| (a.info.is_none(), a.source, a.ping_ms.unwrap_or(u32::MAX)).cmp(&(b.info.is_none(), b.source, b.ping_ms.unwrap_or(u32::MAX))));
    }

    /// Servers answering, and players on them.
    pub fn totals(&self) -> (usize, usize) {
        let up: Vec<&ServerInfo> = self.entries.iter().filter_map(|l| l.info.as_ref()).collect();
        (up.len(), up.iter().map(|i| i.players as usize).sum())
    }
}

fn min_opt(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}
fn max_opt(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

/// Quick Join's filters.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct QuickFilter {
    pub max_ping_ms: u32,
    /// At least this many players already in (0 = empty servers are fine).
    pub min_players: u8,
    pub same_version_only: bool,
    pub no_password: bool,
}

impl Default for QuickFilter {
    fn default() -> Self {
        Self { max_ping_ms: 150, min_players: 0, same_version_only: true, no_password: true }
    }
}

/// The servers Quick Join would pick, best first, each with why it fits.
pub fn quick_join<'a>(list: &'a [Listed], f: &QuickFilter, our_version: [u16; 3]) -> Vec<(&'a Listed, String)> {
    let mut fit: Vec<(&Listed, String, (u32, i32))> = list
        .iter()
        .filter_map(|l| {
            let i = l.info.as_ref()?;
            let ping = l.ping_ms?;
            if ping > f.max_ping_ms || i.players < f.min_players || i.players >= i.max_players {
                return None;
            }
            if f.same_version_only && (i.version[0], i.version[1]) != (our_version[0], our_version[1]) {
                return None;
            }
            if f.no_password && i.password {
                return None;
            }
            let why = format!("{ping} ms, {} of {} players{}", i.players, i.max_players, if i.version == our_version { ", same version" } else { "" });
            // Lower ping first, then fuller (people to play with), as a score.
            Some((l, why, (ping / 25, -(i.players as i32))))
        })
        .collect();
    fit.sort_by_key(|x| x.2);
    fit.into_iter().map(|(l, why, _)| (l, why)).collect()
}

/// "1 h 05 min" for an uptime in seconds.
pub fn uptime(secs: u32) -> String {
    let (h, m) = (secs / 3600, secs / 60 % 60);
    if h > 0 {
        format!("{h} h {m:02} min")
    } else {
        format!("{m} min")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(port: u16, players: u8, ping: u32, password: bool, version: [u16; 3]) -> Listed {
        Listed {
            addr: SocketAddr::from(([127, 0, 0, 1], port)),
            host: "127.0.0.1".into(),
            port,
            source: Source::Recent,
            info: Some(ServerInfo { players, max_players: 16, password, version, ..Default::default() }),
            ping_ms: Some(ping),
            ping_low: None,
            ping_high: None,
        }
    }

    #[test]
    fn quick_join_prefers_low_ping_then_fuller() {
        let list = vec![
            listed(1, 2, 40, false, [0, 0, 79]),
            listed(2, 6, 45, false, [0, 0, 79]),
            listed(3, 9, 300, false, [0, 0, 79]),
            listed(4, 3, 20, true, [0, 0, 79]),
            listed(5, 3, 20, false, [0, 1, 2]),
        ];
        let picks = quick_join(&list, &QuickFilter::default(), [0, 0, 79]);
        let ports: Vec<u16> = picks.iter().map(|(l, _)| l.port).collect();
        assert_eq!(ports, vec![2, 1], "same 25 ms band: the fuller first; too far, passworded, other version out");
        assert!(picks[0].1.contains("45 ms"));
    }

    #[test]
    fn a_real_server_answers_on_loopback() {
        // A stand-in server: answers one query like revived-server does.
        let srv = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = srv.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let mut buf = [0u8; 64];
            let (n, from) = srv.recv_from(&mut buf).unwrap();
            let nonce = revived_proto::info::parse_query(&buf[..n]).unwrap();
            let info = ServerInfo { name: "Loop".into(), players: 1, max_players: 8, ..Default::default() };
            srv.send_to(&info.answer(nonce), from).unwrap();
        });
        let got = query_round(&[("127.0.0.1".into(), port, Source::Favourite)], None, Duration::from_millis(500));
        t.join().unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].info.as_ref().map(|i| i.name.as_str()), Some("Loop"));
        assert!(got[0].ping_ms.is_some());
        let mut list = ServerList::default();
        list.merge(got);
        assert_eq!(list.totals(), (1, 1));
    }

    #[test]
    fn silent_network_servers_drop_out_but_favourites_stay() {
        let mut list = ServerList::default();
        let mut net = listed(9, 1, 10, false, [0, 0, 79]);
        net.source = Source::Network;
        list.merge(vec![net.clone(), listed(1, 1, 10, false, [0, 0, 79])]);
        net.info = None;
        let mut fav = listed(1, 1, 10, false, [0, 0, 79]);
        fav.info = None;
        fav.ping_ms = None;
        list.merge(vec![net, fav]);
        assert_eq!(list.entries.len(), 1);
        assert_eq!(list.entries[0].port, 1);
        assert_eq!(list.entries[0].ping_low, Some(10));
    }
}
